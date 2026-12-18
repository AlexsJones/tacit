//! Programs that improve a program. `repeat` is a generation, `fork` sends out workers at the same time, each `leave`s something behind, and `prove` keeps what holds up.
//! The goal, the past months and what counts as proof come from whoever starts it. Neither the program nor a worker can change them.
use super::*;
use std::{collections::BTreeMap, fs, io::Write, path::PathBuf, sync::{atomic::{AtomicUsize, Ordering::SeqCst}, Mutex}, time::Instant};

pub const CALLS: [&str; 25] = ["amounts_seen", "still_missing", "conditions", "where_it_happened", "measure_each", "clues", "behind", "simplest", "plain", "runs_left", "helping", "solved", "cash", "fill", "text", "ask", "measure", "runs", "prove", "wrong", "fine", "aside", "after", "each_line", "program"];
pub struct Said { pub text: String, pub tokens: u64, pub seconds: f64 }
/// Who asks, and the conversation so far.
pub type Asker = Box<dyn Fn(&str, &Value) -> Res<Said> + Send + Sync>;
/** for each balance the rows that a line changes, what a worker sees of them, and the pennies */ type Rows = Vec<Vec<(usize, String, i64)>>;
/** a place in the past months, and whether a line's amount happened there */ #[derive(Clone)] pub struct Mark { pub balance: usize, pub row: usize, pub text: String, pub yes: bool, /** the line's own condition picks it */ pub hit: bool }
/** in one balance: places where an amount may have happened, and in how many of them it did. The pennies say how many, and not which. */ #[derive(Clone, Debug)] pub struct Among { pub balance: usize, pub rows: Vec<usize>, pub many: usize }
pub struct World { /** where the program and its texts are */ dir: PathBuf, goal: String, /** what a worker gets to see of one balance */ show: String, past: Vec<Month>, ask: Asker, log: Mutex<fs::File>, began: Instant, limit: f64, /** every balance: its month, whose it is, and how many pennies the starting program is off */ keys: Vec<(usize, String)>, start: Vec<i64>, right: Vec<i64>, /** what each line changes, worked out once */ does: Mutex<HashMap<String, Arc<Res<Vec<i64>>>>>, /** which rows each line changes, worked out once */ rows: Mutex<HashMap<String, Arc<Rows>>>, /** what was read from the pennies with these lines held and these amounts, worked out once */ read: Mutex<HashMap<String, Arc<Vec<(String, Vec<Mark>)>>>>, /** the same, for the places it cannot tell apart: how many of them took each amount */ counts: Mutex<HashMap<String, Arc<Vec<Vec<Among>>>>>, /** stop everything when nobody answers, so that it can carry on later, and no worker is lost on the way */ pub strict: bool, broken: Mutex<Option<String>>, /** what `prove` has let through */ proven: Mutex<Vec<String>>, /** a person allows lines to be given that were never proven, to compare with */ pub unproven: bool, /** how many questions a person allows in all */ pub most: usize, asked: AtomicUsize, /** what went wrong in workers */ failed: Mutex<Vec<String>>, /** what was held the last time something was proven */ last: Mutex<Vec<String>>, /** the words that the program defines itself: what each takes, and what it does */ words: std::sync::OnceLock<HashMap<String, (Vec<String>, Vec<(W, usize)>)>> }
/// One worker, or the program itself.
pub struct Me { world: Arc<World>, who: String, forks: usize, talk: Vec<Value>, tried: Vec<String> }
impl Me { /** Is this a word that the program defines itself? */ pub fn knows(&self, f: &str) -> bool { self.world.words.get().is_some_and(|w| w.contains_key(f)) } }
#[derive(Clone, Copy, Debug, Default, PartialEq)] struct Score { fixed: usize, wrong: usize, spoiled: usize, fine: usize }
fn pennies(s: &str) -> i64 { s.replace('.', "").parse().unwrap_or(0) }
fn cash(p: i64) -> String { money(p as i128 * ONE / 100) }
fn hash(s: &str) -> u64 { s.bytes().fold(0xcbf29ce484222325, |h, b| (h ^ b as u64).wrapping_mul(0x100000001b3)) }
fn next(s: &mut u64) -> u64 { *s = s.wrapping_add(0x9E3779B97F4A7C15); let mut z = *s; z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9); z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB); z ^ (z >> 31) }
fn texts(v: &V) -> Vec<String> { match v { V::List(l) => l.iter().filter(|x| !matches!(x, V::Nothing)).map(|x| x.show()).collect(), V::Nothing => vec![], x => vec![x.show()] } }
fn list(v: Vec<String>) -> V { V::List(v.into_iter().map(V::Text).collect()) }
fn record(v: Vec<(&str, V)>) -> V { let (c, r): (Vec<_>, Vec<_>) = v.into_iter().map(|(a, b)| (a.to_string(), b)).unzip(); V::Row(Arc::new(Table { own: c.len(), cols: c, rows: vec![r] }), 0) }
/// A line as it is measured: without what Tacit wrote behind it, and whether it is proven or not makes no difference.
fn same_line(l: &str) -> String { let l = bare(l.trim()); l.strip_prefix("try ").map(|x| format!("rule {x}")).unwrap_or(l) }
/// The line as something to try. Only `prove` makes a `rule` of it.
fn as_try(l: &str) -> String { let l = same_line(l); l.strip_prefix("rule ").map(|x| format!("try {x}")).unwrap_or(l) }
fn lines_of(v: &V) -> Vec<String> { let mut o: Vec<String> = vec![]; let all: Vec<String> = if let V::List(l) = v { l.iter().flat_map(|x| if matches!(x, V::List(_)) { lines_of(x) } else { texts(&V::List(vec![x.clone()])) }).collect() } else { texts(v) }; for l in all.iter().map(|l| same_line(l)) { if !o.contains(&l) { o.push(l) } } o }
/// The lines in the last block of code of a reply.
fn block(s: &str) -> Option<Vec<String>> { let p: Vec<&str> = s.split("```").collect(); (p.len() > 2).then(|| p[(p.len() - 1) / 2 * 2 - 1]).and_then(|b| b.split_once('\n')).map(|x| x.1.lines().map(|l| l.trim().to_string()).filter(|l| !l.is_empty() && !l.starts_with("//")).collect()) }
fn one_line(s: &str) -> Res<String> {
    let v = block(s).ok_or("There is no code block in your answer. If it was cut off, it was too long: keep your thinking much shorter.")?;
    match v.as_slice() { [l] if (l.starts_with("rule ") || l.starts_with("try ")) && l.contains(" at ") => Ok(same_line(l)), [_] => Err("It has to begin with `rule NAME at WAYPOINT:`.".into()), _ => Err(format!("It has to be one line, and there are {} in your code block.", v.len())) }
}
impl World {
    pub fn new(dir: PathBuf, goal: String, show: String, past: Vec<Month>, ask: Asker, out: &Path, limit: f64) -> Res<World> {
        fs::create_dir_all(out).map_err(|e| e.to_string())?; let log = fs::OpenOptions::new().create(true).append(true).open(out.join("log.jsonl")).map_err(|e| e.to_string())?;
        let (mut keys, mut right) = (vec![], vec![]); for (i, m) in past.iter().enumerate() { for (k, r) in &m.1 { keys.push((i, k.clone())); right.push(pennies(r)) } }
        let mut w = World { dir, goal, show, past, ask, log: Mutex::new(log), began: Instant::now(), limit, keys, start: vec![], right, does: Mutex::new(HashMap::new()), rows: Mutex::new(HashMap::new()), read: Mutex::new(HashMap::new()), counts: Mutex::new(HashMap::new()), strict: false, broken: Mutex::new(None), proven: Mutex::new(vec![]), unproven: false, most: usize::MAX, asked: AtomicUsize::new(0), failed: Mutex::new(vec![]), last: Mutex::new(vec![]), words: std::sync::OnceLock::new() }; w.start = w.balances(&[])?; Ok(w)
    }
    fn note(&self, v: Value) { let _ = writeln!(self.log.lock().unwrap(), "{v}"); }
    fn balances(&self, lines: &[&str]) -> Res<Vec<i64>> {
        let p = parse(&join(&self.goal, lines)?)?; let mut out = vec![]; for (d, right) in &self.past { let v = Run::new(d, &json!({}))?.run(&p)?; for k in right.keys() { out.push(pennies(v[k].as_str().ok_or(format!("there is no amount for {k}"))?)) } } Ok(out)
    }
    /// What a line changes on its own, for each balance. Rules at a waypoint do not see each other, so what a group of lines does is the sum of what each of them does.
    fn does(&self, l: &str) -> Arc<Res<Vec<i64>>> { if let Some(x) = self.does.lock().unwrap().get(l) { return x.clone() } let x = Arc::new(self.balances(&[l]).map(|v| v.iter().zip(&self.start).map(|(a, b)| a - b).collect())); self.does.lock().unwrap().insert(l.into(), x.clone()); x }
    fn score(&self, before: &[i64], now: &[i64]) -> Score { let mut s = Score::default(); for ((b, n), r) in before.iter().zip(now).zip(&self.right) { if b == r { s.fine += 1; s.spoiled += (n != r) as usize } else { s.wrong += 1; s.fixed += (n == r) as usize } } s }
    /// Out of these lines, the group that puts the most balances right and spoils none. The smallest one, if there are several. With `must`, only groups that have that line in them.
    fn best(&self, lines: &[String], must: Option<&str>, most: usize) -> (Vec<String>, usize) {
        let off: Vec<i64> = self.right.iter().zip(&self.start).map(|(r, s)| r - s).collect(); let mut v: Vec<(String, Vec<i64>)> = vec![];
        for l in must.into_iter().map(|s| s.to_string()).chain(lines.iter().cloned()) { if let Ok(d) = &*self.does(&l) { if d.iter().any(|x| *x != 0) && !v.iter().any(|x| x.1 == *d) { v.push((l, d.clone())) } } }
        if must.is_some_and(|m| v.first().is_none_or(|x| x.0 != m)) { return (vec![], 0) }
        fn go(v: &[(String, Vec<i64>)], off: &[i64], from: usize, sum: &[i64], on: &mut Vec<usize>, most: usize, must: bool, best: &mut (Vec<usize>, usize)) {
            for i in from..v.len() {
                if must && on.is_empty() && i > 0 { return } let s: Vec<i64> = sum.iter().zip(&v[i].1).map(|(a, b)| a + b).collect(); on.push(i);
                let (mut fixed, mut spoiled) = (0, 0); for (a, b) in s.iter().zip(off) { if *b == 0 { spoiled += (*a != 0) as usize } else { fixed += (a == b) as usize } }
                if spoiled == 0 && (fixed > best.1 || fixed == best.1 && fixed > 0 && on.len() < best.0.len()) { *best = (on.clone(), fixed) } if on.len() < most { go(v, off, i + 1, &s, on, most, must, best) } on.pop();
            }
        }
        let mut b = (vec![], 0); go(&v, &off, 0, &vec![0; off.len()], &mut vec![], most, must.is_some(), &mut b); (b.0.iter().map(|i| v[*i].0.clone()).collect(), b.1)
    }
    /// How a line does beside the ones that are held, going by what is left to explain.
    fn beside(&self, held: &[String], l: &str) -> Help { let d = self.does(l); let Ok(d) = &*d else { return Help::default() }; let h: Vec<Vec<i64>> = held.iter().filter(|x| *x != l).filter_map(|x| self.does(x).as_ref().as_ref().ok().cloned()).filter(|x| x != d).collect(); *helps(&self.off(), &[&h[..], &[d.clone()]].concat()).last().unwrap() }
    /// What is left over in the same way in several balances: the same amount, or the same share of the balance. The most frequent first.
    fn clues(&self, held: &[String]) -> Vec<(String, Vec<usize>)> {
        let off: Vec<i64> = self.off().iter().zip(self.sum(held)).map(|(a, b)| a - b).collect(); let mut m: BTreeMap<String, Vec<usize>> = BTreeMap::new(); let way = |x: i64| if x > 0 { "more" } else { "less" };
        for (i, d) in off.iter().enumerate().filter(|x| *x.1 != 0) {
            m.entry(format!("{} {}", cash(d.abs()), way(*d))).or_default().push(i); let now = self.right[i] - d; if now <= 0 || d.abs() < 50 { continue }
            // Shares in steps of a quarter of a percent, to the penny
            let q = (d.abs() as f64 / now as f64 * 400.0).round() as i64; if (1..=100).contains(&q) && (now * q - d.abs() * 400).abs() <= 400 { m.entry(format!("{}% {}", q as f64 / 4.0, way(*d))).or_default().push(i) }
        }
        let mut v: Vec<(String, Vec<usize>)> = m.into_iter().filter(|x| x.1.len() >= if x.0.contains('%') { 3 } else { 2 }).collect(); v.sort_by_key(|x| usize::MAX - x.1.len()); v
    }
    /// Lines that seem to help and are not proven: each written as a `try`, with how many balances it helps and how many it hurts. The ones that help most come first.
    pub fn helping(&self, left: &[String], held: &[String]) -> Vec<String> {
        let v: Vec<(String, Vec<i64>)> = self.different(left).into_iter().filter(|x| !held.contains(&x.0)).collect(); let off: Vec<i64> = self.off().iter().zip(self.sum(held)).map(|(a, b)| a - b).collect();
        let mut o: Vec<(Help, String)> = helps(&off, &v.iter().map(|x| x.1.clone()).collect::<Vec<_>>()).into_iter().zip(&v).filter(|x| x.0.is_enough()).map(|(h, x)| (h, format!("{}   [helps {}, hurts {}]", as_try(&x.0), h.helps, h.hurts))).collect(); o.sort_by(|a, b| b.0.saves.total_cmp(&a.0.saves));
        let o: Vec<String> = o.into_iter().map(|x| x.1).collect(); self.note(json!({"event": "helping", "left": left.len(), "held": held.len(), "try": o, "seconds": self.began.elapsed().as_secs_f64()})); o
    }
    /// How each balance is shown: something about its month, and its rows.
    fn shown(&self, lines: &[&str]) -> Res<Vec<(String, Vec<String>)>> {
        let p = parse(&format!("{}{}", join(&self.goal, lines)?, self.show))?; let mut out = vec![];
        for (d, right) in &self.past {
            let mut r = Run::new(d, &json!({}))?; r.run(&p)?; let col = r.totals.first().map(|t| t.2.clone()).unwrap_or_default(); let about = r.scopes[0].vars.get("about").map(|v| v.show()).unwrap_or_default();
            let t = r.tables.values().find(|t| t.cols.iter().any(|c| c == "shown")).ok_or("nothing in this program says what a worker gets to see")?;
            for k in right.keys() { out.push((about.clone(), (0..t.rows.len()).filter(|i| Run::cell(t, *i, &col).is_some_and(|v| v.show() == *k)).filter_map(|i| Run::cell(t, i, "shown")).filter(|v| !matches!(v, V::Nothing)).map(|v| v.show()).collect())) }
        } Ok(out)
    }
    /// Which rows a program's one rule changes, and by how many pennies: for each balance the row, what a worker sees of it, and the amount. A rule about the whole balance has one row, and all of the balance is shown.
    fn rows(&self, p: &Program) -> Res<Vec<Vec<(usize, String, i64)>>> {
        let show = parse(&format!("{}{}", join(&self.goal, &[])?, self.show))?; let mut out = vec![vec![]; self.keys.len()]; let at: HashMap<(usize, &str), usize> = self.keys.iter().enumerate().map(|(i, k)| ((k.0, k.1.as_str()), i)).collect();
        for (m, (d, _)) in self.past.iter().enumerate() {
            let mut s = Run::new(d, &json!({}))?; s.run(&show)?; let col = s.totals.first().map(|t| t.2.clone()).unwrap_or_default(); let t = s.tables.values().find(|t| t.cols.iter().any(|c| c == "shown")).ok_or("nothing in this program says what a worker gets to see")?;
            let mut r = Run::new(d, &json!({}))?; r.trail = Some(vec![]); r.run(p)?; let mut had: HashMap<(usize, usize, bool), i128> = HashMap::new(); let mut order = vec![];
            for (cols, i, by) in r.trail.take().unwrap() { let own = cols == t.cols[..t.own]; let of = if own { Some(t) } else { s.tables.values().find(|x| x.cols[..x.own] == cols) }; let Some(k) = of.and_then(|x| Run::cell(x, i, &col)).and_then(|k| at.get(&(m, k.show().as_str())).copied()) else { continue }; let e = (k, i, own); if !had.contains_key(&e) { order.push(e) } *had.entry(e).or_insert(0) += by }
            for (k, i, own) in order { let see = |i: usize| Run::cell(t, i, "shown").filter(|v| !matches!(v, V::Nothing)).map(|v| v.show()).unwrap_or_default(); let text = if own { see(i) } else { (0..t.rows.len()).filter(|i| Run::cell(t, *i, &col).is_some_and(|v| v.show() == self.keys[k].1) && !see(*i).is_empty()).map(see).collect::<Vec<_>>().join("; ") }; let text = if text.is_empty() { "nothing at all".into() } else { text }; out[k].push((i, text, (had[&(k, i, own)] * 100 / ONE) as i64)) }
        } Ok(out)
    }
    /// Deduced and not guessed: takes the amount of a line without its condition, and works out in which rows the past months say that it happened. A row is marked only if the pennies leave no other way. Held lines that do the same amount are put aside for this, so a piece of a rule does not hide the rest of it.
    pub fn marks(&self, held: &[String], line: &str) -> Res<Vec<Mark>> {
        let line = same_line(line); join(&self.goal, &[&line])?; let all = self.rows(&everywhere(&self.goal, &line)?)?; let part = |l: &String| parse(&join(&self.goal, &[l]).unwrap_or_default()).and_then(|p| self.rows(&p)).is_ok_and(|v| v.iter().zip(&all).all(|(a, b)| a.iter().all(|x| b.iter().any(|y| y.0 == x.0 && y.1 == x.1 && (y.2 - x.2).abs() <= 1))));
        let rest: Vec<String> = held.iter().filter(|l| !part(l)).cloned().collect(); self.marks_in(&minus(&self.off(), &self.sum(&rest)), &line)
    }
    /// All known amounts at once. With many rules, a balance is hardly ever off by one amount alone. So for each balance Tacit goes through the small combinations of amounts and places, and weighs those that fit to the penny against how often a combination fits by chance. A place is marked only if nearly all of that weight agrees. Held lines stay as they are, and a combination may also put one right.
    pub fn together(&self, held: &[String], lines: &[String]) -> Res<Arc<Vec<(String, Vec<Mark>)>>> {
        Ok(self.counted(held, lines)?.0)
    }
    /// The same, and also how many places took each amount where it cannot say which: one list for each amount.
    pub fn counted(&self, held: &[String], lines: &[String]) -> Res<(Arc<Vec<(String, Vec<Mark>)>>, Arc<Vec<Vec<Among>>>)> {
        let amounts = self.amounts(lines); let key = format!("{}\n\n{}", held.join("\n"), amounts.join("\n")); if let (Some(x), Some(c)) = (self.read.lock().unwrap().get(&key), self.counts.lock().unwrap().get(&key)) { return Ok((x.clone(), c.clone())) } let (x, c) = self.read_together(held, &amounts)?; let (x, c) = (Arc::new(x), Arc::new(c)); self.read.lock().unwrap().insert(key.clone(), x.clone()); self.counts.lock().unwrap().insert(key, c.clone()); Ok((x, c))
    }
    fn read_together(&self, held: &[String], amounts: &[String]) -> Res<(Vec<(String, Vec<Mark>)>, Vec<Vec<Among>>)> {
        let amounts = amounts.to_vec(); let left = minus(&self.off(), &self.sum(held)); let mut all = vec![]; let mut fires: Vec<Vec<std::collections::HashSet<usize>>> = vec![];
        for a in &amounts { let w = action(a)?; all.push(self.seen_rows(&format!("* {a}"), || everywhere(&self.goal, a))?); let mut f = vec![std::collections::HashSet::new(); self.keys.len()]; for h in held.iter().filter(|h| action(h).is_ok_and(|x| x == w)) { for (k, r) in self.seen_rows(h, || parse(&join(&self.goal, &[h])?))?.iter().enumerate() { f[k].extend(r.iter().map(|x| x.0)) } } fires.push(f) }
        // Two amounts that do the same in every place are one amount, however they are written (`+= 8` and `+= 8.00`). Only the first is read. With both, neither could ever be read clearly.
        let same: Vec<bool> = { let mut had: std::collections::HashSet<(String, Vec<Vec<(usize, i64)>>)> = Default::default(); amounts.iter().zip(&all).map(|(a, v)| !had.insert((action(a).map(|x| x.0).unwrap_or_default(), v.iter().map(|b| b.iter().map(|r| (r.0, r.2)).collect()).collect()))).collect() };
        // For one balance: how likely each place is, and whether there is one clear reading. Likely combinations first, and the rest is weighed by how many there are.
        let one = |k: usize, often: &[f64]| -> (Vec<(usize, usize, f64)>, bool, Vec<(usize, usize)>) {
            let mut items: Vec<(usize, usize, i64, f64)> = all.iter().enumerate().filter(|(a, _)| !same[*a]).flat_map(|(a, v)| v[k].iter().enumerate().map(move |(i, r)| (a, i, r.0, r.2))).filter(|x| x.3 != 0).map(|(a, i, row, d)| { let on = fires[a][k].contains(&row); let p: f64 = if on { 0.03 } else { often[a] }; (a, i, if on { -d } else { d }, p / (1.0 - p)) }).collect(); items.sort_by(|a, b| b.3.total_cmp(&a.3)); if items.is_empty() { return (vec![], false, vec![]) }
            const NEAR: i64 = 500; const DEEP: usize = 10; struct Seen { n: usize, mass: f64, near: f64, fit: Vec<(f64, [usize; DEEP], usize)> }
            fn go(items: &[(usize, usize, i64, f64)], from: usize, on: &mut [usize; DEEP], n: usize, left: i64, weight: f64, least: f64, s: &mut Seen) { s.n += 1; s.mass += weight; if left == 0 { s.fit.push((weight, *on, n)) } else if left.abs() <= NEAR && n > 0 { s.near += weight } if n == DEEP || s.n > 1_000_000 { return } for i in from..items.len() { let w = weight * items[i].3; if w < least { break } on[n] = i; go(items, i + 1, on, n + 1, left - items[i].2, w, least, s) } }
            let mut least = 1e-2; let s = loop { let mut s = Seen { n: 0, mass: 0.0, near: 0.0, fit: vec![] }; go(&items, 0, &mut [0; DEEP], 0, left[k], 1.0, least, &mut s); if s.n > 60_000 || least < 1e-10 { break s } least /= 6.0 };
            let total: f64 = items.iter().map(|x| 1.0 + x.3).product(); let chance = (s.near + least) / (2 * NEAR) as f64 * (total / s.mass).max(1.0); let sum: f64 = s.fit.iter().map(|f| f.0).sum(); let mut w = vec![0.0; items.len()]; for f in &s.fit { for i in &f.1[..f.2] { w[*i] += f.0 } }
            // How many places took each amount, where no held line is: known when nearly all of the weight agrees on the number.
            let free = |i: usize| !fires[items[i].0][k].contains(&all[items[i].0][k][items[i].1].0); let mut many: HashMap<(usize, usize), f64> = HashMap::new(); for f in &s.fit { let mut c: Vec<(usize, usize)> = vec![]; for i in f.1[..f.2].iter().filter(|i| free(**i)) { match c.iter_mut().find(|x| x.0 == items[*i].0) { Some(x) => x.1 += 1, None => c.push((items[*i].0, 1)) } } for x in c { *many.entry(x).or_default() += f.0 } }
            let mut known: Vec<(usize, usize)> = vec![]; let mut had: Vec<usize> = vec![]; for i in 0..items.len() { let a = items[i].0; if !free(i) || had.contains(&a) { continue } had.push(a); let mut best = (0, sum - many.iter().filter(|x| x.0.0 == a).map(|x| x.1).sum::<f64>()); for (x, w) in &many { if x.0 == a && *w > best.1 { best = (x.1, *w) } } if best.1 / (sum + chance) >= 0.85 { known.push((a, best.0)) } }
            (items.iter().zip(&w).map(|(x, w)| (x.0, x.1, (w + chance * x.3 / (1.0 + x.3)) / (sum + chance))).collect(), sum / (sum + chance) >= 0.9, known)
        };
        // How often each amount happens is learnt from all balances together, also from those that can be read in several ways. An amount that nobody needs sinks to next to nothing.
        /* with many amounts each starts lower, so that a balance is not expected to have dozens of them */ let mut often = vec![(1.6 / same.iter().filter(|x| !**x).count().max(1) as f64).min(0.04); amounts.len()]; let mut out = vec![]; const ROUNDS: usize = 8; for round in 0..ROUNDS {
            let next = AtomicUsize::new(0); let found: Mutex<Vec<(usize, (Vec<(usize, usize, f64)>, bool, Vec<(usize, usize)>))>> = Mutex::new(vec![]); std::thread::scope(|t| for _ in 0..std::thread::available_parallelism().map_or(4, |n| n.get()) { t.spawn(|| loop { let k = next.fetch_add(1, SeqCst); if k >= self.keys.len() { break } let m = one(k, &often); found.lock().unwrap().push((k, m)) }); });
            out = found.into_inner().unwrap(); out.sort_by_key(|x| x.0); if round + 1 < ROUNDS { let mut n = vec![(0.1, 2.0); amounts.len()]; for (k, (m, _, _)) in &out { for (a, i, p) in m { if !fires[*a][*k].contains(&all[*a][*k][*i].0) { n[*a].1 += 1.0; n[*a].0 += p } } } often = n.iter().map(|x: &(f64, f64)| (x.0 / x.1).clamp(0.0003, 0.5)).collect() }
        }
        if held.is_empty() && std::env::var("TACIT_SEE").is_ok() { let clear = out.iter().filter(|x| x.1.1).count(); let mut v: Vec<(f64, &String)> = often.iter().cloned().zip(&amounts).collect(); v.sort_by(|a, b| b.0.total_cmp(&a.0)); eprintln!("READ {} amounts, {} of them the same as an earlier one, {clear} of {} balances clear", amounts.len(), same.iter().filter(|x| **x).count(), out.len()); for (i, (r, a)) in v.iter().filter(|x| !same[amounts.iter().position(|y| y == x.1).unwrap()]).enumerate() { eprintln!("RATE {i} {r:.4} {a}") } }
        // Where a place is neither marked yes nor no, but the number of places is known: that many of the unmarked places took the amount.
        let mut counts: Vec<Vec<Among>> = vec![vec![]; amounts.len()]; for (k, (m, clear, known)) in &out { if !*clear { continue } for (a, n) in known { let free: Vec<&(usize, usize, f64)> = m.iter().filter(|x| x.0 == *a && !fires[*a][*k].contains(&all[*a][*k][x.1].0)).collect(); let yes = free.iter().filter(|x| x.2 >= 0.85).count(); let rows: Vec<usize> = free.iter().filter(|x| x.2 < 0.85 && x.2 > 0.03).map(|x| all[*a][*k][x.1].0).collect(); if !rows.is_empty() && *n >= yes && n - yes <= rows.len() { counts[*a].push(Among { balance: *k, rows, many: n - yes }) } } }
        let out: Vec<(usize, Vec<(usize, usize, bool)>)> = out.into_iter().filter(|x| x.1.1).map(|(k, (m, _, _))| { let m = m.into_iter().filter_map(|(a, i, p)| { let on = fires[a][k].contains(&all[a][k][i].0); if p >= 0.85 { Some((a, i, !on)) } else if p <= 0.03 { Some((a, i, on)) } else { None } }).collect(); (k, m) }).collect();
        let mut marks: Vec<(String, Vec<Mark>)> = amounts.iter().map(|a| (a.clone(), vec![])).collect(); for (k, m) in out { for (a, i, yes) in m { let r = &all[a][k][i]; marks[a].1.push(Mark { balance: k, row: r.0, text: r.1.clone(), yes, hit: fires[a][k].contains(&r.0) }) } } Ok((marks, counts))
    }
    /// The pennies of an amount in each place.
    pub fn amounts_at(&self, line: &str) -> HashMap<(usize, usize), i64> { everywhere(&self.goal, line).and_then(|p| self.rows(&p)).unwrap_or_default().iter().enumerate().flat_map(|(k, v)| v.iter().map(move |r| ((k, r.0), r.2))).collect() }
    fn seen_rows(&self, key: &str, p: impl Fn() -> Res<Program>) -> Res<Arc<Rows>> { if let Some(x) = self.rows.lock().unwrap().get(key) { return Ok(x.clone()) } let x = Arc::new(self.rows(&p()?)?); self.rows.lock().unwrap().insert(key.into(), x.clone()); Ok(x) }
    /// The same, in what is left over for each balance.
    fn marks_in(&self, left: &[i64], line: &str) -> Res<Vec<Mark>> {
        let line = same_line(line); let all = self.rows(&everywhere(&self.goal, &line)?)?; let mine = self.rows(&parse(&join(&self.goal, &[&line])?)?)?; let mut out = vec![];
        for (k, rows) in all.iter().enumerate() {
            let n = rows.len(); if n == 0 || n > 16 { continue } let size: i64 = rows.iter().map(|r| r.2.abs()).sum(); if (1u64 << n) as f64 / (size + 1) as f64 > 0.05 { continue }
            let (mut both, mut any, mut ways) = (usize::MAX, 0usize, 0); for s in 0..1usize << n { if (0..n).filter(|i| s >> i & 1 == 1).map(|i| rows[i].2).sum::<i64>() == left[k] { both &= s; any |= s; ways += 1 } } if ways == 0 { continue }
            for (i, r) in rows.iter().enumerate() { let yes = both >> i & 1 == 1; if yes || any >> i & 1 == 0 { out.push(Mark { balance: k, row: r.0, text: r.1.clone(), yes, hit: mine[k].iter().any(|x| x.0 == r.0) }) } }
        } Ok(out)
    }
    /// What each fact is at each place.
    fn facts(&self, at: &str, lines: &[String]) -> Res<(Vec<String>, HashMap<(usize, usize), Vec<V>>)> {
        let p = parse(&self.goal)?; let of: HashMap<(usize, &str), usize> = self.keys.iter().enumerate().map(|(i, k)| ((k.0, k.1.as_str()), i)).collect(); let mut out = HashMap::new(); let names = facts(at, lines).1;
        for (m, (d, _)) in self.past.iter().enumerate() { let mut r = Run::new(d, &json!({}))?; r.facts = Some(facts(at, lines).0); r.run(&p)?; let col = r.totals.first().map(|t| t.2.clone()).unwrap_or_default(); for (cols, i, v) in r.facts.take().unwrap().seen { if let Some(k) = r.tables.values().find(|x| x.cols[..x.own] == cols).and_then(|x| Run::cell(x, i, &col)).and_then(|k| of.get(&(m, k.show().as_str())).copied()) { out.insert((k, i), v.into_iter().map(|x| match &x { V::Text(t) => number(t).map_or(x.clone(), V::Num), _ => x }).collect()); } } } Ok((names, out))
    }
    /// An agent gives a line with the right amount, and facts to look at. Tacit marks where the amount happened, and looks for the facts, and the limits on them, that tell those places from the others. Gives up to N lines, the best first. They are tries: the proof decides.
    pub fn conditions(&self, held: &[String], line: &str, lines: &[String], n: usize) -> Res<Vec<String>> {
        let m = self.marks(held, line)?; self.fit(line, &m, &[], lines, n)
    }
    /// The same for many amounts at once, read together. Gives up to N lines for each.
    pub fn conditions_together(&self, held: &[String], lines: &[String], facts: &[String], n: usize) -> Res<Vec<String>> { let (all, some) = self.counted(held, lines)?; Ok(std::thread::scope(|t| { let h: Vec<_> = all.iter().zip(some.iter()).map(|((l, m), some)| t.spawn(move || {
        let mut got = self.fit(l, m, some, facts, n).unwrap_or_default();
        // Two rules can have the same amount, or a held line is a piece of one. So it also looks for what tells the places that no held line reaches.
        if m.iter().any(|x| x.hit) { let rest: Vec<Mark> = m.iter().filter(|x| !x.hit).cloned().collect(); got.extend(self.fit(l, &rest, some, facts, n).unwrap_or_default()) } got })).collect(); h.into_iter().flat_map(|x| x.join().unwrap()).collect() })) }
    /// `some` are places of which only the number is known: in this balance, so many of these places took the amount. A condition fits such a balance when it picks exactly that many of them.
    fn fit(&self, line: &str, m: &[Mark], some: &[Among], lines: &[String], n: usize) -> Res<Vec<String>> {
        let line = same_line(line); let (at, does) = action(&line)?; let name = line.split_whitespace().nth(1).unwrap_or("x").to_string(); let (names, seen) = self.facts(&at, lines)?; let m: Vec<(&Mark, &Vec<V>)> = m.iter().filter_map(|x| seen.get(&(x.balance, x.row)).map(|v| (x, v))).collect();
        // The rows: first the marked places, then the places of which only the number is known. While conditions are looked for, those stand as places where it may have happened. The cost counts them as they are.
        let mut vals: Vec<&Vec<V>> = m.iter().map(|x| x.1).collect(); let mut yes: Vec<bool> = m.iter().map(|x| x.0.yes).collect(); let mut of: Vec<Option<usize>> = vec![None; vals.len()]; let mut need: Vec<usize> = vec![];
        for g in some { let r: Vec<&Vec<V>> = g.rows.iter().filter_map(|row| seen.get(&(g.balance, *row))).collect(); if r.len() < g.rows.len() { continue } for v in r { vals.push(v); yes.push(g.many > 0); of.push(Some(need.len())) } need.push(g.many) }
        let all = m.iter().filter(|x| x.0.yes).count() + need.iter().sum::<usize>(); if all < 4 { return Ok(vec![]) } let cost = |pick: &[bool], parts: usize| -> Option<f64> { let (mut miss, mut bad) = (0, 0); let mut c = vec![0usize; need.len()]; for (i, p) in pick.iter().enumerate() { match of[i] { Some(g) => c[g] += *p as usize, None => { miss += (yes[i] && !p) as usize; bad += (!yes[i] && *p) as usize } } } for (c, n) in c.iter().zip(&need) { miss += n.saturating_sub(*c); bad += c.saturating_sub(*n) } (miss * 10 <= all * 3).then_some((miss + bad) as f64 + parts as f64) };
        let counted = (!need.is_empty()).then_some((&of[..], &need[..]));
        let mut best: Vec<(f64, Vec<String>, Vec<bool>)> = vec![(cost(&vec![true; vals.len()], 0).unwrap(), vec![], vec![true; vals.len()])]; let mut beam = best.clone();
        for _ in 0..3 {
            let mut more: Vec<(f64, Vec<String>, Vec<bool>)> = vec![]; for (_, texts, on) in &beam { for (f, fact) in names.iter().enumerate() { let v: Vec<&V> = vals.iter().map(|x| &x[f]).collect(); for (t, pick) in limits(fact, &v, &yes, on, counted) { if texts.contains(&t) { continue } let pick: Vec<bool> = pick.iter().zip(on).map(|(a, b)| *a && *b).collect(); if pick == *on { continue } let t = [&texts[..], &[t]].concat(); if let Some(c) = cost(&pick, t.len()) { more.push((c, t, pick)) } } } }
            more.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.iter().map(|t| t.len()).sum::<usize>().cmp(&b.1.iter().map(|t| t.len()).sum::<usize>()))); let mut had: Vec<Vec<bool>> = vec![]; more.retain(|x| !had.contains(&x.2) && { had.push(x.2.clone()); had.len() <= 12 }); if more.is_empty() { break } best.extend(more.iter().cloned()); beam = more;
        }
        best.sort_by(|a, b| a.0.total_cmp(&b.0)); let mut out: Vec<String> = vec![]; for (_, t, _) in best { let l = format!("try {name} at {at}:{} {does}", if t.is_empty() { String::new() } else { format!(" when {}", t.join(" and ")) }); if out.len() < n && !out.contains(&l) && self.does(&same_line(&l)).is_ok() { out.push(l) } } Ok(out)
    }
    /// The different amounts in a list of lines, one line for each, whatever their conditions are.
    fn amounts(&self, lines: &[String]) -> Vec<String> { let mut had: Vec<(String, String)> = vec![]; let mut out = vec![]; for l in lines { if let Ok(a) = action(l) { if !had.contains(&a) { let name = same_line(l).split_whitespace().nth(1).unwrap_or("x").to_string(); out.push(format!("rule {name} at {}: {}", a.0, a.1)); had.push(a) } } } out }
    /// Amounts that are still missing somewhere with the held lines in place: the ones that happen in the most places first.
    /// The amounts that single balances show, each with the number of balances. Where one rule alone is behind a wrong balance, the pennies left over are that rule's amount: a flat sum, or a share of one of the bases in steps of 0.25%, in one place or in several places of that balance together. An amount is named when it is the whole leftover in 3 balances or more. It is left out when another one explains every balance it explains. Most balances first. Nothing is guessed, and no model is asked. A place is where an amount can go (`at invoice: left`), and a base is what it can be a share of (`full`). Where the pennies cannot say in which place a flat sum belongs, it is the first place given.
    pub fn amounts_seen(&self, held: &[String], places: &[String], bases: &[String], n: usize) -> Res<Vec<(String, usize)>> { self.amounts_seen_also(held, places, bases, n, &[]) }
    /// The same, and it also looks for the amounts in `also`: candidates that someone named, such as a share of something that is not among the bases. They are held to the same test, so a candidate that does not show in the pennies yet is left out, and waits until more is held. A candidate that is a flat sum or a share of one of the bases is not taken from there: the search has those already.
    pub fn amounts_seen_also(&self, held: &[String], places: &[String], bases: &[String], n: usize, also: &[String]) -> Res<Vec<(String, usize)>> {
        let left = minus(&self.off(), &self.sum(held)); const SEEN: usize = 3; /** how many places of one balance an amount is tried on together */ const TOGETHER: usize = 3; let pounds = |d: i64| { let d = d.abs(); if d % 100 == 0 { format!("{}", d / 100) } else { format!("{}.{:02}", d / 100, d % 100) } };
        let places: Vec<(String, String)> = places.iter().filter_map(|p| { let p = p.trim().strip_prefix("at ").unwrap_or(p.trim()); p.split_once(':').map(|(a, b)| (a.trim().to_string(), b.trim().to_string())) }).filter(|p| !p.0.is_empty() && !p.1.is_empty()).collect(); if places.is_empty() { return Err("`amounts_seen` needs places where an amount can go, such as `at invoice: left`".into()) }
        // Which places does each balance have? An amount of 1 in every place tells.
        let there: Vec<Option<Arc<Rows>>> = places.iter().map(|(at, what)| { let probe = format!("rule p at {at}: {what} += 1"); self.seen_rows(&format!("* {probe}"), || everywhere(&self.goal, &probe)).ok() }).collect(); let several: Vec<bool> = there.iter().map(|r| r.as_ref().is_some_and(|r| r.iter().any(|v| v.len() > 1))).collect();
        // (the amount, whether a balance has one place for it)
        let mut lines: Vec<(String, bool)> = vec![];
        // Flat sums. A sum that is the whole leftover of some balance is counted there, and also where twice or three times that sum is left and the balance has that many places. Two such balances or more say that the sum belongs where a balance has several places. Otherwise the pennies cannot say where it belongs, and it is put in the first place given: a program can ask again with the places in another order. Each sum is named in one place only: the same sum in two places would be two amounts that do the same.
        let mut whole: BTreeMap<i64, usize> = BTreeMap::new(); for d in left.iter().filter(|d| **d != 0) { *whole.entry(*d).or_default() += 1 }
        let many = several.iter().position(|x| *x);
        for (d, n1) in &whole { let n2 = many.map_or(0, |i| left.iter().enumerate().filter(|(k, l)| (2..=TOGETHER as i64).any(|m| **l == m * d && there[i].as_ref().is_some_and(|r| r[*k].len() >= m as usize))).count()); let i = match many { Some(i) if n2 >= 2 => i, _ => 0 }; if n1 + if several[i] { n2 } else { 0 } >= SEEN { lines.push((format!("at {}: {} {} {}", places[i].0, places[i].1, if *d > 0 { "+=" } else { "-=" }, pounds(*d)), !several[i])) } }
        // Shares of a base, in one place or in two or three together. What the base is in each place comes from the program itself, as an amount of 100% of it.
        let mut probes: Vec<(usize, Arc<Rows>)> = vec![]; let mut shares: Vec<(usize, String, bool)> = vec![]; for (i, (at, what)) in places.iter().enumerate() { for b in bases { let b = b.trim(); if b.is_empty() { continue } let of = if b.chars().all(|c| c.is_alphanumeric() || c == '_' || c == '.') { b.to_string() } else { format!("({b})") }; let probe = format!("rule p at {at}: {what} += 100% of {of}"); let Ok(rows) = self.seen_rows(&format!("* {probe}"), || everywhere(&self.goal, &probe)) else { continue }; probes.push((i, rows.clone()));
            let mut tally: BTreeMap<i64, Vec<usize>> = BTreeMap::new(); for (k, v) in rows.iter().enumerate() { let d = left[k]; if d == 0 { continue } let v: Vec<i64> = v.iter().map(|r| r.2).filter(|x| *x != 0).take(12).collect(); let mut sums: Vec<(i64, usize)> = vec![]; for a in 0..v.len() { sums.push((v[a], 1)); if several[i] && TOGETHER >= 2 { for b in a + 1..v.len() { sums.push((v[a] + v[b], 2)); if TOGETHER >= 3 { for c in b + 1..v.len() { sums.push((v[a] + v[b] + v[c], 3)) } } } } }
                for (base, m) in sums { if base == 0 { continue } let q = (d as f64 * 10000.0 / base as f64 / 25.0).round() as i64 * 25; if q == 0 || q.abs() > 10000 || (base as f64 * q as f64 / 10000.0 - d as f64).abs() > m as f64 { continue } let t = tally.entry(q).or_default(); if t.last() != Some(&k) { t.push(k) } } }
            for (q, ks) in tally { if ks.len() >= SEEN { let h = q.abs(); let pc = if h % 100 == 0 { format!("{}", h / 100) } else { format!("{}", h as f64 / 100.0) }; shares.push((ks.len(), format!("at {at}: {what} {} {pc}% of {of}", if q > 0 { "+=" } else { "-=" }), !several[i])) } } } }
        shares.sort_by(|a, b| b.0.cmp(&a.0)); lines.extend(shares.into_iter().take(4 * n.max(10)).map(|x| (x.1, x.2)));
        // What someone else named. A flat sum, or a share of one of the bases, is left to Tacit's own search above: that has every one of them already, and it knows in which place a sum belongs. The same sum named again in another place would be two amounts that do the same. So only what the search cannot say is taken from the candidates.
        for a in self.amounts(also) { let Ok((at, does)) = action(&a) else { continue }; let l = format!("at {at}: {does}"); if lines.iter().any(|x| x.0 == l) { continue } let line = format!("rule x {l}"); let Ok(rows) = self.seen_rows(&format!("* {line}"), || everywhere(&self.goal, &line)) else { continue };
            let all: Vec<(usize, usize, i64)> = rows.iter().enumerate().flat_map(|(k, v)| v.iter().map(move |r| (k, r.0, r.2))).filter(|x| x.2 != 0).collect(); if all.is_empty() || all.iter().all(|x| x.2 == all[0].2) { continue }
            let i = places.iter().position(|p| p.0 == at && does.starts_with(&format!("{} ", p.1))); let said = probes.iter().filter(|p| Some(p.0) == i).any(|(_, base)| { let of: HashMap<(usize, usize), i64> = base.iter().enumerate().flat_map(|(k, v)| v.iter().map(move |r| ((k, r.0), r.2))).collect(); let Some(big) = all.iter().filter(|x| of.get(&(x.0, x.1)).is_some_and(|b| *b != 0)).max_by_key(|x| of[&(x.0, x.1)].abs()) else { return false }; let q = (big.2 as f64 * 10000.0 / of[&(big.0, big.1)] as f64 / 25.0).round() * 25.0; q != 0.0 && all.iter().all(|x| of.get(&(x.0, x.1)).is_some_and(|b| (*b as f64 * q / 10000.0 - x.2 as f64).abs() <= 1.0)) }); if said { continue }
            lines.push((l, rows.iter().all(|v| v.len() <= 1))) }
        // To the penny, by the program: in which balances is this amount, in some of its places, the whole leftover?
        let fits = |v: &[(usize, String, i64)], d: i64| -> bool { let p: Vec<i64> = v.iter().map(|r| r.2).filter(|x| *x != 0).take(12).collect(); (0..p.len()).any(|a| p[a] == d || (TOGETHER >= 2 && (a + 1..p.len()).any(|b| p[a] + p[b] == d || (TOGETHER >= 3 && (b + 1..p.len()).any(|c| p[a] + p[b] + p[c] == d))))) };
        let mut seen: Vec<(String, Vec<usize>, bool)> = vec![]; for (l, one) in lines { let line = format!("rule x {l}"); let Ok(rows) = self.seen_rows(&format!("* {line}"), || everywhere(&self.goal, &line)) else { continue }; let ks: Vec<usize> = rows.iter().enumerate().filter(|(k, v)| left[*k] != 0 && fits(v, left[*k])).map(|x| x.0).collect(); if ks.len() >= SEEN { seen.push((l, ks, one)) } }
        // An amount with one place in a balance goes first unless the other kind explains two balances more: a single chance must not move a customer's amount onto the invoices.
        seen.sort_by_key(|x| std::cmp::Reverse(2 * x.1.len() + if x.2 { 3 } else { 0 })); let mut out: Vec<(String, Vec<usize>)> = vec![]; for (l, ks, _) in seen { if !out.iter().any(|o| ks.iter().all(|k| o.1.contains(k))) { out.push((l, ks)) } }
        out.sort_by_key(|x| std::cmp::Reverse(x.1.len())); Ok(out.into_iter().take(n).enumerate().map(|(i, (l, ks))| (format!("rule a{} {l}", i + 1), ks.len())).collect())
    }
    fn still_missing(&self, held: &[String], lines: &[String]) -> Vec<String> {
        let Ok(all) = self.together(held, lines) else { return vec![] }; let mut v: Vec<(usize, String)> = all.iter().filter_map(|(l, m)| { let n = m.iter().filter(|x| x.yes && !x.hit).count(); (n >= 4).then_some((n, l.clone())) }).collect(); v.sort_by_key(|x| std::cmp::Reverse(x.0)); v.into_iter().map(|x| as_try(&x.1)).collect()
    }
    /// What a worker gets to see of that: rows where it happened, and rows where it did not, and first of all those that the line gets wrong.
    /// How a line stands against what was read from the pennies with all these amounts together: the places it picks where its amount happened, those it misses, and those it picks where the amount did not happen. Only a measure. The proof does not use it.
    pub fn agrees(&self, held: &[String], among: &[String], line: &str) -> Res<(usize, usize, usize)> {
        let line = same_line(line); let a = action(&line)?; let mut all = among.to_vec(); all.push(line.clone()); let mine = self.seen_rows(&line, || parse(&join(&self.goal, &[&line])?))?; let read = self.together(held, &all)?; let m = read.iter().find(|x| !x.1.is_empty() && action(&x.0).is_ok_and(|b| b == a)); let hit = |m: &Mark| mine[m.balance].iter().any(|r| r.0 == m.row);
        Ok(m.map_or((0, 0, 0), |m| (m.1.iter().filter(|m| m.yes && hit(m)).count(), m.1.iter().filter(|m| m.yes && !hit(m)).count(), m.1.iter().filter(|m| !m.yes && hit(m)).count())))
    }
    fn where_it_happened(&self, held: &[String], line: &str, among: &[String], n: usize, seed: u64) -> Res<String> {
        let read = |line: &str| -> Res<Vec<Mark>> { if among.is_empty() { return self.marks(held, line) } let line = same_line(line); let a = action(&line)?; let mut all = among.to_vec(); all.push(line.clone()); let mine = self.seen_rows(&line, || parse(&join(&self.goal, &[&line])?))?; Ok(self.together(held, &all)?.iter().find(|x| action(&x.0).is_ok_and(|b| b == a)).map(|x| x.1.iter().map(|m| Mark { hit: mine[m.balance].iter().any(|r| r.0 == m.row), ..m.clone() }).collect()).unwrap_or_default()) };
        let m = match read(line) { Ok(m) => m, Err(e) => return Ok(format!("This line does not run. The error is: {e}\n")) }; let c = |yes: bool, hit: bool| m.iter().filter(|x| x.yes == yes && x.hit == hit).count(); if c(true, true) + c(true, false) == 0 { return Ok("Nowhere in the past months is exactly this amount missing. So the amount is wrong, and not only the condition.\n".into()) }
        let mut t = format!("The amount of this line was looked for everywhere, without its condition. It happened in {} places, and your condition picks {} of them. It did not happen in {} places, and your condition picks {} of those by mistake.\n", c(true, true) + c(true, false), c(true, true), c(false, true) + c(false, false), c(false, true)); let mut s = seed; let about = self.shown(&[])?;
        for yes in [true, false] { t += if yes { "\nIT HAPPENED HERE\n" } else { "\nIT DID NOT HAPPEN HERE\n" }; let mut v: Vec<&Mark> = m.iter().filter(|x| x.yes == yes).collect(); for i in (1..v.len()).rev() { v.swap(i, (next(&mut s) % (i as u64 + 1)) as usize) } let about = &about; let (wrong, right): (Vec<&Mark>, Vec<&Mark>) = v.into_iter().partition(|x| x.hit != yes); let a = wrong.len().min(n - right.len().min(n / 2)); let mut v: Vec<&Mark> = wrong.into_iter().take(a).chain(right).take(n).collect(); v.sort_by(|a, b| a.text.cmp(&b.text)); for x in v { let k = &self.keys[x.balance]; t += &format!("- {}, {}: {}{}\n", about[x.balance].0, k.1, x.text, match (yes, x.hit) { (true, false) => "  (your line misses this one)", (false, true) => "  (your line picks this one by mistake)", _ => "" }) } } Ok(t)
    }
    /// Some balances to look at: half of them the ones with the fewest rows, the rest as they come. Each worker sees others.
    fn cases(&self, lines: &[&str], now: &[i64], by: &str, n: usize, seed: u64, yes: impl Fn(usize) -> bool) -> Res<String> {
        let s = self.shown(lines)?; let mut v: Vec<usize> = (0..self.keys.len()).filter(|i| yes(*i) && !s[*i].1.is_empty()).collect(); let mut r = seed; for i in (1..v.len()).rev() { v.swap(i, (next(&mut r) % (i as u64 + 1)) as usize) }
        let mut few = v.clone(); few.sort_by_key(|i| s[*i].1.len()); few.truncate(n / 2); let rest: Vec<usize> = v.into_iter().filter(|i| !few.contains(i)).take(n - few.len()).collect();
        Ok(few.into_iter().chain(rest).map(|i| { let d = self.right[i] - now[i]; format!("{}, {}: {by} says {}, right is {} ({})\n{}", s[i].0, self.keys[i].1, cash(now[i]), cash(self.right[i]), if d == 0 { "the same".into() } else { format!("{} {}", cash(d.abs()), if d > 0 { "more" } else { "less" }) }, s[i].1.iter().map(|x| format!("  - {x}\n")).collect::<String>()) }).collect())
    }
    fn measure(&self, me: &mut Me, held: &[String], left: &[String], reply: &str) -> Res<V> {
        let end = |line: V, done: bool, says: String, s: Score, h: Help| Ok(record(vec![("line", line), ("done", V::Bool(done)), ("says", V::Text(says)), ("fixed", V::Num(s.fixed as i128 * ONE)), ("spoiled", V::Num(s.spoiled as i128 * ONE)), ("helps", V::Num(h.helps as i128 * ONE)), ("hurts", V::Num(h.hurts as i128 * ONE)), ("seems", V::Bool(h.is_enough()))])); let no = Help::default();
        let l = match one_line(reply) { Ok(l) => l, Err(e) => { self.note(json!({"event": "measure", "who": me.who, "line": null, "error": e})); return end(V::Nothing, false, e, Score::default(), no) } };
        if me.tried.contains(&l) { return end(V::Text(as_try(&l)), true, "You gave the same line before.".into(), Score::default(), no) } me.tried.push(l.clone());
        let h: Vec<&str> = held.iter().map(|s| s.as_str()).collect(); let before = self.balances(&h)?; let stay = self.beyond(held, &l); let with: Vec<&str> = stay.iter().chain([&l]).map(|s| s.as_str()).collect();
        let now = match self.balances(&with) { Ok(n) => n, Err(e) => { self.note(json!({"event": "measure", "who": me.who, "line": l, "error": e})); return end(V::Nothing, false, format!("Your line does not run. The error is:\n{e}"), Score::default(), no) } };
        let s = self.score(&before, &now); self.note(json!({"event": "measure", "who": me.who, "line": l, "fixed": s.fixed, "wrong": s.wrong, "spoiled": s.spoiled, "fine": s.fine}));
        let mut t = format!("Your line puts right {} of the {} balances that were wrong, and spoils {} of the {} that were right. It changes {} balances.\n", s.fixed, s.wrong, s.spoiled, s.fine, before.iter().zip(&now).filter(|(a, b)| a != b).count());
        let gone: Vec<String> = held.iter().filter(|x| !stay.contains(x)).map(|x| format!("`{}`", same_line(x))).collect(); if !gone.is_empty() { t = format!("Your line was tried in the place of {}, which {} a part of the same.\n{t}", gone.join(" and "), if gone.len() == 1 { "does" } else { "do" }) }
        if s.fixed > 0 && s.spoiled == 0 { t += "So it has earned its place. It may still be only a part of one house rule, or a little too wide.\n" } else if self.adds(held, &stay, &l) { t += "It earns its place all the same. The program is right more often with it, and what it spoils was wrong with the starting program too. Another house rule may be behind those.\n" } else {
            let all: Vec<String> = held.iter().chain(left).cloned().collect(); let (g, n) = self.best(&all, Some(&l), 3); if n > 0 && g.len() > 1 { t += &format!("On its own it has not earned its place. But together with {} it puts right {n} and spoils none.\n", g.iter().filter(|x| **x != l).map(|x| format!("`{x}`")).collect::<Vec<_>>().join(" and ")) } else if s.fixed > 0 { t += "So it has not earned its place.\n" } }
        // With a lot to find, a right line hardly ever puts a whole balance right. So it also hears whether there is less left to explain.
        let help = self.beside(&stay, &l); if help.on && (s.fixed == 0 || s.spoiled > 0) { t += &if help.is_enough() { format!("It seems to help: {} balances are closer to being explained with it, and {} are further away. So it is tried from here on, and it is not proven yet.\n", help.helps, help.hurts) } else { format!("{} balances are closer to being explained with it, and {} are further away. That is not enough to say that it helps: it may be right on only a part of what it touches, or a little off.\n", help.helps, help.hurts) } } else if s.fixed == 0 { t += "It does not bring the balances closer to being explained either.\n" }
        let seed = hash(&format!("{}{}", me.who, me.tried.len())); let a = self.cases(&with, &now, "with your line the program", 4, seed, |i| before[i] != self.right[i] && now[i] != self.right[i] && now[i] != before[i])?; if !a.is_empty() { t += &format!("\nCHANGED BY YOUR LINE, AND STILL WRONG\n{a}") }
        let a = self.cases(&with, &now, "with your line the program", 3, seed ^ 1, |i| before[i] == self.right[i] && now[i] != self.right[i])?; if !a.is_empty() { t += &format!("\nSPOILED BY YOUR LINE\n{a}") }
        let a = self.cases(&with, &now, "with your line the program", 3, seed ^ 2, |i| now[i] == before[i] && now[i] != self.right[i])?; if !a.is_empty() { t += &format!("\nNOT CHANGED BY YOUR LINE, AND WRONG\n{a}") }
        end(V::Text(as_try(&l)), s.wrong == s.fixed && s.spoiled == 0, t, s, help)
    }
    /// Many lines in one answer. Measuring is free and asking is not, so a worker can try a whole list of conditions at once, and hears how they compare.
    fn measure_each(&self, me: &mut Me, held: &[String], left: &[String], reply: &str) -> Res<V> {
        let given: Vec<String> = block(reply).unwrap_or_default().iter().filter(|l| l.starts_with("rule ") || l.starts_with("try ")).map(|l| same_line(l)).take(40).collect(); let mut mine: Vec<String> = vec![]; for l in given { if !mine.contains(&l) { mine.push(l) } }
        let new: Vec<String> = mine.iter().filter(|l| !me.tried.contains(l)).cloned().collect(); me.tried.extend(new.iter().cloned()); let off = self.off(); let start = self.sum(held); let left_over = minus(&off, &start); let base = length(&left_over, 1.0); let now: Vec<i64> = self.start.iter().zip(&start).map(|(a, b)| a + b).collect();
        let (mut good, mut bad) = (vec![], vec![]); for l in &mine { match &*self.does(l) { Ok(d) => { let s = self.score(&now, &plus(&now, d)); let n = (0..d.len()).filter(|i| d[*i] != 0).count(); good.push((s, base - length(&minus(&left_over, d), 1.0), n, l.clone())) } Err(e) => bad.push((l.clone(), e.clone())) } }
        good.sort_by(|a, b| (b.0.fixed as i64 - b.0.spoiled as i64, b.1).partial_cmp(&(a.0.fixed as i64 - a.0.spoiled as i64, a.1)).unwrap()); self.note(json!({"event": "measure each", "who": me.who, "lines": good.iter().map(|x| json!([x.3, x.0.fixed, x.0.spoiled])).collect::<Vec<_>>(), "errors": bad.len()}));
        let mut t = String::new(); if mine.is_empty() { t += "There is no code block with lines that begin with `rule NAME at WAYPOINT:` in your answer.\n" } else { t += &format!("Each line was tried by itself, beside the program as it is. {} balances were wrong and {} were right. The best first:\n", good.first().map_or(0, |x| x.0.wrong), good.first().map_or(0, |x| x.0.fine)); for (s, saves, n, l) in &good { t += &format!("- `{l}` changes {n}, puts right {}, spoils {}{}\n", s.fixed, s.spoiled, if *n > 0 && s.fixed <= s.spoiled && *saves > 8.0 { ", and leaves less to explain" } else { "" }) } for (l, e) in bad.iter().take(5) { t += &format!("- `{l}` does not run: {e}\n") } }
        let lines: Vec<String> = good.iter().filter(|x| x.2 > 0).map(|x| as_try(&x.3)).collect(); let mut r = vec![("lines", list(lines)), ("done", V::Bool(!mine.is_empty() && new.is_empty()))]; let mut num = [0, 0]; let mut best = V::Nothing; let mut seems = false;
        if let Some((s, _, n, l)) = good.first().filter(|x| x.2 > 0) {
            let _ = n; best = V::Text(as_try(l)); num = [s.fixed, s.spoiled]; seems = self.beside(held, l).is_enough(); if s.fixed == s.wrong && s.spoiled == 0 { r[1].1 = V::Bool(true) } let h: Vec<&str> = held.iter().map(|s| s.as_str()).collect(); let with = [&h[..], &[l.as_str()]].concat(); let then = self.balances(&with)?; if self.adds(held, held, l) { t += "\nThe first of them earns its place. It may still be only a part of one house rule, or a little too wide.\n" } else { let all: Vec<String> = held.iter().chain(left).chain(good.iter().map(|x| &x.3)).cloned().collect(); if all.len() <= 60 { let (g, n) = self.best(&all, Some(l), 2); if n > 0 && g.len() > 1 { t += &format!("\nThe first of them earns its place together with {}: they put right {n} and spoil none.\n", g.iter().filter(|x| *x != l).map(|x| format!("`{x}`")).collect::<Vec<_>>().join(" and ")) } } }
            let seed = hash(&format!("{}{}", me.who, me.tried.len())); for (what, n, a) in [("SPOILED BY THE FIRST ONE", 3, self.cases(&with, &then, "with that line the program", 3, seed ^ 1, |i| now[i] == self.right[i] && then[i] != self.right[i])?), ("NOT CHANGED BY THE FIRST ONE, AND WRONG", 3, self.cases(&with, &then, "with that line the program", 3, seed ^ 2, |i| then[i] == now[i] && then[i] != self.right[i])?)] { let _ = n; if !a.is_empty() { t += &format!("\n{what}\n{a}") } }
        }
        r.extend([("best", best), ("says", V::Text(t)), ("fixed", V::Num(num[0] as i128 * ONE)), ("spoiled", V::Num(num[1] as i128 * ONE)), ("seems", V::Bool(seems))]); Ok(record(r))
    }
    /// The search above looks at five lines at most, and a program can need more. This goes on from the group it found, with one more line or two at a time, and by the same measure: the whole group puts more right than before, and spoils nothing that the starting program had right.
    fn more(&self, mut g: Vec<String>, mut n: usize, left: &[String]) -> (Vec<String>, usize) {
        let (v, off) = (self.different(left), self.off()); loop {
            let sum = self.sum(&g); let free: Vec<&(String, Vec<i64>)> = v.iter().filter(|x| !g.contains(&x.0)).collect(); let mut best = (n, vec![]);
            for i in 0..free.len() { for j in i..free.len() {
                let mut fixed = 0; let fine = (0..off.len()).all(|k| { let s = sum[k] + free[i].1[k] + if j > i { free[j].1[k] } else { 0 }; if off[k] == 0 { s == 0 } else { fixed += (s == off[k]) as usize; true } });
                let on = if j > i { vec![i, j] } else { vec![i] }; if fine && (fixed > best.0 || fixed == best.0 && on.len() < best.1.len()) { best = (fixed, on) }
            } }
            if best.1.is_empty() { return (g, n) } n = best.0; g.extend(best.1.iter().map(|i| free[*i].0.clone()));
        }
    }
    /// Does the proof take this line beside those that are held? They are measured together, against the starting program.
    fn adds(&self, held: &[String], stay: &[String], l: &str) -> bool { let s = |v: &[String]| self.score(&self.start, &self.sum(v).iter().zip(&self.start).map(|(a, b)| a + b).collect::<Vec<_>>()); let (a, b) = (s(held), s(&[stay, &[l.to_string()]].concat())); b.spoiled == 0 && b.fixed > a.fixed }
    /// The held lines that stay beside this one. A line that does a whole rule takes the place of the pieces of it: on top of them it would do the same thing twice, and look wrong.
    fn beyond(&self, held: &[String], l: &str) -> Vec<String> {
        let d = self.does(l); let Ok(d) = &*d else { return held.to_vec() }; let off = self.off(); let mut stay = held.to_vec(); let mut sum = plus(&self.sum(held), d); let right = |s: &[i64]| s.iter().zip(&off).filter(|(a, b)| a == b).count();
        loop { let now = right(&sum); let best = stay.iter().enumerate().filter_map(|(i, x)| self.does(x).as_ref().as_ref().ok().map(|y| (right(&minus(&sum, y)), i))).max_by_key(|x| (x.0, std::cmp::Reverse(x.1))); match best { Some((n, i)) if n > now => { if let Ok(y) = &*self.does(&stay[i]) { sum = minus(&sum, y) } stay.remove(i); } _ => return stay } }
    }
    fn off(&self) -> Vec<i64> { self.right.iter().zip(&self.start).map(|(r, s)| r - s).collect() }
    /// What these lines change together.
    fn sum(&self, lines: &[String]) -> Vec<i64> { let mut s = vec![0; self.start.len()]; for l in lines { if let Ok(d) = &*self.does(l) { for (a, b) in s.iter_mut().zip(d) { *a += b } } } s }
    /// The lines that run and change something. Of those that change the same, the first one.
    fn different(&self, lines: &[String]) -> Vec<(String, Vec<i64>)> { let mut v: Vec<(String, Vec<i64>)> = vec![]; for l in lines { if let Ok(d) = &*self.does(l) { if d.iter().any(|x| *x != 0) && !v.iter().any(|x| x.1 == *d) { v.push((l.clone(), d.clone())) } } } v }
    pub fn prove(&self, left: &[String]) -> Res<Vec<String>> {
        let many = self.different(left).len(); let (g, n) = self.best(left, None, match many { 0..=25 => 5, 26..=40 => 4, 41..=80 => 3, _ => 2 }); let (g, n) = self.more(g, n, left);
        // With a lot to find, hardly any balance comes right by itself, and that search stops early. So it also starts from the lines that seem to help.
        let v = self.different(left); let off = self.off(); let does: Vec<Vec<i64>> = v.iter().map(|x| x.1.clone()).collect(); let (g, n) = if n == off.iter().filter(|x| **x != 0).count() { (g, n) } else { let from: Vec<usize> = helps(&off, &does).iter().enumerate().filter(|x| x.1.is_enough()).map(|x| x.0).collect(); let (c, m) = climb(&off, &does, &from); if m > n { (c.iter().map(|i| v[*i].0.clone()).collect(), m) } else { (g, n) } };
        let h: Vec<&str> = g.iter().map(|s| s.as_str()).collect(); let s = self.score(&self.start, &self.balances(&h)?);
        // The sum is checked by running them together. If they do not add up, they are taken in one at a time.
        let g = if s.spoiled == 0 && s.fixed == n { g } else { gather(&self.goal, &[], left, &self.past)?.0 }; self.note(json!({"event": "prove", "left": left.len(), "held": g, "fixed": s.fixed, "wrong": s.wrong, "spoiled": s.spoiled, "seconds": self.began.elapsed().as_secs_f64()})); Ok(g)
    }
}
/// How a line does beside the others that were left behind, when a whole balance is hardly ever right yet. What counts is what is left over once the lines have done their work: with the right lines that gets shorter to write down, because more of it is nothing at all, or the same amount again and again.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Help {
    /// It belongs to the set of lines with the shortest leftovers.
    pub on: bool,
    /// How much longer they get without it, in bits.
    pub saves: f64,
    /// How much longer they get if its amounts are 3 or 7 percent off. A line that only resembles a rule does not mind.
    pub exact: f64,
    /// 0 if it looks right on all the balances it touches. The further below 0, the more it looks right on only some of them: a line that stands in for a rule nobody has found.
    pub whole: f64,
    /// How often it is in, exactly as written, over many sets of lines that explain the leftovers well. From 0 to 1.
    pub often: f64,
    /// Balances that are shorter to write down with it, and longer.
    pub helps: usize, pub hurts: usize,
}
impl Help {
    /// The three signs in one number. The weights were fitted on practice companies, see bets/08-helps.
    pub fn mark(&self) -> f64 { W[0] * self.often + W[1] * self.whole.max(-30.0) + W[2] * (1.0 + self.exact.max(0.0)).ln() }
    /// Enough to be tried. It is not proof.
    pub fn is_enough(&self) -> bool { self.on && self.mark() >= W[3] }
}
const W: [f64; 4] = [2.57, 0.104, 0.483, 0.75];
/// What it takes to write down one amount that is left over, in bits.
fn bits(e: i64, per: f64) -> f64 { if e == 0 { 1.0 } else { 3.0 + per * (1.0 + e.abs() as f64).log2() } }
fn length(left: &[i64], per: f64) -> f64 { let mut v = left.to_vec(); v.sort_unstable(); let n = v.len() as f64; let (mut i, mut t) = (0, 0.0); while i < v.len() { let mut j = i; while j < v.len() && v[j] == v[i] { j += 1 } let (m, a) = ((j - i) as f64, bits(v[i], per)); t += (m * a).min(a + m * (n / m).log2()); i = j } t }
fn percent(x: i64, f: i64) -> i64 { let y = x * f; (y.abs() + 50) / 100 * y.signum() }
fn plus(left: &[i64], d: &[i64]) -> Vec<i64> { left.iter().zip(d).map(|(a, b)| a + b).collect() }
fn minus(left: &[i64], d: &[i64]) -> Vec<i64> { left.iter().zip(d).map(|(a, b)| a - b).collect() }
/// What a line costs by itself, so that one that does nothing stays out.
const LINE: f64 = 3.0;
/// The set of lines with the shortest leftovers, and those leftovers.
fn shortest(off: &[i64], does: &[Vec<i64>]) -> (Vec<bool>, Vec<i64>) {
    let p = does.len(); let mut best: (f64, Vec<bool>, Vec<i64>) = (f64::MAX, vec![], vec![]); let mut seed = 99; let turn = |left: &[i64], j: usize, on: bool| if on { plus(left, &does[j]) } else { minus(left, &does[j]) };
    for s in 0..4 {
        let mut on: Vec<bool> = (0..p).map(|_| match s { 0 => false, 1 => true, _ => next(&mut seed) % 2 == 0 }).collect(); let mut left = off.to_vec(); for j in (0..p).filter(|j| on[*j]) { left = minus(&left, &does[j]) } let mut now = length(&left, 1.0) + LINE * on.iter().filter(|x| **x).count() as f64;
        // One line or two at a time are put in or taken out, as long as that makes it shorter. With very many lines, one at a time.
        loop {
            let n = LINE * on.iter().filter(|x| **x).count() as f64; let price = |j: usize| if on[j] { -LINE } else { LINE }; let mut top: (f64, Vec<usize>) = (now - 1e-6, vec![]);
            for j in 0..p { let a = turn(&left, j, on[j]); let x = length(&a, 1.0) + n + price(j); if x < top.0 { top = (x, vec![j]) } if p <= 80 { for k in j + 1..p { let y = length(&turn(&a, k, on[k]), 1.0) + n + price(j) + price(k); if y < top.0 { top = (y, vec![j, k]) } } } }
            if top.1.is_empty() { break } for j in top.1 { left = turn(&left, j, on[j]); on[j] = !on[j] } now = top.0
        }
        if now < best.0 { best = (now, on, left) }
    }
    (best.1, best.2)
}
/// Goes through many good sets of lines instead of only the best. Each line is out, in as written, or in at another size, more often the shorter that makes the leftovers. How often is it in as written?
fn often(off: &[i64], does: &[Vec<i64>], first: &[bool]) -> Vec<f64> {
    const BY: [i64; 12] = [0, 100, 25, 50, 75, 90, 95, 105, 110, 125, 150, 200]; const ROUNDS: usize = 60; const CHAINS: usize = 4; const HEAT: f64 = 2.0; const PER: f64 = 1.3; let p = does.len(); let price = |s: usize| match s { 0 => 0.0, 1 => LINE, _ => LINE + 4.0 };
    let d: Vec<Vec<Vec<i64>>> = does.iter().map(|d| BY.iter().map(|f| d.iter().map(|x| percent(*x, *f)).collect()).collect()).collect(); let (mut sum, mut seed) = (vec![0.0; p], 4242);
    for chain in 0..CHAINS {
        let mut at: Vec<usize> = (0..p).map(|j| if chain % 2 == 0 { first[j] as usize } else { (next(&mut seed) % 2) as usize }).collect(); let mut left = off.to_vec(); for j in 0..p { left = minus(&left, &d[j][at[j]]) }
        for t in 0..ROUNDS { let heat = if t < ROUNDS / 4 { HEAT * 3.0 } else { HEAT }; for j in 0..p {
            let bare = plus(&left, &d[j][at[j]]); let y: Vec<f64> = (0..BY.len()).map(|s| length(&minus(&bare, &d[j][s]), PER) + price(s)).collect(); let low = y.iter().cloned().fold(f64::MAX, f64::min); let w: Vec<f64> = y.iter().map(|x| ((low - x) / heat).exp2()).collect(); let all: f64 = w.iter().sum(); if t >= ROUNDS / 3 { sum[j] += w[1] / all }
            let mut x = (next(&mut seed) >> 11) as f64 / (1u64 << 53) as f64 * all; let mut s = 0; while s + 1 < w.len() && x > w[s] { x -= w[s]; s += 1 } at[j] = s; left = minus(&bare, &d[j][s])
        } }
    }
    sum.iter().map(|x| x / (CHAINS * (ROUNDS - ROUNDS / 3)) as f64).collect()
}
/// How likely an amount is to be left over, going by all the others: the same amount again, or one of about that size.
struct Likely { same: HashMap<i64, f64>, size: HashMap<i64, f64>, n: f64 }
impl Likely {
    fn bin(e: i64) -> i64 { if e == 0 { 0 } else { e.signum() * (1 + (2.0 * (e.abs() as f64).log2()).floor() as i64) } }
    fn wide(b: i64) -> f64 { if b == 0 { 1.0 } else { let k = (b.abs() - 1) as f64; (((k + 1.0) / 2.0).exp2().ceil() - (k / 2.0).exp2().ceil()).max(1.0) } }
    fn new(left: &[i64]) -> Likely { let (mut same, mut size) = (HashMap::new(), HashMap::new()); for e in left { *same.entry(*e).or_insert(0.0) += 1.0; for (d, w) in [(-1, 0.25), (0, 0.5), (1, 0.25)] { *size.entry(Self::bin(*e) + d).or_insert(0.0) += w } } Likely { same, size, n: left.len() as f64 } }
    /// `own` is what is left over of the balance that is asked about. It does not speak for itself.
    fn of(&self, e: i64, own: i64) -> f64 { let b = Self::bin(e); let s = self.same.get(&e).unwrap_or(&0.0) - (e == own) as u8 as f64; let z = self.size.get(&b).unwrap_or(&0.0) - match (b - Self::bin(own)).abs() { 0 => 0.5, 1 => 0.25, _ => 0.0 }; 0.4 * s / self.n + 0.6 * (z + 0.3) / (self.n + 12.0) / Self::wide(b) }
}
/// `left` is what is left over with the line in. How much likelier is that if the line is right on all the balances it touches, than if it is right on only a part of them?
fn whole(left: &[i64], does: &[i64]) -> f64 {
    let l = Likely::new(left); let v: Vec<(f64, f64)> = left.iter().zip(does).filter(|x| *x.1 != 0).map(|(e, d)| (l.of(*e, *e), l.of(e + d, *e))).collect();
    -(0..=17).map(|k| k as f64 * 0.05).map(|q| v.iter().map(|(w, o)| ((q * w + (1.0 - q) * o) / w).log2()).sum::<f64>()).fold(f64::MIN, f64::max)
}
/// `off` is what each balance is off by, and `does` what each line changes, all in pennies.
pub fn helps(off: &[i64], does: &[Vec<i64>]) -> Vec<Help> {
    if does.is_empty() || off.iter().all(|x| *x == 0) { return vec![Help::default(); does.len()] }
    let (on, left) = shortest(off, does); let now = length(&left, 1.0); let many = often(off, does, &on); let each = |v: &[i64]| -> Vec<f64> { let mut t: HashMap<i64, f64> = HashMap::new(); for e in v { *t.entry(*e).or_default() += 1.0 } v.iter().map(|e| { let (a, m) = (bits(*e, 1.0), t[e]); a.min(a / m + (v.len() as f64 / m).log2()) }).collect() }; let with = each(&left);
    (0..does.len()).map(|j| {
        if !on[j] { return Help { often: many[j], ..Help::default() } } let without = plus(&left, &does[j]); let near = [93, 97, 103, 107].iter().map(|f| length(&without.iter().zip(&does[j]).map(|(a, b)| a - percent(*b, *f)).collect::<Vec<_>>(), 1.0)).sum::<f64>() / 4.0;
        let mut h = Help { on: true, saves: length(&without, 1.0) - now, exact: near - now, whole: whole(&left, &does[j]), often: many[j], helps: 0, hurts: 0 }; for (k, (a, b)) in with.iter().zip(each(&without)).enumerate() { if does[j][k] != 0 { h.helps += (b > a + 0.5) as usize; h.hurts += (*a > b + 0.5) as usize } } h
    }).collect()
}
/// From a group of lines to the best one nearby: it spoils nothing that was right at the start, and puts the most right, with the fewest lines. One line goes in or out, or one takes the place of another, or two go in, as long as that makes it better.
fn climb(off: &[i64], does: &[Vec<i64>], from: &[usize]) -> (Vec<usize>, usize) {
    let p = does.len(); let mut on = vec![false; p]; let mut left = off.to_vec(); for j in from { on[*j] = true; left = minus(&left, &does[*j]) }
    // First nothing may be spoiled, then as much as possible has to be right, then the fewer lines the better.
    let score = |left: &[i64], n: usize| { let (mut fixed, mut spoiled) = (0i64, 0i64); for (a, b) in left.iter().zip(off) { if *b == 0 { spoiled += (*a != 0) as i64 } else { fixed += (*a == 0) as i64 } } (-spoiled, fixed, -(n as i64)) }; let turn = |left: &[i64], j: usize, on: bool| if on { plus(left, &does[j]) } else { minus(left, &does[j]) };
    let mut now = score(&left, from.len()); loop {
        let n = on.iter().filter(|x| **x).count(); let size = |v: &[usize]| v.iter().fold(n, |n, j| if on[*j] { n - 1 } else { n + 1 }); let mut top = (now, vec![]);
        for j in 0..p { let a = turn(&left, j, on[j]); let s = score(&a, size(&[j])); if s > top.0 { top = (s, vec![j]) } for k in j + 1..p { let s = score(&turn(&a, k, on[k]), size(&[j, k])); if s > top.0 { top = (s, vec![j, k]) } } }
        if top.1.is_empty() { break } for j in top.1 { left = turn(&left, j, on[j]); on[j] = !on[j] } now = top.0
    }
    if now.0 < 0 { (vec![], 0) } else { ((0..p).filter(|j| on[*j]).collect(), now.1 as usize) }
}
/// Where the `}}` is that belongs to a `{{` just before this. There can be others in between.
/// Facts from an answer, where they stand in a code block, or from a text or a list of both.
fn facts_in(v: &V) -> Vec<String> { let mut o: Vec<String> = vec![]; let all: Vec<String> = match v { V::List(l) => l.iter().flat_map(facts_in).collect(), V::Nothing => vec![], x => { let t = x.show(); block(&t).unwrap_or_else(|| t.lines().map(|l| l.trim().to_string()).filter(|l| !l.is_empty()).collect()) } }; for f in all { if !o.contains(&f) { o.push(f) } } o }
/// The roundest number above `a` and up to `b`, or from `a` and below `b`.
fn round(a: i128, b: i128, up: bool) -> i128 { let mid = (a + b) / 2; let ok = |x: i128| if up { x > a && x <= b } else { x >= a && x < b }; for zeros in (0..17).rev() { for k in [5, 1] { let s = k * 10i128.pow(zeros); let d = mid.div_euclid(s) * s; let mut v: Vec<i128> = [d - s, d, d + s, d + 2 * s].into_iter().filter(|x| ok(*x)).collect(); v.sort_by_key(|x| (x - mid).abs()); if let Some(x) = v.first() { return *x } } } if up { b } else { a } }
/// Every simple condition on one fact that could tell the marked places from the others, among the rows that are still in.
/// `counted`: some rows are places of which only the number is known (which group each row is in, and how many of each group took the amount). Then every kind is tried both ways, and a number is also cut where the counts fit best.
fn limits(fact: &str, v: &[&V], yes: &[bool], on: &[bool], counted: Option<(&[Option<usize>], &[usize])>) -> Vec<(String, Vec<bool>)> {
    let f = if [" and ", " or ", "==", "!=", "<", ">", "not "].iter().any(|x| fact.contains(x)) && !fact.ends_with(')') || fact.starts_with("not ") { format!("({fact})") } else { fact.to_string() }; let mut out = vec![]; let rows: Vec<usize> = (0..v.len()).filter(|i| on[*i] && !matches!(v[*i], V::Nothing)).collect(); if !rows.iter().any(|i| yes[*i]) { return out }
    if rows.iter().all(|i| matches!(v[*i], V::Bool(_))) { for b in [true, false] { out.push((if b { f.clone() } else { format!("not ({fact})") }, v.iter().map(|x| matches!(x, V::Bool(y) if *y == b)).collect())) } return out }
    if rows.iter().any(|i| !matches!(v[*i], V::Num(_) | V::Text(_))) { return out }
    let mut kinds: Vec<(String, usize, usize)> = vec![]; for i in &rows { let x = match v[*i] { V::Text(t) => format!("\"{t}\""), x => x.show() }; match kinds.iter_mut().find(|k| k.0 == x) { Some(k) => { if yes[*i] { k.1 += 1 } else { k.2 += 1 } } None => kinds.push((x, yes[*i] as usize, !yes[*i] as usize)) } if kinds.len() > 12 { break } }
    if kinds.len() > 1 && kinds.len() <= 12 {
        kinds.sort(); let is = |s: &[String]| -> Vec<bool> { v.iter().map(|x| s.contains(&match x { V::Text(t) => format!("\"{t}\""), x => x.show() })).collect() }; for (x, y, _) in &kinds { if *y > 0 || counted.is_some() { out.push((format!("{f} == {x}"), is(&[x.clone()]))) } if *y == 0 || counted.is_some() { let rest: Vec<String> = kinds.iter().filter(|k| k.0 != *x).map(|k| k.0.clone()).collect(); out.push((format!("{f} != {x}"), is(&rest))) } }
        for s in [kinds.iter().filter(|k| k.1 > 0).map(|k| k.0.clone()).collect::<Vec<_>>(), kinds.iter().filter(|k| k.1 > k.2).map(|k| k.0.clone()).collect()] { if s.len() > 1 && s.len() < kinds.len() && s.len() * 2 <= kinds.iter().map(|k| k.1).sum::<usize>() { out.push((format!("{f} in [{}]", s.join(", ")), is(&s))) } }
    }
    if rows.iter().all(|i| matches!(v[*i], V::Num(_))) {
        let num = |i: usize| if let V::Num(n) = v[i] { *n } else { 0 }; let mut s: Vec<(i128, usize, usize)> = vec![]; let mut r = rows.clone(); r.sort_by_key(|i| num(*i)); for i in r { let n = num(i); match s.last_mut() { Some(x) if x.0 == n => { if yes[i] { x.1 += 1 } else { x.2 += 1 } } _ => s.push((n, yes[i] as usize, !yes[i] as usize)) } } if s.len() < 2 { return out }
        let show = |n: i128| V::Num(n).show(); let from = |k: usize| round(s[k - 1].0, s[k].0, true); let to = |k: usize| round(s[k].0, s[k + 1].0, false); let pick = |a: Option<i128>, b: Option<i128>| -> Vec<bool> { v.iter().map(|x| matches!(x, V::Num(n) if a.is_none_or(|a| *n >= a) && b.is_none_or(|b| *n <= b))).collect() };
        // Where to cut: at the first and last places where it happened, also without the outermost one, and wherever the fewest are wrong.
        let ys: Vec<usize> = (0..s.len()).filter(|k| s[*k].1 > 0).collect(); let wrong = |a: usize, b: usize| -> usize { s.iter().enumerate().map(|(k, x)| if k >= a && k <= b { x.2 } else { x.1 }).sum() }; let last = s.len() - 1; let low = (0..=last).min_by_key(|k| wrong(*k, last)).unwrap(); let high = (0..=last).min_by_key(|k| wrong(0, *k)).unwrap(); let (mut lows, mut highs) = (vec![ys[0], low], vec![*ys.last().unwrap(), high]); if ys.len() > 5 { lows.push(ys[1]); highs.push(ys[ys.len() - 2]) } lows.sort(); lows.dedup(); highs.sort(); highs.dedup();
        for a in &lows { if *a > 0 { out.push((format!("{f} >= {}", show(from(*a))), pick(Some(from(*a)), None))) } } for b in &highs { if *b < last { out.push((format!("{f} <= {}", show(to(*b))), pick(None, Some(to(*b))))) } }
        for a in &lows { for b in &highs { if *a > 0 && *b < last && a <= b { out.push((format!("{f} >= {} and {f} <= {}", show(from(*a)), show(to(*b))), pick(Some(from(*a)), Some(to(*b))))) } } }
        // Where only the number of places is known, nobody can say where it happened first and last. So go through the values from one end, take the places out one by one, and cut where the counts fit best.
        if let Some((of, need)) = counted {
            let sweep = |order: &[usize]| -> Vec<i64> { let mut c = vec![0i64; need.len()]; let mut cost = 0i64; for i in order { match of[*i] { Some(g) => c[g] += 1, None => cost += !yes[*i] as i64 } } for (c, n) in c.iter().zip(need) { cost += (c - *n as i64).abs() } let (mut out, mut j) = (vec![], 0); while j < order.len() { let x = num(order[j]); while j < order.len() && num(order[j]) == x { let i = order[j]; match of[i] { Some(g) => { let n = need[g] as i64; cost += (c[g] - 1 - n).abs() - (c[g] - n).abs(); c[g] -= 1 } None => cost += if yes[i] { 1 } else { -1 } } j += 1 } out.push(cost) } out };
            let mut order = rows.clone(); order.sort_by_key(|i| num(*i)); let up = sweep(&order); order.reverse(); let down = sweep(&order);
            let mut ks: Vec<usize> = (0..last).collect(); ks.sort_by_key(|k| up[*k]); for k in ks.iter().take(2) { out.push((format!("{f} >= {}", show(from(k + 1))), pick(Some(from(k + 1)), None))) }
            let mut ks: Vec<usize> = (0..last).collect(); ks.sort_by_key(|k| down[*k]); for k in ks.iter().take(2) { let b = last - k - 1; out.push((format!("{f} <= {}", show(to(b))), pick(None, Some(to(b))))) }
        }
    } out
}
fn close(s: &str) -> Option<usize> { let (mut i, mut deep) = (0, 0); while i < s.len() { let x = s.get(i..).unwrap_or(""); if x.starts_with("{{") { deep += 1; i += 2 } else if x.starts_with("}}") { if deep == 0 { return Some(i) } deep -= 1; i += 2 } else { i += 1 } } None }
/// Puts values into a text, wherever it says {{...}}.
fn fill(r: &mut Run, s: &str) -> Res<String> {
    let mut out = String::new(); let mut s = s; while let Some((a, b)) = s.split_once("{{") { let k = close(b).ok_or("a `}}` is missing in this text")?; let (e, c) = (&b[..k], &b[k + 2..]); let mut p = P { t: lex(e)?, i: 0, n: 0, words: r.me.as_ref().and_then(|m| m.world.words.get()).map(|w| w.keys().cloned().collect()).unwrap_or_default() }; let x = p.expr()?; if *p.peek() != T::End { return Err(format!("`{e}` is not one value")) } out += a; out += &r.eval(&x)?.show(); s = c } Ok(out + s)
}
pub fn call(r: &mut Run, f: &str, v: Vec<V>) -> Res<V> {
    let at = |i: usize| v.get(i).ok_or(format!("`{f}` needs {} value(s)", i + 1)); let num = |i: usize| match at(i)? { V::Num(n) => Ok((n / ONE) as usize), x => Err(format!("`{f}` needs a number, and {} is {}", x.show(), x.kind())) };
    match f { "cash" => return Ok(match at(0)? { V::Num(n) => V::Text(money(*n)), V::List(l) => V::List(l.iter().map(|x| if let V::Num(n) = x { V::Text(money(*n)) } else { x.clone() }).collect()), x => x.clone() }), "fill" => return Ok(V::Text(fill(r, &at(0)?.show())?)), "each_line" => return Ok(V::Text(texts(at(0)?).iter().map(|x| format!("- {}\n", x.trim())).collect())), _ => {} }
    let w = r.me.as_ref().ok_or(format!("there is no `{f}` here"))?.world.clone();
    Ok(match f {
        "text" | "plain" => { let n = at(0)?.show(); if n.contains('/') || n.starts_with('.') { return Err("a text stands beside the program".into()) } let s = fs::read_to_string(w.dir.join(&n)).map_err(|e| format!("{n}: {e}"))?; V::Text(if f == "plain" { s } else { fill(r, &s)? }) }
        "ask" => {
            let q = at(0)?.show(); let me = r.me.as_mut().unwrap(); if w.began.elapsed().as_secs_f64() > w.limit { return Err("out of time".into()) } me.talk.push(json!({"role": "user", "content": q}));
            let a = (w.ask)(&me.who, &json!(me.talk)); let n = me.talk.len(); match a { Ok(a) => { w.asked.fetch_add(1, SeqCst); w.note(json!({"event": "ask", "who": me.who, "n": n, "asked": q, "said": a.text, "tokens": a.tokens, "seconds": a.seconds})); me.talk.push(json!({"role": "assistant", "content": if a.text.trim().is_empty() { "(nothing)" } else { &a.text }})); V::Text(a.text) } Err(e) => { w.note(json!({"event": "ask", "who": me.who, "n": n, "error": e})); if w.strict && e != NO_RUNS { *w.broken.lock().unwrap() = Some(e.clone()) } return Err(e) } }
        }
        "runs_left" => V::Num(w.most.saturating_sub(w.asked.load(SeqCst)).min(1_000_000) as i128 * ONE),
        "measure" => { let (h, l, s) = (lines_of(at(0)?), lines_of(at(1)?), at(2)?.show()); w.measure(r.me.as_mut().unwrap(), &h, &l, &s)? }
        "where_it_happened" => { let (h, l) = (lines_of(at(0)?), at(1)?); let l = match lines_of(l).first() { Some(l) => l.clone(), None => return Ok(V::Text("There is no line yet.\n".into())) }; let among = v.get(3).map(lines_of).unwrap_or_default(); V::Text(w.where_it_happened(&h, &l, &among, num(2)?, hash(&r.me.as_ref().unwrap().who))?) }
        // One line, or a list of them: then all the amounts are read together, and it gives up to N for each.
        "conditions" => { let h = lines_of(at(0)?); let l = w.amounts(&lines_of(at(1)?)); let f = facts_in(at(2)?); w.note(json!({"event": "facts", "n": f.len()})); let n = num(3)?; let got = if l.len() == 1 { w.conditions(&h, &l[0], &f, n).unwrap_or_default() } else { w.conditions_together(&h, &l, &f, n)? }; w.note(json!({"event": "conditions", "lines": l, "got": got})); list(got) }
        "still_missing" => { let (h, l) = (lines_of(at(0)?), lines_of(at(1)?)); list(w.still_missing(&h, &l)) }
        // amounts_seen(HELD, PLACES, BASES, N) or amounts_seen(HELD, PLACES, BASES, N, ALSO): the amounts that single balances show, as lines with no condition. A place is where an amount can go, such as `at invoice: left`. A base is what it can be a share of, such as `full`. ALSO are candidate amounts that someone named: those of them that show in the pennies are given too.
        "amounts_seen" => { let (h, p, b) = (lines_of(at(0)?), facts_in(at(1)?), facts_in(at(2)?)); let also = v.get(4).map(lines_of).unwrap_or_default(); let got = w.amounts_seen_also(&h, &p, &b, num(3)?, &also)?; w.note(json!({"event": "amounts seen", "held": h.len(), "places": p, "bases": b, "lines": got.iter().map(|x| json!([x.0, x.1])).collect::<Vec<_>>()})); list(got.into_iter().map(|x| x.0).collect()) }
        "measure_each" => { let (h, l, s) = (lines_of(at(0)?), lines_of(at(1)?), at(2)?.show()); w.measure_each(r.me.as_mut().unwrap(), &h, &l, &s)? }
        "runs" => { let l = block(&at(0)?.show()).unwrap_or_default(); let h: Vec<&str> = l.iter().map(|s| s.as_str()).collect(); let e = if l.is_empty() { Some("There is no code block with rules in your answer.".to_string()) } else { w.balances(&h).err() }; record(vec![("lines", list(l)), ("done", V::Bool(e.is_none())), ("says", V::Text(e.unwrap_or_default()))]) }
        "prove" => { let p = w.prove(&lines_of(at(0)?))?; w.proven.lock().unwrap().extend(p.iter().cloned()); *w.last.lock().unwrap() = p.clone(); list(p) } "helping" => { let h = match v.get(1) { Some(h) => lines_of(h), None => vec![] }; list(w.helping(&lines_of(at(0)?), &h)) } "program" => { let h = texts(at(0)?); V::Text(join(&w.goal, &h.iter().map(|s| s.as_str()).collect::<Vec<_>>())?) }
        // Are all past balances right with these lines?
        "solved" => { let h = lines_of(at(0)?); V::Bool(w.balances(&h.iter().map(|s| s.as_str()).collect::<Vec<_>>())? == w.right) }
        "clues" => { let mut c = w.clues(&lines_of(at(0)?)); c.truncate(num(1)?); list(c.into_iter().map(|x| format!("{}, in {} balances", x.0, x.1.len())).collect()) }
        // The balances behind a clue, or the wrong ones with the fewest rows.
        "behind" | "simplest" => { let h = lines_of(at(0)?); let (n, on) = if f == "behind" { let c = at(1)?.show(); let c = c.split(", in ").next().unwrap_or("").to_string(); (num(2)?, w.clues(&h).into_iter().find(|x| x.0 == c).map(|x| x.1)) } else { (num(1)?, None) }; let h: Vec<&str> = h.iter().map(|s| s.as_str()).collect(); let now = w.balances(&h)?; let seed = hash(&format!("{}{f}", r.me.as_ref().unwrap().who));
            if f == "behind" { let on = on.unwrap_or_default(); V::Text(w.cases(&h, &now, "the program", n, seed, |i| on.contains(&i))?) } else { let s = w.shown(&h)?; let mut v: Vec<usize> = (0..now.len()).filter(|i| now[*i] != w.right[*i] && !s[*i].1.is_empty()).collect(); v.sort_by_key(|i| s[*i].1.len()); v.truncate((v.len() / 4).max(n)); V::Text(w.cases(&h, &now, "the program", n, seed, |i| v.contains(&i))?) } }
        "wrong" | "fine" => { let h = lines_of(at(0)?); let h: Vec<&str> = h.iter().map(|s| s.as_str()).collect(); let now = w.balances(&h)?; V::Text(w.cases(&h, &now, "the program", num(1)?, hash(&format!("{}{f}", r.me.as_ref().unwrap().who)), |i| (now[i] == w.right[i]) == (f == "fine"))?) }
        // What others left behind that is not held: the ones that put the most right, with what they do on their own.
        "aside" => { let (h, l) = (lines_of(at(0)?), lines_of(at(1)?)); let mut v: Vec<(Score, String)> = vec![]; for x in l.iter().filter(|x| !h.contains(x)) { if let Ok(d) = &*w.does(x) { let s = w.score(&w.start, &w.start.iter().zip(d).map(|(a, b)| a + b).collect::<Vec<_>>()); if s.fixed > s.spoiled { v.push((s, x.clone())) } } } v.sort_by_key(|x| x.0.spoiled as i64 - x.0.fixed as i64); V::Text(v.iter().take(num(2)?).map(|(s, x)| format!("- `{}` puts right {}, spoils {}\n", as_try(x), s.fixed, s.spoiled)).collect()) }
        "after" => { let (s, m) = (at(0)?.show(), at(1)?.show()); s.rsplit_once(&m).map_or(V::Nothing, |x| V::Text(x.1.trim().into())) }
        _ => return Err(format!("there is no `{f}`")),
    })
}
enum W { Let(String, E), Act(A), Repeat(E, Vec<(W, usize)>), Fork(E, String, Vec<(W, usize)>), Leave(E, bool), Stop(E), Give(E), /** a word that the program defines: its name, what it takes, and what it does */ Word(String, Vec<String>, Vec<(W, usize)>) }
/// Does this send out workers, or leave something for a list? A word of the program cannot: it only works something out and gives it back.
fn forks(b: &[(W, usize)]) -> bool { b.iter().any(|(w, _)| match w { W::Fork(..) | W::Leave(..) => true, W::Repeat(_, b) | W::Word(_, _, b) => forks(b), _ => false }) }
fn read(p: &mut P, top: bool) -> Res<Vec<(W, usize)>> {
    let mut out = vec![];
    loop {
        while p.eat(";") {} if *p.peek() == T::End { return if top { Ok(out) } else { p.err("a `}` is missing".into()) } } if !top && p.eat("}") { return Ok(out) } let l = p.line();
        // `word NAME(A, B) { ... }`: the program makes a word of its own. Only at the top, and never with the name of a word that the language has.
        let word = top && p.is("word") && matches!(p.t.get(p.i + 1), Some((T::Name(_), _)));
        out.push((if word { p.i += 1; let n = p.name("the name of the word")?; if CALLS.contains(&n.as_str()) || super::CALLS.contains(&n.as_str()) { return p.err(format!("`{n}` is a word of the language, and nobody can change it. Give yours another name.")) } p.want("(")?; let mut takes = vec![]; while !p.eat(")") { if !takes.is_empty() { p.want(",")? } takes.push(p.name("the name of a value that the word takes")?) } p.want("{")?; let b = read(p, false)?; if forks(&b) { return p.err(format!("the word `{n}` cannot `fork` or `leave`. A word works something out and gives it back.")) } W::Word(n, takes, b) }
            else if p.eat("let") { let n = p.name("a name")?; p.want("=")?; W::Let(n, p.expr()?) } else if p.eat("repeat") { let n = p.or()?; p.want("{")?; W::Repeat(n, read(p, false)?) }
            else if p.eat("fork") { let n = p.or()?; p.want("into")?; let to = p.name("the name of a list")?; p.want("{")?; W::Fork(n, to, read(p, false)?) }
            else if p.eat("leave") { let each = p.eat("each"); W::Leave(p.expr()?, each) } else if p.eat("stop") { p.want("when")?; W::Stop(p.or()?) } else if p.eat("give") { W::Give(p.expr()?) } else { W::Act(p.act()?) }, l))
    }
}
fn blank(vars: HashMap<String, V>, me: Me) -> Run { Run { tables: HashMap::new(), files: HashMap::new(), scopes: vec![Scope { vars, row: None, noun: String::new(), filter: false }], totals: vec![], fired: vec![], money: vec![], steps: 0, me: Some(me), trail: None, facts: None } }
thread_local! { /** how deep one word is inside another, for each worker */ static DEEP: std::cell::Cell<usize> = const { std::cell::Cell::new(0) }; }
/// A word that the program defines itself. It sees the values it takes and nothing else of the program, so it gives the same for the same values wherever it is used. It can use every word of the language, and the other words of the program.
pub fn word(r: &mut Run, f: &str, v: Vec<V>) -> Res<V> {
    let w = r.me.as_ref().ok_or(format!("there is no `{f}` here"))?.world.clone(); let (takes, body) = w.words.get().and_then(|w| w.get(f)).ok_or(format!("there is no `{f}`"))?;
    if takes.len() != v.len() { return Err(format!("the word `{f}` takes {} value(s), and got {}", takes.len(), v.len())) } if DEEP.get() >= 20 { return Err(format!("the word `{f}` uses itself without end")) }
    let mine = vec![Scope { vars: takes.iter().cloned().zip(v).collect(), row: None, noun: String::new(), filter: false }]; let scopes = std::mem::replace(&mut r.scopes, mine);
    DEEP.set(DEEP.get() + 1); let mut out = None; let z = go(r, body, &mut vec![], &mut out); DEEP.set(DEEP.get() - 1); r.scopes = scopes;
    z.map_err(|e| format!("in the word `{f}`: {e}"))?; out.ok_or(format!("the word `{f}` gives nothing back. End it with `give`"))
}
/// Says whether the nearest `repeat` is to stop.
fn go(r: &mut Run, b: &[(W, usize)], left: &mut Vec<V>, out: &mut Option<V>) -> Res<bool> {
    for (w, line) in b {
        let z = (|| -> Res<bool> { match w {
            W::Let(n, e) => { let v = r.eval(e)?; r.scopes.last_mut().unwrap().vars.insert(n.clone(), v); } W::Act(a) => { r.act(a)?; } W::Leave(e, each) => match r.eval(e)? { V::List(l) if *each => left.extend(l), v => left.push(v) }, W::Stop(e) => return r.truth(e), W::Give(e) => *out = Some(r.eval(e)?), W::Word(..) => {}
            W::Repeat(n, b) => for _ in 0..r.num(n)? / ONE { r.scopes.push(Scope { vars: HashMap::new(), row: None, noun: String::new(), filter: false }); let z = go(r, b, left, out); r.scopes.pop(); if z? { break } },
            W::Fork(n, to, b) => {
                let n = (r.num(n)? / ONE) as usize; let V::List(mut had) = r.find(to)? else { return Err(format!("`{to}` is not a list. Make it first with: let {to} = []")) }; let mut vars = HashMap::new(); for s in &r.scopes { vars.extend(s.vars.clone()) } let me = r.me.as_mut().unwrap(); me.forks += 1; let (world, who) = (me.world.clone(), format!("{}g{}", me.who, me.forks));
                let all: Vec<(Vec<V>, Res<bool>)> = std::thread::scope(|s| { let h: Vec<_> = (1..=n).map(|k| { let (mut vars, world, who) = (vars.clone(), world.clone(), format!("{who}w{k}")); vars.insert("worker".into(), V::Num(k as i128 * ONE)); s.spawn(move || { let mut r = blank(vars, Me { world, who, forks: 0, talk: vec![], tried: vec![] }); let mut left = vec![]; let z = go(&mut r, b, &mut left, &mut None); (left, z) }) }).collect(); h.into_iter().map(|h| h.join().unwrap_or((vec![], Err("a worker broke down".into())))).collect() });
                if let Some(e) = world.broken.lock().unwrap().clone() { return Err(format!("nobody answers: {e}")) }
                // A worker that fails loses nothing it left before, and stops nobody else.
                for (k, (l, z)) in all.into_iter().enumerate() { if let Err(e) = z { world.failed.lock().unwrap().push(e.clone()); world.note(json!({"event": "failed", "who": format!("{who}w{}", k + 1), "error": e})) } for v in l { if !matches!(v, V::Nothing) && !had.iter().any(|x| x.show() == v.show()) { had.push(v) } } }
                let s = r.scopes.iter_mut().rev().find(|s| s.vars.contains_key(to)).unwrap(); s.vars.insert(to.clone(), V::List(had));
            }
        } Ok(false) })().map_err(|e| if e.starts_with("line ") { e } else { format!("line {line}: {e}") })?; if z { return Ok(true) }
    } Ok(false)
}
/// Runs a program, and says what it gives.
pub fn run(world: Arc<World>, program: &str) -> Res<Vec<String>> {
    // The words that the program defines are known before any of it is read, so one can use another, wherever they stand.
    let t = lex(program)?; let names: Vec<String> = t.windows(2).filter_map(|x| match (&x[0].0, &x[1].0) { (T::Name(a), T::Name(b)) if a == "word" => Some(b.clone()), _ => None }).collect();
    let mut b = read(&mut P { t, i: 0, n: 0, words: names }, true)?; let mut words = HashMap::new(); for (w, line) in std::mem::take(&mut b) { match w { W::Word(n, takes, body) => { world.note(json!({"event": "word", "name": n, "takes": takes, "line": line})); if words.insert(n.clone(), (takes, body)).is_some() { return Err(format!("line {line}: the word `{n}` is there twice")) } } w => b.push((w, line)) } } if !words.is_empty() { world.words.set(words).map_err(|_| "this world has run a program with words of its own already".to_string())?; }
    let mut r = blank(HashMap::new(), Me { world: world.clone(), who: String::new(), forks: 0, talk: vec![], tried: vec![] }); let mut out = None; go(&mut r, &b, &mut vec![], &mut out)?;
    let v = texts(&out.ok_or("nothing was given back. End with `give` and a name")?); if !world.unproven { if let Some(l) = v.iter().find(|l| !world.proven.lock().unwrap().contains(l)) { return Err(format!("only lines that `prove` let through can be given, and this one is not proven: {l}")) } } world.note(json!({"event": "give", "lines": v, "seconds": world.began.elapsed().as_secs_f64()})); Ok(v)
}
/// What a recording says was answered, to run the same thing again without asking anyone.
pub fn recorded(log: &str) -> Asker {
    let m: BTreeMap<(String, u64), Said> = log.lines().filter_map(|l| serde_json::from_str::<Value>(l).ok()).filter(|e| e["event"] == "ask" && e["said"].is_string()).map(|e| ((e["who"].as_str().unwrap_or("").into(), e["n"].as_u64().unwrap_or(0)), Said { text: e["said"].as_str().unwrap().into(), tokens: e["tokens"].as_u64().unwrap_or(0), seconds: e["seconds"].as_f64().unwrap_or(0.0) })).collect();
    Box::new(move |who, talk| m.get(&(who.to_string(), talk.as_array().map_or(0, |t| t.len() as u64))).map(|s| Said { text: s.text.clone(), tokens: s.tokens, seconds: s.seconds }).ok_or("the recording has no answer here".into()))
}
/// The limit that a person sets on questions. No program can change it. `had` were asked before, in the same run.
pub fn limited(ask: Asker, most: usize, had: usize) -> Asker { let n = AtomicUsize::new(had); Box::new(move |who, talk| { if n.fetch_add(1, SeqCst) >= most { n.fetch_sub(1, SeqCst); return Err(NO_RUNS.into()) } ask(who, talk).inspect_err(|_| { n.fetch_sub(1, SeqCst); }) }) }
pub const NO_RUNS: &str = "there are no runs left";
pub fn answers(file: &Path) -> usize { fs::read_to_string(file).map_or(0, |s| s.lines().count()) }
/// Keeps every answer in a file, and asks nobody twice. The same command run again carries on where it was.
pub fn kept(file: &Path, ask: Asker) -> Res<Asker> {
    let old = recorded(&fs::read_to_string(file).unwrap_or_default()); let f = Mutex::new(fs::OpenOptions::new().create(true).append(true).open(file).map_err(|e| format!("{}: {e}", file.display()))?);
    Ok(Box::new(move |who, talk| { if let Ok(s) = old(who, talk) { return Ok(s) } let s = ask(who, talk)?; let l = json!({"event": "ask", "who": who, "n": talk.as_array().map_or(0, |t| t.len()), "said": s.text, "tokens": s.tokens, "seconds": s.seconds}).to_string() + "\n"; f.lock().unwrap().write_all(l.as_bytes()).map_err(|e| e.to_string())?; Ok(s) }))
}
/// What people give: the goal, what a worker gets to see, the past months, their texts, and the limits.
pub struct Job { pub goal: String, pub show: String, pub past: Vec<Month>, /** texts that any program may use and none can change */ pub texts: PathBuf, pub out: PathBuf, pub runs: usize, pub seconds: f64 }
/// The files in an answer: each begins with a line `=== NAME`, and a line `===` ends the last one.
fn files(s: &str) -> Vec<(String, String)> {
    let mut v: Vec<(String, String)> = vec![]; let mut open = false; for l in s.lines() { if let Some(n) = l.strip_prefix("===") { let n = n.trim().trim_matches(|c| c == '=' || c == '`' || c == ' ').to_string(); open = !n.is_empty() && n != "end"; if open { v.push((n, String::new())) } } else if open { let t = &mut v.last_mut().unwrap().1; *t += l; t.push('\n') } }
    for (n, t) in &mut v { if n.ends_with(".tacit") && t.trim_start().starts_with("```") { *t = t.lines().filter(|l| !l.trim_start().starts_with("```")).map(|l| format!("{l}\n")).collect() } } v
}
impl Job {
    /// A worker that only pretends, to see whether a program runs at all. Now a line, now the same one, now nothing of use.
    fn pretend(&self) -> Res<Asker> {
        let t = lex(&self.goal)?; let after = |w: &str| -> Vec<String> { t.windows(2).filter_map(|x| match (&x[0].0, &x[1].0) { (T::Name(a), T::Name(b)) if a == w => Some(b.clone()), _ => None }).collect() }; let w = self.world(&self.texts, Box::new(|_, _| Err("nobody".into())), "pretend")?;
        let l = after("waypoint").iter().flat_map(|p| after("money").into_iter().map(move |m| format!("at {p}: when 1 == 2 {m} += 1"))).find(|l| w.balances(&[&format!("rule pretend {l}")]).is_ok()).ok_or("this goal has no waypoint where a line can change an amount")?; let n = AtomicUsize::new(0);
        Ok(Box::new(move |_, _| { let n = n.fetch_add(1, SeqCst); Ok(Said { text: if n % 5 == 3 { "I am not sure.".into() } else { format!("It may be this.\n```tacit\nrule pretend_{} {l}\n```", n / 2) }, tokens: 0, seconds: 0.0 }) }))
    }
    fn world(&self, dir: &Path, ask: Asker, name: &str) -> Res<World> { let mut w = World::new(dir.into(), self.goal.clone(), self.show.clone(), self.past.clone(), ask, &self.out.join(name), self.seconds)?; w.most = self.runs; Ok(w) }
    /// Puts the files of an answer in a folder of their own, beside the texts of people, and tries them out with workers that only pretend. Nothing is asked and nothing is proven here.
    fn check(&self, said: &str, n: usize) -> Res<PathBuf> {
        let v = files(said); if v.is_empty() { return Err("There are no files in your answer. Each one begins with a line `=== NAME`, and `===` on a line of its own ends the last one.".into()) } let d = self.out.join(format!("program-{n}")); let _ = fs::remove_dir_all(&d); fs::create_dir_all(&d).map_err(|e| e.to_string())?;
        let mine: Vec<String> = fs::read_dir(&self.texts).map_err(|e| e.to_string())?.filter_map(|f| f.ok()?.file_name().into_string().ok()).collect(); for f in &mine { fs::copy(self.texts.join(f), d.join(f)).map_err(|e| e.to_string())?; }
        for (n, t) in &v { if mine.contains(n) { return Err(format!("`{n}` is given, and cannot be changed. Use another name.")) } if n.contains('/') || n.starts_with('.') || !(n.ends_with(".md") || n == "program.tacit") { return Err(format!("`{n}` cannot be used. There is one `program.tacit`, and its texts are called something.md.")) } fs::write(d.join(n), t).map_err(|e| e.to_string())? }
        let p = fs::read_to_string(d.join("program.tacit")).map_err(|_| "There is no file `program.tacit` in your answer.".to_string())?; let w = Arc::new(self.world(&d, limited(self.pretend()?, self.runs, 0), &format!("check-{n}"))?); let o = run(w.clone(), &p); let mut e: Vec<String> = w.failed.lock().unwrap().iter().filter(|e| !e.ends_with(NO_RUNS)).cloned().collect(); e.dedup();
        o.map_err(|e| format!("Your program stops with an error: {e}"))?; if let Some(e) = e.first() { return Err(format!("A worker of your program stops with an error: {e}")) } if w.asked.load(SeqCst) == 0 { return Err("Your program asks nobody anything.".into()) } Ok(d)
    }
    /// The main agent writes a program for the goal, and may put it right twice if it does not run. Then the program runs, and sends out the workers. What comes back is what the proof let through, also if the program breaks down on the way.
    pub fn lead(&self, brief: &str, main: &Asker, workers: Asker) -> Res<Vec<String>> {
        let d = self.write(brief, main)?; let mut x = self.world(&d, workers, "run")?; x.strict = true; let x = Arc::new(x); let p = fs::read_to_string(d.join("program.tacit")).map_err(|e| e.to_string())?;
        match run(x.clone(), &p) { Ok(v) => Ok(v), Err(e) if x.broken.lock().unwrap().is_some() => Err(e), Err(e) => { x.note(json!({"event": "broke down", "error": e})); Ok(x.last.lock().unwrap().clone()) } }
    }
    /// The first half of `lead`, alone: the main agent writes a program and its texts, and may put them right twice if they do not run with workers that only pretend. No worker is asked. It gives the folder they are in.
    pub fn write(&self, brief: &str, main: &Asker) -> Res<PathBuf> {
        let w = Arc::new(self.world(&self.texts, Box::new(|_, _| Err("nobody".into())), "main")?); let mut r = blank(HashMap::from([("runs".to_string(), V::Num(self.runs as i128 * ONE))]), Me { world: w.clone(), who: "main".into(), forks: 0, talk: vec![], tried: vec![] }); let q = fill(&mut r, brief)?; let mut talk = vec![json!({"role": "user", "content": q})]; let mut dir = None; let mut why = String::new();
        for n in 1..=3 {
            let a = main("main", &json!(talk))?; w.note(json!({"event": "ask", "who": "main", "n": talk.len(), "asked": talk.last().unwrap()["content"], "said": a.text, "tokens": a.tokens, "seconds": a.seconds})); talk.push(json!({"role": "assistant", "content": a.text}));
            match self.check(&a.text, n) { Ok(d) => { w.note(json!({"event": "checked", "n": n, "ok": true})); dir = Some(d); break } Err(e) => { w.note(json!({"event": "checked", "n": n, "ok": false, "error": e})); talk.push(json!({"role": "user", "content": format!("It was tried out with workers that only pretend, and it does not run yet.\n{e}\n\nPut it right, and give all the files again.")})); why = e } }
        }
        dir.ok_or(format!("the main agent wrote no program that runs. The last error: {why}"))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    const GOAL: &str = "total o for each who in people\neach row in rows { money w = n; waypoint row\n o[who] += w }\ngive o"; const SHOW: &str = "let about = \"June\"\neach row in rows { let shown = fill('{{n}} is {{if n > 0 then fill(\"{{cash(n)}}\") else \"nothing\"}}') }";
    /// Two hidden rules: 5 more on every row over 10, and 5 less on every row of kind 2. They cancel out on a row that is both.
    fn world(ask: Asker) -> (Arc<World>, PathBuf) { books(ask, &[("A", "20,1", "25.00"), ("B", "3,2", "-2.00"), ("C", "30,2", "30.00"), ("D", "4,1", "4.00")]) }
    /// Who, their one row, and what they owe.
    fn books(ask: Asker, all: &[(&str, &str, &str)]) -> (Arc<World>, PathBuf) {
        static N: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0); let d = std::env::temp_dir().join(format!("tacit-swarm-{}-{}", std::process::id(), N.fetch_add(1, std::sync::atomic::Ordering::Relaxed))); let _ = fs::remove_dir_all(&d);
        let mut past = vec![]; for m in 0..2 { let f = d.join(format!("0{m}")); fs::create_dir_all(&f).unwrap(); fs::write(f.join("people.csv"), "who\n".to_string() + &all.iter().map(|x| format!("{}\n", x.0)).collect::<String>()).unwrap(); fs::write(f.join("rows.csv"), "who,n,kind\n".to_string() + &all.iter().map(|x| format!("{},{}\n", x.0, x.1)).collect::<String>()).unwrap(); past.push((f, all.iter().map(|x| (x.0.to_string(), x.2.to_string())).collect())) }
        fs::write(d.join("q.md"), "{{program(held)}}{{if 1 == 1 then \"two\\nlines\\n\" else 0}}WRONG\n{{wrong(held, 4)}}FINE\n{{fine(held, 4)}}ASIDE\n{{aside(held, left, 3)}}").unwrap(); (Arc::new(World::new(d.clone(), GOAL.into(), SHOW.into(), past, ask, &d.join("out"), 60.0).unwrap()), d)
    }
    const PROGRAM: &str = "let left = []\nlet held = []\nrepeat 2 {\n fork 2 into left {\n  let reply = ask(text(\"q.md\"))\n  repeat 2 { let how = measure(held, left, reply); leave how.line; stop when how.done; reply = ask(how.says) }\n }\n held = prove(left)\n}\ngive held";
    fn say(l: &str) -> Res<Said> { Ok(Said { text: format!("so\n```tacit\n{l}\n```"), tokens: 1, seconds: 0.0 }) } const X: &str = "rule x at row: when n > 10 w += 5"; const Y: &str = "rule y at row: when kind == 2 w -= 5";
    #[test] fn a_swarm_proves_together_what_seems_wrong_alone() {
        let (w, d) = world(Box::new(|who, _| match who { "g1w1" => say(X), "g2w2" => say(Y), _ => say("rule z at row: w += 1") })); assert_eq!(run(w.clone(), PROGRAM).unwrap(), [X, Y]);
        // alone, each of them spoils C, where the two rules cancel out
        assert_eq!(w.prove(&[X.into()]).unwrap(), Vec::<String>::new()); assert_eq!(w.prove(&[Y.into(), X.into(), Y.into()]).unwrap().len(), 2);
        let log = fs::read_to_string(d.join("out/log.jsonl")).unwrap(); let first = log.lines().find(|l| l.contains("g1w1") && l.contains("asked")).unwrap(); assert!(first.contains("June, A: the program says 20.00, right is 25.00 (5.00 more)") && first.contains("  - 20 is 20.00") && first.contains("June, D: the program says 4.00, right is 4.00 (the same)"), "{first}"); assert!(first.contains("two\\nlines\\nWRONG"), "{first}");
        let second = log.lines().find(|l| l.contains("g2w1") && l.contains("asked")).unwrap(); assert!(second.contains("`rule x at row: when n > 10 w += 5` puts right 2") || !second.contains("ASIDE\\n- "), "{second}");
        // the same again, from the recording
        let (w, _) = world(recorded(&log)); assert_eq!(run(w, PROGRAM).unwrap(), [X, Y]);
    }
    /// The program makes words of its own, in Tacit. The swarm gives what it gives with the same lines written out.
    #[test] fn a_program_makes_words_of_its_own() {
        const WITH: &str = "// one word uses the other, which stands below it\nword tried(held, left, reply) {\n let how = measure(held, left, reply)\n give how.line\n}\nlet left = []\nlet held = []\nrepeat 2 {\n fork 2 into left { leave tried(held, left, ask(text(\"q.md\"))) }\n held = both([], left)\n}\ngive held\nword both(a, b) { give hold([a, b]) }\nword hold(lines) { give prove(lines) }";
        let ask = || -> Asker { Box::new(|who, _| match who { "g1w1" => say(X), "g2w2" => say(Y), _ => say("rule z at row: w += 1") }) };
        let (w, d) = world(ask()); assert_eq!(run(w.clone(), WITH).unwrap(), [X, Y]); let log = fs::read_to_string(d.join("out/log.jsonl")).unwrap(); assert!(log.contains(r#""event":"word""#) && log.contains(r#""name":"tried""#) && log.contains(r#""takes":["held","left","reply"]"#), "{log}");
        // a word can be used in a text too
        let (w, d) = world(ask()); fs::write(d.join("t.md"), "{{count(pair(7))}} of {{each_line(pair(7))}}").unwrap(); fs::write(d.join("show.tacit"), "").unwrap(); let e = run(w, "word pair(a) { give [a, a + 1] }\nlet l = []\nfork 1 into l { leave ask(text(\"t.md\")) }\ngive []"); assert!(e.is_ok(), "{e:?}"); assert!(fs::read_to_string(d.join("out/log.jsonl")).unwrap().contains("2 of - 7\\n- 8"));
    }
    /// A word sees the values it takes, and nothing else of the program. Nobody can give a word of the language another meaning. A word cannot send out workers.
    #[test] fn a_word_of_the_program_has_its_limits() {
        for (p, why) in [("let secret = 5\nword peek() { give secret }\nlet x = peek()\ngive []", "in the word `peek`"), ("word prove(x) { give x }\ngive []", "`prove` is a word of the language"), ("word count(x) { give 1 }\ngive []", "`count` is a word of the language"), ("let l = []\nword f() {\n fork 2 into l { leave 1 }\n give l\n}\ngive []", "cannot `fork` or `leave`"), ("word f() { give 1 }\nword f() { give 2 }\ngive []", "is there twice"), ("word f(a) { give f(a) }\nlet x = f(1)\ngive []", "uses itself without end"), ("word f(a) { give a }\nlet x = f(1, 2)\ngive []", "takes 1 value(s), and got 2"), ("word f(a) { let b = a }\nlet x = f(1)\ngive []", "gives nothing back"), ("repeat 1 { word f() { give 1 } }\ngive []", "line 1"), ("let x = nobody(1)\ngive []", "there is no `nobody(...)`")] { let (w, _) = world(Box::new(|_, _| say(X))); let e = run(w, p).unwrap_err(); assert!(e.contains(why), "{p}: {e}"); }
        // a name called `word` is still a name, as it was before there were words
        let (w, _) = world(Box::new(|_, _| say(X))); assert!(run(w, "let word = []\nword = [word, 1]\ngive []").is_ok());
    }
    #[test] fn a_worker_that_fails_stops_nobody_else() {
        let (w, d) = world(Box::new(|who, _| if who.ends_with("w1") { Err("no answer".into()) } else if who == "g1w2" { say(X) } else { say(Y) })); assert_eq!(run(w, PROGRAM).unwrap(), [X, Y]); assert!(fs::read_to_string(d.join("out/log.jsonl")).unwrap().contains("\"failed\""));
        let (w, _) = world(Box::new(|_, _| Ok(Said { text: "no idea".into(), tokens: 1, seconds: 0.0 }))); assert_eq!(run(w, PROGRAM).unwrap(), Vec::<String>::new());
    }
    #[test] fn it_stops_when_nothing_is_wrong_and_carries_on_after_a_break() {
        let program = PROGRAM.replace("held = prove(left)", "held = prove(left); stop when solved(held)"); static N: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0); let n = || N.load(std::sync::atomic::Ordering::SeqCst);
        fn answer(who: &str) -> Res<Said> { N.fetch_add(1, std::sync::atomic::Ordering::SeqCst); if who.ends_with("w1") { say(X) } else { say(Y) } }
        // both are found in the first generation, so there is no second
        let (w, d) = world(Box::new(|who, _| answer(who))); assert_eq!(run(w, &program).unwrap(), [X, Y]); let all = n(); assert!(!fs::read_to_string(d.join("out/log.jsonl")).unwrap().contains("g2w1"));
        // the second worker gets no answer: the whole swarm stops, and nothing is given
        let f = d.join("answers.jsonl"); let (mut w, _) = world(kept(&f, Box::new(|who, _| if who.ends_with("w2") { Err("down".into()) } else { answer(who) })).unwrap()); Arc::get_mut(&mut w).unwrap().strict = true; assert!(run(w, &program).unwrap_err().contains("nobody answers: down"));
        // later, only what was not answered is asked
        let (mut w, _) = world(kept(&f, Box::new(|who, _| answer(who))).unwrap()); Arc::get_mut(&mut w).unwrap().strict = true; assert_eq!(run(w, &program).unwrap(), [X, Y]); assert_eq!(n(), 2 * all);
    }
    #[test] fn a_program_can_need_more_than_five_lines() {
        let names = ["A", "B", "C", "D", "E", "F", "G", "H"]; let rows: Vec<(String, String)> = (1..=8).map(|k| (format!("10,{k}"), format!("{}.00", 10 + k))).collect(); let all: Vec<_> = names.iter().zip(&rows).map(|(n, r)| (*n, r.0.as_str(), r.1.as_str())).collect(); let (w, _) = books(Box::new(|_, _| Err("no".into())), &all);
        let lines: Vec<String> = (1..=8).map(|k| format!("rule r{k} at row: when kind == {k} w += {k}")).collect(); let mut p = w.prove(&lines).unwrap(); p.sort(); assert_eq!(p, lines);
    }
    #[test] fn a_worker_hears_what_the_proof_will_say() {
        // C is wrong at the start. With x alone it is right by accident, because z is behind it too. So y spoils it, and still the program is right more often with both.
        let (w, _) = books(Box::new(|_, _| Err("no".into())), &[("A", "20,1", "25.00"), ("B", "3,2", "-2.00"), ("C", "30,2", "35.00"), ("D", "4,1", "4.00"), ("E", "5,2", "0.00")]); let mut me = Me { world: w.clone(), who: "t".into(), forks: 0, talk: vec![], tried: vec![] };
        let V::Row(t, _) = w.measure(&mut me, &[X.into()], &[], &say(Y).unwrap().text).unwrap() else { panic!() }; let a = t.rows[0][2].show(); assert!(a.contains("puts right 4 of the 4") && a.contains("spoils 2 of the 6") && a.contains("It earns its place all the same"), "{a}"); assert_eq!(w.prove(&[X.into(), Y.into()]).unwrap(), [X, Y]);
    }
    #[test] fn a_try_runs_like_a_rule_and_its_evidence_is_no_part_of_it() {
        let t = "try x at row: when n > 10 w += 5   [helps 63, hurts 4]"; assert_eq!(same_line(t), X); assert_eq!(same_line(&format!("{X} [helps 999, hurts 0]")), X); assert_eq!(as_try(X), "try x at row: when n > 10 w += 5"); assert_eq!(same_line("rule y at row: when kind in [10, 20] w += 5"), "rule y at row: when kind in [10, 20] w += 5");
        let (w, _) = world(Box::new(|_, _| Err("no".into()))); assert_eq!(w.balances(&[t]).unwrap(), w.balances(&[X]).unwrap()); assert!(join(GOAL, &[t]).unwrap().contains("[helps 63, hurts 4]")); assert!(join(GOAL, &["try x at row: give 5"]).is_err());
        assert_eq!(one_line("a\n```tacit\ntry x at row: when n > 10 w += 5 [helps 9, hurts 0]\n```").unwrap(), X);
    }
    #[test] fn only_proven_lines_can_be_given() {
        let go = |p: &str| run(world(Box::new(|_, _| say(X))).0, p); let e = |p: &str| go(p).unwrap_err();
        assert!(e(&format!("give ['{X}']")).contains("is not proven: rule x")); assert!(e(&format!("give ['{}']", as_try(X))).contains("is not proven: try x")); assert!(e("let left = []\nfork 1 into left { leave measure([], [], ask(\"q\")).line }\ngive left").contains("is not proven: try x"));
        // what an agent leaves is a try, and comes out of the proof as a rule
        assert_eq!(go(&format!("give prove(['{}   [helps 1, hurts 0]', '{Y}'])", as_try(X))).unwrap(), [X, Y]);
    }
    /// Twelve rules at once, and each of sixty people has many of them, so hardly any balance is ever right until nearly all are found.
    #[test] fn right_lines_show_before_anything_can_be_proven() {
        let mut r = 5u64; let n = 300; let rules: Vec<Vec<i64>> = (0..12).map(|k| (0..n).map(|_| { let (a, b) = (next(&mut r) % 100, next(&mut r) % 90_000); if a < 45 { if k % 2 == 0 { 100 * (k as i64 + 3) } else { (b as i64 + 500) * (k as i64 + 1) / 100 } } else { 0 } }).collect()).collect();
        let off: Vec<i64> = (0..n).map(|i| rules.iter().map(|d| d[i]).sum()).collect(); let wrong: Vec<Vec<i64>> = (0..6).map(|k| (0..n).map(|_| if next(&mut r) % 100 < 45 { 100 * (k as i64 + 2) } else { 0 }).collect()).collect();
        let lines: Vec<Vec<i64>> = rules[..8].iter().chain(&wrong).cloned().collect(); let h = helps(&off, &lines); let on: Vec<bool> = h.iter().map(|x| x.is_enough()).collect(); assert!(on[..8].iter().filter(|x| **x).count() >= 7, "{h:?}"); assert!(on[8..].iter().all(|x| !x), "{h:?}"); assert!(h[..8].iter().filter(|x| x.is_enough()).all(|x| x.helps > x.hurts));
        assert!(off.iter().zip(&rules[0]).filter(|(a, b)| a == b).count() < 10); assert_eq!(helps(&off, &[]), vec![]); assert_eq!(helps(&[0; 5], &[vec![1; 5]])[0].on, false);
    }
    #[test] fn helping_writes_tries_with_what_they_do() {
        let names: Vec<String> = (0..40).map(|k| format!("P{k}")).collect(); let rows: Vec<(String, String)> = (0..40).map(|k| (format!("{},{}", 20 + k * 3, k % 2 + 1), format!("{}.{:02}", 20 + k * 3 + if k % 2 == 0 { 7 } else { 0 } + (k * 13) % 9, (k * 37) % 100))).collect(); let all: Vec<_> = names.iter().zip(&rows).map(|(n, r)| (n.as_str(), r.0.as_str(), r.1.as_str())).collect();
        let (w, d) = books(Box::new(|_, _| Err("no".into())), &all); let o = w.helping(&["rule z at row: when n > 1000 w += 5".into(), X.into()], &[]); assert!(o.iter().all(|l| l.starts_with("try ") && l.contains("[helps ")), "{o:?}"); assert!(fs::read_to_string(d.join("out/log.jsonl")).unwrap().contains("\"event\":\"helping\""));
        let p = "let left = ['rule x at row: when n > 10 w += 5']\nlet held = prove(left)\nlet now = helping(left, held)\ngive held"; assert_eq!(run(world(Box::new(|_, _| say(X))).0, p).unwrap(), Vec::<String>::new());
    }
    fn job(runs: usize) -> (Job, PathBuf) { let (w, d) = world(Box::new(|_, _| say(X))); let texts = d.join("texts"); fs::create_dir_all(&texts).unwrap(); fs::write(texts.join("GIVEN.md"), "given {{X}}").unwrap(); let past = w.past.clone(); (Job { goal: GOAL.into(), show: SHOW.into(), past, texts, out: d.join("lead"), runs, seconds: 60.0 }, d) }
    const GOOD: &str = "I think so.\n=== program.tacit\n```tacit\nlet left = []\nlet held = []\nrepeat 5 {\n  fork 2 into left { leave measure(held, left, ask(text(\"find.md\"))).line }\n  held = prove(left)\n}\ngive held\n```\n=== find.md\nFind one. {{runs_left()}} left. {{wrong(held, 1)}}\n===\nThat is all.";
    #[test] fn a_main_agent_writes_the_program_and_puts_it_right() {
        let (j, d) = job(6); let n = Arc::new(AtomicUsize::new(0)); let m = n.clone(); let main: Asker = Box::new(move |who, talk| { assert_eq!(who, "main"); let k = m.fetch_add(1, SeqCst); let t = talk.to_string(); Ok(Said { text: match k { 0 => { assert!(t.contains("6 runs") && t.contains("given {{X}}")); GOOD.replace("ask(text", "ask(txt") } 1 => { assert!(t.contains("there is no `txt`") || t.contains("txt"), "{t}"); GOOD.replace("=== find.md", "=== GIVEN.md") } _ => { assert!(t.contains("`GIVEN.md` is given, and cannot be changed")); GOOD.into() } }, tokens: 1, seconds: 0.0 }) });
        let asked = Arc::new(AtomicUsize::new(0)); let a = asked.clone(); let workers = limited(Box::new(move |who, _| { a.fetch_add(1, SeqCst); if who.ends_with("w1") { say(X) } else { say(Y) } }), 6, 0);
        // Ten questions are in the program and six are allowed. What was proven by then comes back.
        assert_eq!(j.lead("You have {{runs}} runs. {{plain(\"GIVEN.md\")}}", &main, workers).unwrap(), [X, Y]); assert_eq!((n.load(SeqCst), asked.load(SeqCst)), (3, 6)); let l = fs::read_to_string(d.join("lead/run/log.jsonl")).unwrap(); assert!(l.contains("Find one. 6 left.") && l.contains("Find one. 4 left."));
        assert!(fs::read_to_string(d.join("lead/main/log.jsonl")).unwrap().contains("\"ok\":true"));
    }
    /// Bet 4: the main agent only writes. Its program is tried out with workers that pretend, and no worker is asked.
    #[test] fn a_main_agent_can_write_a_program_that_is_not_run_yet() {
        let (j, d) = job(6); let main: Asker = Box::new(|_, _| Ok(Said { text: GOOD.into(), tokens: 1, seconds: 0.0 })); let at = j.write("You have {{runs}} runs.", &main).unwrap();
        assert_eq!(at, d.join("lead/program-1")); assert!(fs::read_to_string(at.join("program.tacit")).unwrap().contains("give held")); assert!(at.join("find.md").exists() && at.join("GIVEN.md").exists()); assert!(!d.join("lead/run").exists());
    }
    #[test] fn a_program_that_breaks_down_keeps_what_was_proven() {
        let (j, _) = job(9); let p = GOOD.replace("repeat 5 {", "repeat 1 {").replace("give held", "give nobody"); let main: Asker = Box::new(move |_, _| Ok(Said { text: p.clone(), tokens: 0, seconds: 0.0 })); let e = j.lead("go", &main, Box::new(|_, _| say(X))); assert!(e.unwrap_err().contains("wrote no program that runs"));
        // it runs with pretend workers, who never prove anything, and stops with real ones
        let (j, _) = job(9); let p = GOOD.replace("repeat 5 {", "repeat 1 {").replace("give held", "if count(held) > 0 then held = held[7]\ngive held"); let q = GOOD.replace("repeat 5 {", "repeat 1 {").replace("give held", "let x = if count(held) > 0 then held[7] else 1\ngive held"); let main: Asker = Box::new(move |_, t| Ok(Said { text: if t.as_array().unwrap().len() == 1 { p.clone() } else { q.clone() }, tokens: 0, seconds: 0.0 })); assert_eq!(j.lead("go", &main, Box::new(|w, _| if w.ends_with("w1") { say(X) } else { say(Y) })).unwrap(), [X, Y]);
    }
    #[test] fn clues_are_what_is_left_over_again_and_again() {
        let (w, _) = books(Box::new(|_, _| Err("no".into())), &[("A", "100,1", "107.00"), ("B", "200,2", "204.00"), ("C", "300,2", "306.00"), ("D", "450,2", "459.00"), ("E", "40,1", "47.00"), ("F", "9,1", "9.00")]); let c = w.clues(&[]); let c: Vec<(&str, usize)> = c.iter().map(|x| (x.0.as_str(), x.1.len())).collect(); assert_eq!(&c[..2], [("2% more", 6), ("7.00 more", 4)]); assert!(w.clues(&["rule f at row: when kind == 1 and n > 9 w += 7".into()]).iter().all(|x| x.0 != "7.00 more"));
        let see = Arc::new(Mutex::new(String::new())); let s = see.clone(); let (w, d) = books(Box::new(move |_, t| { *s.lock().unwrap() = t.to_string(); say(X) }), &[("A", "100,1", "107.00"), ("B", "200,2", "204.00"), ("E", "40,1", "47.00")]); fs::write(d.join("c.md"), "{{each_line(clues([], 5))}}BEHIND\n{{behind([], clues([], 5)[0], 2)}}{{if clues([], 5)[4] == nothing then \"that is all\" else \"\"}} SIMPLEST {{simplest([], 2)}}").unwrap();
        run(w.clone(), "let left = []\nfork 1 into left { let a = ask(text(\"c.md\")) }\ngive left").unwrap(); assert_eq!(w.failed.lock().unwrap().join(" "), ""); let t = see.lock().unwrap().clone(); assert!(t.contains("- 7.00 more, in 4 balances") && t.contains("107.00 (7.00 more)") && !t.contains("204.00 (4.00 more)\\n  - 200 is 200.00\\nBEHIND") && t.contains("that is all"), "{t}");
    }
    /// Twelve rules, and a line that is right puts next to nothing right by itself.
    #[test] fn a_worker_hears_when_there_is_less_left_to_explain() { let names: Vec<String> = (0..60).map(|k| format!("P{k}")).collect(); let rows: Vec<(String, String)> = (0..60).map(|k| { let n = 20 + k * 3; let o = if k % 2 == 0 { 700 } else { 0 } + if k % 3 == 0 { 137 * (k % 7 + 1) } else { 55 * (k % 4 + 1) }; (format!("{n},{}", k % 2 + 1), format!("{}.{:02}", n + o / 100, o % 100)) }).collect(); let all: Vec<_> = names.iter().zip(&rows).map(|(n, r)| (n.as_str(), r.0.as_str(), r.1.as_str())).collect(); let (w, _) = books(Box::new(|_, _| Err("no".into())), &all); let mut me = Me { world: w.clone(), who: "g1w1".into(), forks: 0, talk: vec![], tried: vec![] }; let V::Row(t, i) = w.measure(&mut me, &[], &[], "```tacit\nrule a at row: when kind == 1 w += 7\n```").unwrap() else { panic!() }; assert!(Run::cell(&t, i, "says").unwrap().show().contains("balances are closer to being explained with it")) }
    #[test] fn many_lines_in_one_answer() {
        let a = "so\n```tacit\nrule a at row: when n > 25 w += 5\nrule b at row: when n > 10 w += 5 [helps 900, hurts 0]\ntry c at row: when kind == 2 w -= 5\nrule d at row: when m > 1 w += 5\nrule e at row: when n > 999 w += 5\n```"; let (w, d) = world(Box::new(|_, _| Err("no".into()))); let mut me = Me { world: w.clone(), who: "g1w1".into(), forks: 0, talk: vec![], tried: vec![] };
        let V::Row(t, i) = w.measure_each(&mut me, &[], &[], a).unwrap() else { panic!() }; let c = |n: &str| Run::cell(&t, i, n).unwrap().show(); let s = c("says"); assert_eq!(c("best"), "try b at row: when n > 10 w += 5"); assert!(s.contains("6 balances were wrong and 2 were right") || s.contains("balances were wrong"), "{s}"); assert!(s.contains("`rule d at row: when m > 1 w += 5` does not run") && s.contains("`rule b at row: when n > 10 w += 5` changes 4") && !s.contains("900"), "{s}"); let V::List(l) = Run::cell(&t, i, "lines").unwrap() else { panic!() }; assert_eq!(l.len(), 3);
        let V::Row(t, i) = w.measure_each(&mut me, &[], &[], a).unwrap() else { panic!() }; assert_eq!(Run::cell(&t, i, "done").unwrap().show(), "true"); let V::Row(t, i) = w.measure_each(&mut me, &[], &[], "nothing").unwrap() else { panic!() }; assert_eq!(Run::cell(&t, i, "best").unwrap().show(), V::Nothing.show());
        drop(d); let a = a.to_string(); let (w, _) = world(Box::new(move |_, _| Ok(Said { text: a.clone(), tokens: 1, seconds: 0.0 }))); assert_eq!(run(w, "let left = []\nfork 1 into left { leave each measure_each([], [], ask(\"q\")).lines }\nlet n = count(left)\ngive if n == 3 then prove(left) else []").unwrap(), ["rule b at row: when n > 10 w += 5", "rule c at row: when kind == 2 w -= 5"]);
    }
    /// Old recordings count on this: a list that is left stays one thing, and only `leave each` spreads it out. The proof finds the lines either way.
    #[test] fn a_list_is_left_whole_or_each() {
        let a = "```tacit\nrule b at row: when n > 10 w += 5\nrule c at row: when kind == 2 w -= 5\n```"; for (word, n) in [("leave", 1), ("leave each", 2)] { let (w, _) = world(Box::new(move |_, _| Ok(Said { text: a.into(), tokens: 1, seconds: 0.0 }))); let got = run(w, &format!("let left = []\nfork 1 into left {{ {word} measure_each([], [], ask(\"q\")).lines }}\nlet n = count(left)\ngive if n == {n} then prove(left) else []")).unwrap(); assert_eq!(got.len(), 2, "{word}") }
    }
    /// Kind 1 gets 5 from 10 on. A piece of it is held already, and the whole line must not look as if it did that piece twice.
    #[test] fn a_whole_rule_takes_the_place_of_its_pieces() {
        let (w, _) = books(Box::new(|_, _| Err("no".into())), &[("A", "40,1", "45.00"), ("B", "30,1", "35.00"), ("C", "12,1", "17.00"), ("D", "4,1", "4.00")]); let mut me = Me { world: w.clone(), who: "g1w1".into(), forks: 0, talk: vec![], tried: vec![] }; let piece = "rule p at row: when n > 25 w += 5".to_string(); let l = "```tacit\nrule all at row: when n >= 10 w += 5\n```";
        let V::Row(t, i) = w.measure(&mut me, &[piece.clone()], &[], l).unwrap() else { panic!() }; let c = |n: &str| Run::cell(&t, i, n).unwrap().show(); assert_eq!((c("spoiled").as_str(), c("done").as_str()), ("0", "true")); assert!(c("says").contains("in the place of `rule p at row: when n > 25 w += 5`, which does a part"), "{}", c("says")); assert_eq!(w.beyond(&[X.into()], Y), [X]);
    }
    /// Two rules are tangled, and the line has the right amount with a wrong condition. The places come from the pennies.
    #[test] fn where_an_amount_happened_is_deduced() {
        let (w, _) = books(Box::new(|_, _| Err("no".into())), &[("A", "40,1", "45.00"), ("B", "30,2", "35.00"), ("C", "12,1", "17.00"), ("D", "4,1", "4.00"), ("E", "90,2", "95.07"), ("F", "7,2", "7.07")]); let m = w.marks(&[], "try x at row: when kind == 1 w += 5 [helps 9, hurts 0]").unwrap(); let see = |yes: bool, hit: bool| m.iter().filter(|x| x.yes == yes && x.hit == hit).count(); assert!(see(true, true) > 0 && see(true, false) > 0 && see(false, true) > 0, "{} {} {}", see(true, true), see(true, false), see(false, true));
        let with = w.marks(&["rule p at row: when n > 35 w += 5".into()], "rule x at row: when kind == 1 w += 5").unwrap(); assert_eq!(with.iter().filter(|x| x.yes).count(), m.iter().filter(|x| x.yes).count());
        let t = w.where_it_happened(&[], "rule x at row: when kind == 1 w += 5", &[], 4, 1).unwrap(); assert!(t.contains("IT HAPPENED HERE") && t.contains("(your line misses this one)") && t.contains("(your line picks this one by mistake)"), "{t}"); assert!(w.where_it_happened(&[], "rule x at row: when kind == 1 w += 6.01", &[], 4, 1).unwrap().contains("So the amount is wrong"));
    }
    /// The agent names the amount and the facts. Tacit finds which fact matters, and its limits. Without the right fact it finds nothing that fits.
    #[test] fn tacit_finds_the_condition_among_the_facts() {
        let rows: Vec<(String, String, String)> = (1..=40).map(|k| { let n = k * 10; let kind = k % 3 + 1; let up = if kind == 2 && (100..=300).contains(&n) { 5 } else { 0 }; (format!("P{k}"), format!("{n},{kind}"), format!("{}.00", n + up)) }).collect(); let all: Vec<_> = rows.iter().map(|r| (r.0.as_str(), r.1.as_str(), r.2.as_str())).collect(); let (w, _) = books(Box::new(|_, _| Err("no".into())), &all); let f = |l: &[&str]| l.iter().map(|x| x.to_string()).collect::<Vec<_>>();
        let got = w.conditions(&[], "rule x at row: when n > 350 w += 5", &f(&["n", "kind", "this is no fact", "kind == 3"]), 2).unwrap(); let held = w.prove(&got).unwrap(); assert_eq!(w.balances(&[held[0].as_str()]).unwrap(), w.right, "{got:?}"); assert!(got[0].starts_with("try x at row: when ") && got[0].contains("kind == 2") && got[0].ends_with(" w += 5"), "{got:?}");
        assert!(w.conditions(&[], "rule x at row: w += 6", &f(&["n"]), 2).unwrap().is_empty()); assert_eq!(action("rule x at row: when n > 3 and kind == 2 w += 3% of n").unwrap(), ("row".to_string(), "w += 3% of n".to_string())); assert_eq!(facts_in(&V::List(vec![V::Text("a\nb".into()), V::List(vec![V::Text("so\n```\nb\nc\n```".into())])])), ["a", "b", "c"]);
    }
    /// Kind 2 gets 5, and everything from 100 on gets 3% as well. So 5 is hardly ever missing alone, and the two have to be read together.
    /// Where one rule alone is behind a balance, Tacit names its amount from the pennies: first the share that every balance has, and with that held, the flat sum that is left in a third of them.
    #[test] fn amounts_are_seen_in_the_pennies() {
        let rows: Vec<(String, String, String)> = (1..=60).map(|k| { let n = 90 + k * 10; let kind = k % 3 + 1; let up = n * 3 + if kind == 2 { 500 } else { 0 }; (format!("P{k}"), format!("{n},{kind}"), format!("{}.{:02}", n + up / 100, up % 100)) }).collect(); let all: Vec<_> = rows.iter().map(|r| (r.0.as_str(), r.1.as_str(), r.2.as_str())).collect(); let (w, d) = books(Box::new(|_, _| Err("no".into())), &all);
        let (places, bases) = (vec!["at row: w".to_string()], vec!["n".to_string(), "kind".to_string()]);
        assert_eq!(w.amounts_seen(&[], &places, &bases, 10).unwrap(), vec![("rule a1 at row: w += 3% of n".to_string(), 80)], "the test books hold every row in two months");
        assert_eq!(w.amounts_seen(&["rule share at row: w += 3% of n".to_string()], &places, &bases, 10).unwrap(), vec![("rule a1 at row: w += 5".to_string(), 40)]);
        assert!(w.amounts_seen(&[], &[], &bases, 10).is_err());
        let l = run(w.clone(), "let seen = amounts_seen([], [\"at row: w\"], [\"n\"], 10)\ngive prove(conditions([], seen, [\"n\", \"kind\"], 3))").unwrap(); assert_eq!(l.len(), 1, "{l:?}"); drop(d);
    }
    /// An amount that falls on two rows of one balance is seen too, and it is named once: a flat sum for each row, and a share of each row.
    #[test] fn amounts_are_seen_in_several_places_together() {
        let make = |extra: &dyn Fn(u64) -> u64| -> (Arc<World>, PathBuf, usize) {
            static N: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0); let d = std::env::temp_dir().join(format!("tacit-seen-{}-{}", std::process::id(), N.fetch_add(1, std::sync::atomic::Ordering::Relaxed))); let _ = fs::remove_dir_all(&d);
            let (mut rows, mut right, mut hit) = (String::from("who,n,kind\n"), vec![], 0); for k in 1..=30u64 { let mut b = 0; let mut any = false; for j in 0..1 + k % 3 { let n = 100 + 10 * k + j; let kind = if (k + j) % 2 == 0 { 2 } else { 1 }; rows += &format!("P{k},{n},{kind}\n"); b += n * 100 + if kind == 2 { any = true; extra(n) } else { 0 } } hit += any as usize; right.push((format!("P{k}"), format!("{}.{:02}", b / 100, b % 100))) }
            let mut past = vec![]; for m in 0..2 { let f = d.join(format!("0{m}")); fs::create_dir_all(&f).unwrap(); fs::write(f.join("people.csv"), "who\n".to_string() + &(1..=30).map(|k| format!("P{k}\n")).collect::<String>()).unwrap(); fs::write(f.join("rows.csv"), &rows).unwrap(); past.push((f, right.iter().cloned().collect())) }
            (Arc::new(World::new(d.clone(), GOAL.into(), SHOW.into(), past, Box::new(|_, _| Err("no".into())), &d.join("out"), 60.0).unwrap()), d, 2 * hit) };
        let places = vec!["at row: w".to_string()];
        let (w, d, n) = make(&|_| 700); assert_eq!(w.amounts_seen(&[], &places, &[], 10).unwrap(), vec![("rule a1 at row: w += 7".to_string(), n)], "£7 on one row, and £14 where two rows of a balance have it"); let _ = fs::remove_dir_all(d);
        let (w, d, n) = make(&|n| n * 10); assert_eq!(w.amounts_seen(&[], &places, &["n".to_string()], 10).unwrap()[0], ("rule a1 at row: w += 10% of n".to_string(), n)); let _ = fs::remove_dir_all(d);
    }
    /// A worker names amounts that the bases cannot say. The one that shows in the pennies is given, and the one that does not is left out.
    #[test] fn a_named_candidate_is_given_only_if_it_shows() {
        let rows: Vec<(String, String, String)> = (1..=60).map(|k| { let n = 90 + k * 10; let kind = k % 3 + 1; let up = if kind == 2 { (n - 50) * 4 } else { 0 }; (format!("P{k}"), format!("{n},{kind}"), format!("{}.{:02}", n + up / 100, up % 100)) }).collect(); let all: Vec<_> = rows.iter().map(|r| (r.0.as_str(), r.1.as_str(), r.2.as_str())).collect(); let (w, d) = books(Box::new(|_, _| Err("no".into())), &all);
        let places = vec!["at row: w".to_string()]; assert!(w.amounts_seen(&[], &places, &["n".to_string()], 10).unwrap().is_empty(), "4% of what is above 50 is no share of n");
        let also = vec!["rule right at row: w += 4% of (n - 50)".to_string(), "rule wrong at row: w += 9% of (n - 20)".to_string()];
        assert_eq!(w.amounts_seen_also(&[], &places, &["n".to_string()], 10, &also).unwrap(), vec![("rule a1 at row: w += 4% of (n - 50)".to_string(), 40)]);
        let l = run(w.clone(), "let seen = amounts_seen([], [\"at row: w\"], [\"n\"], 10, [\"rule wrong at row: w += 9% of (n - 20)\", \"rule right at row: w += 4% of (n - 50)\"])\ngive prove(conditions([], seen, [\"n\", \"kind\"], 3))").unwrap(); assert_eq!(l.len(), 1, "{l:?}"); let l: Vec<&str> = l.iter().map(|x| x.as_str()).collect(); assert_eq!(w.balances(&l).unwrap(), w.right); drop(d);
    }
    /// £7 goes on one row of every second person. The pennies cannot say whether it belongs to the person or to a row: it is named in the first place given. Asked with the row first, the condition is found by counting.
    #[test] fn an_unsure_sum_goes_in_the_first_place_given() {
        let goal = "total o for each who in people\neach row in rows { money w = n\n waypoint row\n o[who] += w }\neach p in people { money b = o[who]\n let before = b\n waypoint person\n o[who] += b - before }\ngive o";
        let d = std::env::temp_dir().join(format!("tacit-each-place-{}", std::process::id())); let _ = fs::remove_dir_all(&d);
        let (mut rows, mut right) = (String::from("who,n,kind\n"), vec![]); for k in 1..=30u64 { let mut b = 0; for j in 0..3 { let n = 100 + 10 * k + j; let kind = if j == 0 && k % 2 == 0 { 2 } else { 1 }; rows += &format!("P{k},{n},{kind}\n"); b += n * 100 + if kind == 2 { 700 } else { 0 } } right.push((format!("P{k}"), format!("{}.{:02}", b / 100, b % 100))) }
        let mut past = vec![]; for m in 0..2 { let f = d.join(format!("0{m}")); fs::create_dir_all(&f).unwrap(); fs::write(f.join("people.csv"), "who\n".to_string() + &(1..=30).map(|k| format!("P{k}\n")).collect::<String>()).unwrap(); fs::write(f.join("rows.csv"), &rows).unwrap(); past.push((f, right.iter().cloned().collect())) }
        let w = World::new(d.clone(), goal.into(), SHOW.into(), past, Box::new(|_, _| Err("no".into())), &d.join("out"), 60.0).unwrap(); let (person, row) = ("at person: b".to_string(), "at row: w".to_string());
        assert_eq!(w.amounts_seen(&[], &[person.clone(), row.clone()], &[], 10).unwrap(), vec![("rule a1 at person: b += 7".to_string(), 30)]);
        let seen = w.amounts_seen(&[], &[row, person], &[], 10).unwrap(); assert_eq!(seen, vec![("rule a1 at row: w += 7".to_string(), 30)]);
        let got = w.conditions_together(&[], &[seen[0].0.clone()], &["n".to_string(), "kind".to_string()], 3).unwrap(); let held = w.prove(&got).unwrap(); assert_eq!(held.len(), 1, "{got:?}"); assert!(held[0].contains("kind"), "{held:?}"); let l: Vec<&str> = held.iter().map(|x| x.as_str()).collect(); assert_eq!(w.balances(&l).unwrap(), w.right); let _ = fs::remove_dir_all(d);
    }
    /// £7 goes on every row of kind 2. Every balance has three rows, and each would take the same £7, so the pennies say how many rows took it and never which. The condition is found from the numbers alone.
    #[test] fn a_condition_is_found_from_how_many_places() {
        let d = std::env::temp_dir().join(format!("tacit-how-many-{}", std::process::id())); let _ = fs::remove_dir_all(&d);
        let (mut rows, mut right) = (String::from("who,n,kind\n"), vec![]); for k in 1..=30u64 { let mut b = 0; for j in 0..3 { let n = 100 + 10 * k + j; let kind = if j < k % 3 { 2 } else { 1 }; rows += &format!("P{k},{n},{kind}\n"); b += n * 100 + if kind == 2 { 700 } else { 0 } } right.push((format!("P{k}"), format!("{}.{:02}", b / 100, b % 100))) }
        let mut past = vec![]; for m in 0..2 { let f = d.join(format!("0{m}")); fs::create_dir_all(&f).unwrap(); fs::write(f.join("people.csv"), "who\n".to_string() + &(1..=30).map(|k| format!("P{k}\n")).collect::<String>()).unwrap(); fs::write(f.join("rows.csv"), &rows).unwrap(); past.push((f, right.iter().cloned().collect())) }
        let w = World::new(d.clone(), GOAL.into(), SHOW.into(), past, Box::new(|_, _| Err("no".into())), &d.join("out"), 60.0).unwrap(); let seven = "try seven at row: w += 7".to_string();
        let (marks, some) = w.counted(&[], &[seven.clone()]).unwrap(); assert!(marks[0].1.iter().all(|m| !m.yes), "no place can be told"); assert_eq!(some[0].iter().filter(|g| g.many > 0).count(), 40, "20 people have it, in two months"); assert!(some[0].iter().all(|g| g.rows.len() == 3 && g.many <= 2));
        let got = w.conditions_together(&[], &[seven], &["n".to_string(), "kind".to_string()], 3).unwrap(); let held = w.prove(&got).unwrap(); assert_eq!(held.len(), 1, "{got:?}"); assert!(held[0].contains("kind"), "{held:?}"); let l: Vec<&str> = held.iter().map(|x| x.as_str()).collect(); assert_eq!(w.balances(&l).unwrap(), w.right); let _ = fs::remove_dir_all(d);
    }
    #[test] fn tangled_amounts_are_read_together() {
        let rows: Vec<(String, String, String)> = (1..=60).map(|k| { let n = 90 + k * 10; let kind = k % 3 + 1; let up = n * 3 + if kind == 2 { 500 } else { 0 }; (format!("P{k}"), format!("{n},{kind}"), format!("{}.{:02}", n + up / 100, up % 100)) }).collect(); let all: Vec<_> = rows.iter().map(|r| (r.0.as_str(), r.1.as_str(), r.2.as_str())).collect(); let (w, d) = books(Box::new(|_, _| Err("no".into())), &all);
        let five = "try five at row: w += 5"; assert!(w.marks(&[], five).unwrap().iter().all(|m| !m.yes)); let both = w.together(&[], &[five.into(), "try share at row: w += 3% of n".into()]).unwrap(); let n = |i: usize| both[i].1.iter().filter(|m| m.yes).count(); assert!(n(0) >= 15 && n(1) >= 50, "{} {}", n(0), n(1)); let twice = w.together(&[], &[five.into(), "try five_again at row: w += 5.00".into(), "try share at row: w += 3% of n".into()]).unwrap(); let n = |i: usize| twice[i].1.iter().filter(|m| m.yes).count(); assert!(n(0) >= 15 && n(1) == 0 && n(2) >= 50, "the same amount written twice: {} {} {}", n(0), n(1), n(2)); drop(d);
        let t = w.where_it_happened(&[], "try five at row: when n > 400 w += 5", &["try share at row: w += 3% of n".to_string()], 6, 1).unwrap(); assert!(t.contains("IT HAPPENED HERE") && !t.contains("So the amount is wrong"), "{t}"); let l = run(w.clone(), "let a = [\"try five at row: when n > 400 w += 5\", \"try share at row: when kind == 1 w += 3% of n\"]\ngive prove(conditions([], a, [\"n\", \"kind\"], 3))").unwrap(); let l: Vec<&str> = l.iter().map(|x| x.as_str()).collect(); assert_eq!(w.balances(&l).unwrap(), w.right, "{l:?}");
    }
    #[test] fn nobody_gets_more_runs_than_a_person_allows() { let a = limited(Box::new(|_, _| say(X)), 3, 1); let t = json!([]); assert!(a("a", &t).is_ok() && a("b", &t).is_ok()); assert_eq!(a("c", &t).err().unwrap(), NO_RUNS); let a = limited(Box::new(|_, _| Err("away".into())), 1, 0); assert_eq!(a("a", &t).err().unwrap(), "away"); assert_eq!(a("a", &t).err().unwrap(), "away") }
    #[test] fn files_in_an_answer() { let f = files("x\n=== a.md ===\none\n```tacit\ny\n```\n=== program.tacit\n```tacit\ngive []\n```\n===\nbye"); assert_eq!(f, [("a.md".to_string(), "one\n```tacit\ny\n```\n".to_string()), ("program.tacit".into(), "give []\n".into())]) }
    #[test] fn only_a_swarm_can_ask() { let d = world(Box::new(|_, _| Err("no".into()))).1; let e = |l: &str| Run::new(&d.join("00"), &json!({})).unwrap().run(&parse(&join(GOAL, &[l]).unwrap()).unwrap()).unwrap_err(); assert!(e("rule x at row: w += ask(\"how much?\")").contains("there is no `ask` here")); assert!(e("rule x at row: w += text(\"01.csv\")").contains("there is no `text` here")); }
}
