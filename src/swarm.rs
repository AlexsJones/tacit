//! Programs that improve a program. `repeat` is a generation, `fork` sends out workers at the same time, each `leave`s something behind, and `prove` keeps what holds up.
//! The goal, the past months and what counts as proof come from whoever starts it. Neither the program nor a worker can change them.
use super::*;
use std::{collections::BTreeMap, fs, io::Write, path::PathBuf, sync::Mutex, time::Instant};

pub const CALLS: [&str; 14] = ["solved", "cash", "fill", "text", "ask", "measure", "runs", "prove", "wrong", "fine", "aside", "after", "each_line", "program"];
pub struct Said { pub text: String, pub tokens: u64, pub seconds: f64 }
/// Who asks, and the conversation so far.
pub type Asker = Box<dyn Fn(&str, &Value) -> Res<Said> + Send + Sync>;
pub struct World { /** where the program and its texts are */ dir: PathBuf, goal: String, /** what a worker gets to see of one balance */ show: String, past: Vec<Month>, ask: Asker, log: Mutex<fs::File>, began: Instant, limit: f64, /** every balance: its month, whose it is, and how many pennies the starting program is off */ keys: Vec<(usize, String)>, start: Vec<i64>, right: Vec<i64>, /** what each line changes, worked out once */ does: Mutex<HashMap<String, Arc<Res<Vec<i64>>>>>, /** stop everything when nobody answers, so that it can carry on later, and no worker is lost on the way */ pub strict: bool, broken: Mutex<Option<String>> }
/// One worker, or the program itself.
pub struct Me { world: Arc<World>, who: String, forks: usize, talk: Vec<Value>, tried: Vec<String> }
#[derive(Clone, Copy, Debug, Default, PartialEq)] struct Score { fixed: usize, wrong: usize, spoiled: usize, fine: usize }
fn pennies(s: &str) -> i64 { s.replace('.', "").parse().unwrap_or(0) }
fn cash(p: i64) -> String { money(p as i128 * ONE / 100) }
fn hash(s: &str) -> u64 { s.bytes().fold(0xcbf29ce484222325, |h, b| (h ^ b as u64).wrapping_mul(0x100000001b3)) }
fn next(s: &mut u64) -> u64 { *s = s.wrapping_add(0x9E3779B97F4A7C15); let mut z = *s; z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9); z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB); z ^ (z >> 31) }
fn texts(v: &V) -> Vec<String> { match v { V::List(l) => l.iter().filter(|x| !matches!(x, V::Nothing)).map(|x| x.show()).collect(), V::Nothing => vec![], x => vec![x.show()] } }
fn list(v: Vec<String>) -> V { V::List(v.into_iter().map(V::Text).collect()) }
fn record(v: Vec<(&str, V)>) -> V { let (c, r): (Vec<_>, Vec<_>) = v.into_iter().map(|(a, b)| (a.to_string(), b)).unzip(); V::Row(Arc::new(Table { own: c.len(), cols: c, rows: vec![r] }), 0) }
/// The lines in the last block of code of a reply.
fn block(s: &str) -> Option<Vec<String>> { let p: Vec<&str> = s.split("```").collect(); (p.len() > 2).then(|| p[(p.len() - 1) / 2 * 2 - 1]).and_then(|b| b.split_once('\n')).map(|x| x.1.lines().map(|l| l.trim().to_string()).filter(|l| !l.is_empty() && !l.starts_with("//")).collect()) }
fn one_line(s: &str) -> Res<String> {
    let v = block(s).ok_or("There is no code block in your answer. If it was cut off, it was too long: keep your thinking much shorter.")?;
    match v.as_slice() { [l] if l.starts_with("rule ") && l.contains(" at ") => Ok(l.clone()), [_] => Err("It has to begin with `rule NAME at WAYPOINT:`.".into()), _ => Err(format!("It has to be one line, and there are {} in your code block.", v.len())) }
}
impl World {
    pub fn new(dir: PathBuf, goal: String, show: String, past: Vec<Month>, ask: Asker, out: &Path, limit: f64) -> Res<World> {
        fs::create_dir_all(out).map_err(|e| e.to_string())?; let log = fs::OpenOptions::new().create(true).append(true).open(out.join("log.jsonl")).map_err(|e| e.to_string())?;
        let (mut keys, mut right) = (vec![], vec![]); for (i, m) in past.iter().enumerate() { for (k, r) in &m.1 { keys.push((i, k.clone())); right.push(pennies(r)) } }
        let mut w = World { dir, goal, show, past, ask, log: Mutex::new(log), began: Instant::now(), limit, keys, start: vec![], right, does: Mutex::new(HashMap::new()), strict: false, broken: Mutex::new(None) }; w.start = w.balances(&[])?; Ok(w)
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
    /// How each balance is shown: something about its month, and its rows.
    fn shown(&self, lines: &[&str]) -> Res<Vec<(String, Vec<String>)>> {
        let p = parse(&format!("{}{}", join(&self.goal, lines)?, self.show))?; let mut out = vec![];
        for (d, right) in &self.past {
            let mut r = Run::new(d, &json!({}))?; r.run(&p)?; let col = r.totals.first().map(|t| t.2.clone()).unwrap_or_default(); let about = r.scopes[0].vars.get("about").map(|v| v.show()).unwrap_or_default();
            let t = r.tables.values().find(|t| t.cols.iter().any(|c| c == "shown")).ok_or("nothing in this program says what a worker gets to see")?;
            for k in right.keys() { out.push((about.clone(), (0..t.rows.len()).filter(|i| Run::cell(t, *i, &col).is_some_and(|v| v.show() == *k)).filter_map(|i| Run::cell(t, i, "shown")).filter(|v| !matches!(v, V::Nothing)).map(|v| v.show()).collect())) }
        } Ok(out)
    }
    /// Some balances to look at: half of them the ones with the fewest rows, the rest as they come. Each worker sees others.
    fn cases(&self, lines: &[&str], now: &[i64], by: &str, n: usize, seed: u64, yes: impl Fn(usize) -> bool) -> Res<String> {
        let s = self.shown(lines)?; let mut v: Vec<usize> = (0..self.keys.len()).filter(|i| yes(*i) && !s[*i].1.is_empty()).collect(); let mut r = seed; for i in (1..v.len()).rev() { v.swap(i, (next(&mut r) % (i as u64 + 1)) as usize) }
        let mut few = v.clone(); few.sort_by_key(|i| s[*i].1.len()); few.truncate(n / 2); let rest: Vec<usize> = v.into_iter().filter(|i| !few.contains(i)).take(n - few.len()).collect();
        Ok(few.into_iter().chain(rest).map(|i| { let d = self.right[i] - now[i]; format!("{}, {}: {by} says {}, right is {} ({})\n{}", s[i].0, self.keys[i].1, cash(now[i]), cash(self.right[i]), if d == 0 { "the same".into() } else { format!("{} {}", cash(d.abs()), if d > 0 { "more" } else { "less" }) }, s[i].1.iter().map(|x| format!("  - {x}\n")).collect::<String>()) }).collect())
    }
    fn measure(&self, me: &mut Me, held: &[String], left: &[String], reply: &str) -> Res<V> {
        let end = |line: V, done: bool, says: String, s: Score| Ok(record(vec![("line", line), ("done", V::Bool(done)), ("says", V::Text(says)), ("fixed", V::Num(s.fixed as i128 * ONE)), ("spoiled", V::Num(s.spoiled as i128 * ONE))]));
        let l = match one_line(reply) { Ok(l) => l, Err(e) => { self.note(json!({"event": "measure", "who": me.who, "line": null, "error": e})); return end(V::Nothing, false, e, Score::default()) } };
        if me.tried.contains(&l) { return end(V::Text(l), true, "You gave the same line before.".into(), Score::default()) } me.tried.push(l.clone());
        let h: Vec<&str> = held.iter().map(|s| s.as_str()).collect(); let before = self.balances(&h)?; let with = [&h[..], &[l.as_str()]].concat();
        let now = match self.balances(&with) { Ok(n) => n, Err(e) => { self.note(json!({"event": "measure", "who": me.who, "line": l, "error": e})); return end(V::Nothing, false, format!("Your line does not run. The error is:\n{e}"), Score::default()) } };
        let s = self.score(&before, &now); self.note(json!({"event": "measure", "who": me.who, "line": l, "fixed": s.fixed, "wrong": s.wrong, "spoiled": s.spoiled, "fine": s.fine}));
        let mut t = format!("Your line puts right {} of the {} balances that were wrong, and spoils {} of the {} that were right. It changes {} balances.\n", s.fixed, s.wrong, s.spoiled, s.fine, before.iter().zip(&now).filter(|(a, b)| a != b).count());
        if s.fixed > 0 && s.spoiled == 0 { t += "So it has earned its place. It may still be only a part of one house rule, or a little too wide.\n" } else if self.adds(held, &l) { t += "It earns its place all the same. The program is right more often with it, and what it spoils was wrong with the starting program too. Another house rule may be behind those.\n" } else {
            let all: Vec<String> = held.iter().chain(left).cloned().collect(); let (g, n) = self.best(&all, Some(&l), 3); if n > 0 && g.len() > 1 { t += &format!("On its own it has not earned its place. But together with {} it puts right {n} and spoils none.\n", g.iter().filter(|x| **x != l).map(|x| format!("`{x}`")).collect::<Vec<_>>().join(" and ")) } else if s.fixed > 0 { t += "So it has not earned its place.\n" } }
        let seed = hash(&format!("{}{}", me.who, me.tried.len())); let a = self.cases(&with, &now, "with your line the program", 4, seed, |i| before[i] != self.right[i] && now[i] != self.right[i] && now[i] != before[i])?; if !a.is_empty() { t += &format!("\nCHANGED BY YOUR LINE, AND STILL WRONG\n{a}") }
        let a = self.cases(&with, &now, "with your line the program", 3, seed ^ 1, |i| before[i] == self.right[i] && now[i] != self.right[i])?; if !a.is_empty() { t += &format!("\nSPOILED BY YOUR LINE\n{a}") }
        let a = self.cases(&with, &now, "with your line the program", 3, seed ^ 2, |i| now[i] == before[i] && now[i] != self.right[i])?; if !a.is_empty() { t += &format!("\nNOT CHANGED BY YOUR LINE, AND WRONG\n{a}") }
        end(V::Text(l), s.wrong == s.fixed && s.spoiled == 0, t, s)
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
    fn adds(&self, held: &[String], l: &str) -> bool { let s = |v: &[String]| self.score(&self.start, &self.sum(v).iter().zip(&self.start).map(|(a, b)| a + b).collect::<Vec<_>>()); let (a, b) = (s(held), s(&[held, &[l.to_string()]].concat())); b.spoiled == 0 && b.fixed > a.fixed }
    fn off(&self) -> Vec<i64> { self.right.iter().zip(&self.start).map(|(r, s)| r - s).collect() }
    /// What these lines change together.
    fn sum(&self, lines: &[String]) -> Vec<i64> { let mut s = vec![0; self.start.len()]; for l in lines { if let Ok(d) = &*self.does(l) { for (a, b) in s.iter_mut().zip(d) { *a += b } } } s }
    /// The lines that run and change something. Of those that change the same, the first one.
    fn different(&self, lines: &[String]) -> Vec<(String, Vec<i64>)> { let mut v: Vec<(String, Vec<i64>)> = vec![]; for l in lines { if let Ok(d) = &*self.does(l) { if d.iter().any(|x| *x != 0) && !v.iter().any(|x| x.1 == *d) { v.push((l.clone(), d.clone())) } } } v }
    fn prove(&self, left: &[String]) -> Res<Vec<String>> {
        let (g, n) = self.best(left, None, if left.len() > 40 { 4 } else { 5 }); let (g, n) = self.more(g, n, left); let h: Vec<&str> = g.iter().map(|s| s.as_str()).collect(); let s = self.score(&self.start, &self.balances(&h)?);
        // The sum is checked by running them together. If they do not add up, they are taken in one at a time.
        let g = if s.spoiled == 0 && s.fixed == n { g } else { gather(&self.goal, &[], left, &self.past)?.0 }; self.note(json!({"event": "prove", "left": left.len(), "held": g, "fixed": s.fixed, "wrong": s.wrong, "spoiled": s.spoiled, "seconds": self.began.elapsed().as_secs_f64()})); Ok(g)
    }
}
/// Where the `}}` is that belongs to a `{{` just before this. There can be others in between.
fn close(s: &str) -> Option<usize> { let (mut i, mut deep) = (0, 0); while i < s.len() { let x = s.get(i..).unwrap_or(""); if x.starts_with("{{") { deep += 1; i += 2 } else if x.starts_with("}}") { if deep == 0 { return Some(i) } deep -= 1; i += 2 } else { i += 1 } } None }
/// Puts values into a text, wherever it says {{...}}.
fn fill(r: &mut Run, s: &str) -> Res<String> {
    let mut out = String::new(); let mut s = s; while let Some((a, b)) = s.split_once("{{") { let k = close(b).ok_or("a `}}` is missing in this text")?; let (e, c) = (&b[..k], &b[k + 2..]); let mut p = P { t: lex(e)?, i: 0, n: 0 }; let x = p.expr()?; if *p.peek() != T::End { return Err(format!("`{e}` is not one value")) } out += a; out += &r.eval(&x)?.show(); s = c } Ok(out + s)
}
pub fn call(r: &mut Run, f: &str, v: Vec<V>) -> Res<V> {
    let at = |i: usize| v.get(i).ok_or(format!("`{f}` needs {} value(s)", i + 1)); let num = |i: usize| match at(i)? { V::Num(n) => Ok((n / ONE) as usize), x => Err(format!("`{f}` needs a number, and {} is {}", x.show(), x.kind())) };
    match f { "cash" => return Ok(match at(0)? { V::Num(n) => V::Text(money(*n)), V::List(l) => V::List(l.iter().map(|x| if let V::Num(n) = x { V::Text(money(*n)) } else { x.clone() }).collect()), x => x.clone() }), "fill" => return Ok(V::Text(fill(r, &at(0)?.show())?)), "each_line" => return Ok(V::Text(texts(at(0)?).iter().map(|x| format!("- {}\n", x.trim())).collect())), _ => {} }
    let w = r.me.as_ref().ok_or(format!("there is no `{f}` here"))?.world.clone();
    Ok(match f {
        "text" => { let n = at(0)?.show(); if n.contains('/') || n.starts_with('.') { return Err("a text stands beside the program".into()) } let s = fs::read_to_string(w.dir.join(&n)).map_err(|e| format!("{n}: {e}"))?; V::Text(fill(r, &s)?) }
        "ask" => {
            let q = at(0)?.show(); let me = r.me.as_mut().unwrap(); if w.began.elapsed().as_secs_f64() > w.limit { return Err("out of time".into()) } me.talk.push(json!({"role": "user", "content": q}));
            let a = (w.ask)(&me.who, &json!(me.talk)); let n = me.talk.len(); match a { Ok(a) => { w.note(json!({"event": "ask", "who": me.who, "n": n, "asked": q, "said": a.text, "tokens": a.tokens, "seconds": a.seconds})); me.talk.push(json!({"role": "assistant", "content": if a.text.trim().is_empty() { "(nothing)" } else { &a.text }})); V::Text(a.text) } Err(e) => { w.note(json!({"event": "ask", "who": me.who, "n": n, "error": e})); if w.strict { *w.broken.lock().unwrap() = Some(e.clone()) } return Err(e) } }
        }
        "measure" => { let (h, l, s) = (texts(at(0)?), texts(at(1)?), at(2)?.show()); w.measure(r.me.as_mut().unwrap(), &h, &l, &s)? }
        "runs" => { let l = block(&at(0)?.show()).unwrap_or_default(); let h: Vec<&str> = l.iter().map(|s| s.as_str()).collect(); let e = if l.is_empty() { Some("There is no code block with rules in your answer.".to_string()) } else { w.balances(&h).err() }; record(vec![("lines", list(l)), ("done", V::Bool(e.is_none())), ("says", V::Text(e.unwrap_or_default()))]) }
        "prove" => list(w.prove(&texts(at(0)?))?), "program" => { let h = texts(at(0)?); V::Text(join(&w.goal, &h.iter().map(|s| s.as_str()).collect::<Vec<_>>())?) }
        // Are all past balances right with these lines?
        "solved" => { let h = texts(at(0)?); V::Bool(w.balances(&h.iter().map(|s| s.as_str()).collect::<Vec<_>>())? == w.right) }
        "wrong" | "fine" => { let h = texts(at(0)?); let h: Vec<&str> = h.iter().map(|s| s.as_str()).collect(); let now = w.balances(&h)?; V::Text(w.cases(&h, &now, "the program", num(1)?, hash(&format!("{}{f}", r.me.as_ref().unwrap().who)), |i| (now[i] == w.right[i]) == (f == "fine"))?) }
        // What others left behind that is not held: the ones that put the most right, with what they do on their own.
        "aside" => { let (h, l) = (texts(at(0)?), texts(at(1)?)); let mut v: Vec<(Score, String)> = vec![]; for x in l.iter().filter(|x| !h.contains(x)) { if let Ok(d) = &*w.does(x) { let s = w.score(&w.start, &w.start.iter().zip(d).map(|(a, b)| a + b).collect::<Vec<_>>()); if s.fixed > s.spoiled { v.push((s, x.clone())) } } } v.sort_by_key(|x| x.0.spoiled as i64 - x.0.fixed as i64); V::Text(v.iter().take(num(2)?).map(|(s, x)| format!("- `{x}` puts right {}, spoils {}\n", s.fixed, s.spoiled)).collect()) }
        "after" => { let (s, m) = (at(0)?.show(), at(1)?.show()); s.rsplit_once(&m).map_or(V::Nothing, |x| V::Text(x.1.trim().into())) }
        _ => return Err(format!("there is no `{f}`")),
    })
}
enum W { Let(String, E), Act(A), Repeat(E, Vec<(W, usize)>), Fork(E, String, Vec<(W, usize)>), Leave(E), Stop(E), Give(E) }
fn read(p: &mut P, top: bool) -> Res<Vec<(W, usize)>> {
    let mut out = vec![];
    loop {
        while p.eat(";") {} if *p.peek() == T::End { return if top { Ok(out) } else { p.err("a `}` is missing".into()) } } if !top && p.eat("}") { return Ok(out) } let l = p.line();
        out.push((if p.eat("let") { let n = p.name("a name")?; p.want("=")?; W::Let(n, p.expr()?) } else if p.eat("repeat") { let n = p.or()?; p.want("{")?; W::Repeat(n, read(p, false)?) }
            else if p.eat("fork") { let n = p.or()?; p.want("into")?; let to = p.name("the name of a list")?; p.want("{")?; W::Fork(n, to, read(p, false)?) }
            else if p.eat("leave") { W::Leave(p.expr()?) } else if p.eat("stop") { p.want("when")?; W::Stop(p.or()?) } else if p.eat("give") { W::Give(p.expr()?) } else { W::Act(p.act()?) }, l))
    }
}
fn blank(vars: HashMap<String, V>, me: Me) -> Run { Run { tables: HashMap::new(), files: HashMap::new(), scopes: vec![Scope { vars, row: None, noun: String::new(), filter: false }], totals: vec![], fired: vec![], money: vec![], steps: 0, me: Some(me) } }
/// Says whether the nearest `repeat` is to stop.
fn go(r: &mut Run, b: &[(W, usize)], left: &mut Vec<V>, out: &mut Option<V>) -> Res<bool> {
    for (w, line) in b {
        let z = (|| -> Res<bool> { match w {
            W::Let(n, e) => { let v = r.eval(e)?; r.scopes.last_mut().unwrap().vars.insert(n.clone(), v); } W::Act(a) => { r.act(a)?; } W::Leave(e) => left.push(r.eval(e)?), W::Stop(e) => return r.truth(e), W::Give(e) => *out = Some(r.eval(e)?),
            W::Repeat(n, b) => for _ in 0..r.num(n)? / ONE { r.scopes.push(Scope { vars: HashMap::new(), row: None, noun: String::new(), filter: false }); let z = go(r, b, left, out); r.scopes.pop(); if z? { break } },
            W::Fork(n, to, b) => {
                let n = (r.num(n)? / ONE) as usize; let V::List(mut had) = r.find(to)? else { return Err(format!("`{to}` is not a list. Make it first with: let {to} = []")) }; let mut vars = HashMap::new(); for s in &r.scopes { vars.extend(s.vars.clone()) } let me = r.me.as_mut().unwrap(); me.forks += 1; let (world, who) = (me.world.clone(), format!("{}g{}", me.who, me.forks));
                let all: Vec<(Vec<V>, Res<bool>)> = std::thread::scope(|s| { let h: Vec<_> = (1..=n).map(|k| { let (mut vars, world, who) = (vars.clone(), world.clone(), format!("{who}w{k}")); vars.insert("worker".into(), V::Num(k as i128 * ONE)); s.spawn(move || { let mut r = blank(vars, Me { world, who, forks: 0, talk: vec![], tried: vec![] }); let mut left = vec![]; let z = go(&mut r, b, &mut left, &mut None); (left, z) }) }).collect(); h.into_iter().map(|h| h.join().unwrap_or((vec![], Err("a worker broke down".into())))).collect() });
                if let Some(e) = world.broken.lock().unwrap().clone() { return Err(format!("nobody answers: {e}")) }
                // A worker that fails loses nothing it left before, and stops nobody else.
                for (k, (l, z)) in all.into_iter().enumerate() { if let Err(e) = z { world.note(json!({"event": "failed", "who": format!("{who}w{}", k + 1), "error": e})) } for v in l { if !matches!(v, V::Nothing) && !had.iter().any(|x| x.show() == v.show()) { had.push(v) } } }
                let s = r.scopes.iter_mut().rev().find(|s| s.vars.contains_key(to)).unwrap(); s.vars.insert(to.clone(), V::List(had));
            }
        } Ok(false) })().map_err(|e| if e.starts_with("line ") { e } else { format!("line {line}: {e}") })?; if z { return Ok(true) }
    } Ok(false)
}
/// Runs a program, and says what it gives.
pub fn run(world: Arc<World>, program: &str) -> Res<Vec<String>> {
    let b = read(&mut P { t: lex(program)?, i: 0, n: 0 }, true)?; let mut r = blank(HashMap::new(), Me { world: world.clone(), who: String::new(), forks: 0, talk: vec![], tried: vec![] }); let mut out = None; go(&mut r, &b, &mut vec![], &mut out)?;
    let v = texts(&out.ok_or("nothing was given back. End with `give` and a name")?); world.note(json!({"event": "give", "lines": v, "seconds": world.began.elapsed().as_secs_f64()})); Ok(v)
}
/// What a recording says was answered, to run the same thing again without asking anyone.
pub fn recorded(log: &str) -> Asker {
    let m: BTreeMap<(String, u64), Said> = log.lines().filter_map(|l| serde_json::from_str::<Value>(l).ok()).filter(|e| e["event"] == "ask" && e["said"].is_string()).map(|e| ((e["who"].as_str().unwrap_or("").into(), e["n"].as_u64().unwrap_or(0)), Said { text: e["said"].as_str().unwrap().into(), tokens: e["tokens"].as_u64().unwrap_or(0), seconds: e["seconds"].as_f64().unwrap_or(0.0) })).collect();
    Box::new(move |who, talk| m.get(&(who.to_string(), talk.as_array().map_or(0, |t| t.len() as u64))).map(|s| Said { text: s.text.clone(), tokens: s.tokens, seconds: s.seconds }).ok_or("the recording has no answer here".into()))
}
/// Keeps every answer in a file, and asks nobody twice. The same command run again carries on where it was.
pub fn kept(file: &Path, ask: Asker) -> Res<Asker> {
    let old = recorded(&fs::read_to_string(file).unwrap_or_default()); let f = Mutex::new(fs::OpenOptions::new().create(true).append(true).open(file).map_err(|e| format!("{}: {e}", file.display()))?);
    Ok(Box::new(move |who, talk| { if let Ok(s) = old(who, talk) { return Ok(s) } let s = ask(who, talk)?; let l = json!({"event": "ask", "who": who, "n": talk.as_array().map_or(0, |t| t.len()), "said": s.text, "tokens": s.tokens, "seconds": s.seconds}).to_string() + "\n"; f.lock().unwrap().write_all(l.as_bytes()).map_err(|e| e.to_string())?; Ok(s) }))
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
    #[test] fn only_a_swarm_can_ask() { let d = world(Box::new(|_, _| Err("no".into()))).1; let e = |l: &str| Run::new(&d.join("00"), &json!({})).unwrap().run(&parse(&join(GOAL, &[l]).unwrap()).unwrap()).unwrap_err(); assert!(e("rule x at row: w += ask(\"how much?\")").contains("there is no `ask` here")); assert!(e("rule x at row: w += text(\"01.csv\")").contains("there is no `text` here")); }
}
