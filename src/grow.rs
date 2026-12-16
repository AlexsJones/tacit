//! Generations: run, learn from the recordings, attack the checks, propose, predict, measure, keep or drop.
//! Proposals only ever see the learning incidents. Whether an edit is kept is decided on the confirming ones.
use crate::{evolve::*, model::{hash, Model}, run::*, syntax::*};
use serde_json::{json, Value};
use std::{collections::{BTreeMap, BTreeSet}, path::{Path, PathBuf}};

pub struct Lab { pub goals: Vec<Goal>, pub cases: PathBuf, pub want: PathBuf, pub out: PathBuf, pub url: String, pub learn: Vec<String>, pub confirm: Vec<String>, pub generations: usize, /** edits from someone else; they face the same gate */ pub suggest: Vec<Value> }
#[derive(Clone, Default, Debug)]
struct Tally { right: u64, wrong: u64, refused: u64, turns: u64, settled: u64 }
#[derive(Clone, Default, Debug)]
pub struct Score { n: u64, all: Tally, prompt: u64, by: BTreeMap<String, Tally>, /** (case, belief) -> answers a model gave */ said: BTreeMap<(String, String), BTreeSet<String>> }
impl Score {
    fn json(&self) -> Value { json!({"incidents": self.n, "right": self.all.right, "wrong": self.all.wrong, "refused": self.all.refused, "settled": self.all.settled, "calls_per_run": per(self.all.turns, self.n), "tokens_per_run": per(self.prompt, self.n)}) }
    /// Fewer wrong answers first, then more right ones, then less to read.
    fn key(&self) -> (u64, i64, u64) { (self.all.wrong, -(self.all.right as i64), self.prompt) }
}
fn per(a: u64, n: u64) -> f64 { (a as f64 / n.max(1) as f64 * 10.0).round() / 10.0 }
impl std::fmt::Display for Score { fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result { write!(f, "{} right, {} wrong, {} refused, {} model calls and {} tokens per run", self.all.right, self.all.wrong, self.all.refused, per(self.all.turns, self.n), per(self.prompt, self.n).round()) } }

pub fn id(text: &str) -> String { hash(&json!(text)) }
pub fn put(path: &Path, text: &str) -> Result<(), String> { let t = path.with_extension("tmp"); std::fs::write(&t, text).and_then(|_| std::fs::rename(&t, path)).map_err(|e| format!("{}: {e}", path.display())) }
fn read(p: &Path) -> Result<String, String> { std::fs::read_to_string(p).map_err(|e| format!("{}: {e}", p.display())) }
pub fn lineage(dir: &Path) -> Vec<Value> { read_log(&dir.join("lineage.jsonl").to_string_lossy()).unwrap_or_default() }

impl Lab {
    /// Every program that ever ran is kept, named by its contents, so every recording can be replayed.
    fn save(&self, text: &str) -> Result<PathBuf, String> {
        let f = self.out.join("programs").join(format!("{}.tac", id(text)));
        if !f.exists() { put(&f, text)? }
        Ok(f)
    }
    /// Run on these incidents and let the goals judge. A finished recording is never run twice, so a crash costs one run.
    fn live(&self, text: &str, cases: &[String]) -> Result<Score, String> {
        let f = self.save(text)?;
        let name = f.to_string_lossy().into_owned();
        let p = parse(text)?;
        let mut s = Score::default();
        for c in cases {
            let log = self.out.join("runs").join(format!("{}-{c}.jsonl", id(text)));
            let l = log.to_string_lossy().into_owned();
            if !read_log(&l).is_ok_and(|v| v.last().is_some_and(|e| e["event"] == "end")) {
                let (ev, _, res) = record(&name, &p, Model::Live { url: self.url.clone(), seed: 1, temp: 0.0 }, Policy::Cards, Value::Null, self.cases.join(c), Extra::default())?;
                if let Err(e) = &res { if e.starts_with("model call failed") { return Err(format!("{e}\nnothing is lost: run the same command again to continue")) } }
                put(&log, &lines(&ev))?;
            }
            let j = judge(&p, &self.goals, &self.want, &l)?;
            let u = |v: &Value| v.as_u64().unwrap_or(0);
            s.n += 1; s.prompt += u(&j["prompt"]);
            for d in j["detail"].as_array().into_iter().flatten() {
                let b = d["belief"].as_str().unwrap_or("").to_string();
                for t in [&mut s.all, s.by.entry(b).or_default()] {
                    match d["verdict"].as_str() { Some("right") => t.right += 1, Some("WRONG") => t.wrong += 1, _ => t.refused += 1 }
                    t.turns += u(&d["turns"]); t.settled += (d["settled"] == true) as u64;
                }
            }
            for e in read_log(&l)?.iter().filter(|e| e["event"] == "commit") {
                let v = e["value"].as_str().unwrap_or("");
                if !v.ends_with('…') { s.said.entry((c.clone(), e["name"].as_str().unwrap_or("").into())).or_default().insert(v.into()); }
            }
        }
        Ok(s)
    }
    fn arenas<'a>(&self, p: &'a Program, b: &str, cases: &[String], said: &Score) -> Result<Vec<Arena<'a>>, String> {
        cases.iter().map(|c| arena(p, &self.goals, &self.cases, &self.want, c, b, &said.said.get(&(c.clone(), b.into())).map_or(vec![], |s| s.iter().cloned().collect::<Vec<_>>()))).collect()
    }
}
fn holes(a: &[Arena]) -> u64 { a.iter().map(|a| a.holes.len() as u64).sum() }
fn strict(a: &[Arena]) -> usize { a.iter().map(|a| a.strict).sum() }

/// Shapes that fit every answer seen: "d-1041", "d-77" -> "d-#".
fn shapes(answers: &[String]) -> Vec<String> {
    let Some(a) = answers.first() else { return vec![] };
    let mut n = a.len();
    for b in answers { n = n.min(a.bytes().zip(b.bytes()).take_while(|(x, y)| x == y).count()) }
    while !a.is_char_boundary(n) { n -= 1 }
    // Cut back to a separator, so a shared first letter or digit is not mistaken for a rule.
    let head = a[..n].rfind(['-', '_', '.', ':', '/']).map_or("", |i| &a[..i + 1]);
    ["#", "*"].iter().flat_map(|k| [format!("{head}{k}"), k.to_string()]).filter(|s| answers.iter().all(|x| like(x, s))).collect::<BTreeSet<_>>().into_iter().collect()
}
/// Every check of a few small shapes, built from words common to all learning incidents.
fn ideas(p: &Program, b: &str, ar: &[Arena]) -> Vec<String> {
    let earlier: Vec<String> = p.agents[0].body.iter().take_while(|s| !matches!(&s.kind, Kind::Let { name, .. } if name == b)).filter_map(|s| match &s.kind { Kind::Commit { name, .. } => Some(name.clone()), _ => None }).collect();
    let answers: Vec<String> = ar.iter().map(|a| a.truth.to_string()).collect();
    let known: BTreeSet<String> = ar.iter().flat_map(|a| earlier.iter().filter_map(|e| a.rt.get(e).map(|c| c.val.to_string())).chain([a.truth.to_string()])).flat_map(|s| s.split(|c: char| !c.is_alphabetic()).map(String::from).collect::<Vec<_>>()).collect();
    let mut out: Vec<String> = shapes(&answers).iter().map(|s| format!("like({b}, {s:?})")).collect();
    let values: Vec<String> = ar[0].rt.cells.iter().filter(|c| c.label == Label::Public && c.name.contains('.') && c.val.to_string().lines().count() > 1).map(|c| c.name.clone()).collect();
    for v in values {
        out.push(format!("mentions({v}, {b})"));
        let sets = ar.iter().map(|a| a.rt.get(&v).map_or(String::new(), |c| c.val.to_string()).split(|c: char| !(c.is_alphabetic() || c == '_')).filter(|w| w.len() >= 3).map(String::from).collect::<BTreeSet<_>>());
        let common: Vec<String> = sets.reduce(|a, b| a.intersection(&b).cloned().collect()).unwrap_or_default().into_iter().filter(|w| !known.contains(w)).collect();
        let mut pats: Vec<String> = common.iter().map(|w| format!("{w:?}")).chain(earlier.iter().cloned()).collect();
        for e in &earlier { for w in &common { pats.push(format!("\"{{{e}}}.{w}\"")) } }
        for p in pats { for w in ["", "first", "last"] { out.push(if w.is_empty() { format!("mentions(grep({v}, {p}), {b})") } else { format!("mentions({w}(grep({v}, {p})), {b})") }) } }
    }
    out
}

struct Proposal { edit: Value, because: String, predicted: Value, says: String }

impl Lab {
    /// What to try for one belief, best first, from the learning incidents alone.
    fn propose(&self, text: &str, b: &str, seen: &Score, tried: &mut u64) -> Result<Vec<Proposal>, String> {
        let p = parse(text)?;
        let (mut out, t) = (vec![], seen.by.get(b).cloned().unwrap_or_default());
        let n = self.learn.len() as u64;
        let history = [(t.right, format!("{} of {n} right", t.right)), (t.wrong, format!("{} of {n} wrong", t.wrong)), (t.refused, format!("{} of {n} refused", t.refused))].into_iter().filter(|x| x.0 > 0).map(|x| x.1).collect::<Vec<_>>().join(", ");
        let mut ar = self.arenas(&p, b, &self.learn, seen)?;
        let before = holes(&ar);
        if before > 0 {
            let old = checks_of(&p, b);
            let mut best: Vec<(u64, usize, String, &str)> = vec![];
            for c in ideas(&p, b, &ar) {
                *tried += 1;
                let k = parse_check(&c)?;
                for op in ["replace_checks", "add_check"] {
                    // Replacing a check may reopen holes it closed, so try it against every wrong answer again.
                    let (mut left, mut ok) = (0, true);
                    for a in &mut ar {
                        let truth = [a.truth.to_string()];
                        if a.passing(&[&k.expr], &truth)?.is_empty() { ok = false; break }
                        let from = if op == "add_check" { a.holes.clone() } else { a.wrong.clone() };
                        left += a.passing(&[&k.expr], &from)?.len() as u64;
                        if left >= before { ok = false; break }
                    }
                    if ok { best.push((left, c.len() + if op == "add_check" { old.len() * 20 } else { 0 }, c.clone(), op)) }
                }
            }
            best.sort();
            for (left, _, c, op) in best.into_iter().take(3) {
                out.push(Proposal { says: format!("{} `{c}`", if op == "add_check" { "also require" } else { "require" }), edit: json!({"op": op, "belief": b, "check": c}),
                    because: format!("{} wrong words pass its checks; {history}", num(&json!(per(before, n)))), predicted: json!({"wrong_answers_that_pass_per_incident": per(left, n)}) });
            }
        }
        if !out.is_empty() { return Ok(out) }
        let settled = p.agents[0].body.iter().any(|s| matches!(&s.kind, Kind::Let { name, expr: Expr::Settle(..), .. } if name == b));
        if t.settled < n && (t.wrong + t.refused > 0 || t.turns > n) && !text.contains(&format!("{b}_source")) {
            out.push(Proposal { says: "put the text its checks point to in the question".into(), edit: json!({"op": "explain", "belief": b}), because: format!("{history}, {} model calls", t.turns), predicted: Value::Null });
        }
        let sure = ar.iter().filter(|a| a.holes.is_empty()).count() as u64;
        if !settled && sure * 2 >= n { out.push(Proposal { says: "answer with code, ask only if that fails".into(), edit: json!({"op": "settle", "belief": b}), because: format!("only the right answer passes, {sure} of {n}; {} model calls", t.turns), predicted: Value::Null }) }
        Ok(out)
    }

    /// What the search would try next, without running anything.
    pub fn preview(&self, file: &str) -> Result<(), String> {
        let text = read(Path::new(file))?;
        for b in beliefs(&parse(&text)?) {
            let mut n = 0;
            let q = self.propose(&text, &b, &Score::default(), &mut n)?;
            println!("{b}: {n} checks considered");
            for q in q { println!("  {}   predicted {}", q.says, q.predicted) }
        }
        Ok(())
    }
    pub fn grow(&self, file: &str) -> Result<(), String> {
        for d in ["programs", "runs"] { std::fs::create_dir_all(self.out.join(d)).map_err(|e| e.to_string())? }
        if lineage(&self.out).iter().any(|e| !e["undo"].is_null()) { return Err(format!("{} has undone edits; use a new --out so that decision is kept", self.out.display())) }
        let mut cur = read(Path::new(file))?;
        let mut line: Vec<Value> = vec![];
        let write = |l: &[Value], cur: &str| put(&self.out.join("lineage.jsonl"), &lines(l)).and_then(|_| put(&self.out.join("current.tac"), cur));
        let (mut lo, mut hi) = (self.live(&cur, &self.learn)?, self.live(&cur, &self.confirm)?);
        line.push(json!({"generation": 0, "program": id(&cur), "from": file, "learn": lo.json(), "confirm": hi.json()}));
        write(&line, &cur)?;
        println!("generation 0  {hi}");
        let mut kept = 0;
        for g in 1..=self.generations {
            let mut order = beliefs(&parse(&cur)?);
            order.sort_by_key(|b| { let t = &lo.by[b]; (std::cmp::Reverse(t.wrong), std::cmp::Reverse(t.refused), std::cmp::Reverse(t.turns)) });
            let start = kept;
            for b in order {
                let mut tried = 0;
                let mut list = vec![];
                for e in self.suggest.iter().filter(|e| g == 1 && e["belief"] == json!(b)) {
                    let predicted = match mutate(&parse(&cur)?, e) { Ok(t) if e["check"].is_string() => self.arenas(&parse(&t)?, &b, &self.learn, &lo).map_or(Value::Null, |a| json!({"wrong_answers_that_pass_per_incident": per(holes(&a), self.learn.len() as u64)})), _ => Value::Null };
                    list.push(Proposal { says: format!("suggested: {}", e["check"].as_str().or(e["text"].as_str()).or(e["op"].as_str()).unwrap_or("?")), because: e["because"].as_str().unwrap_or("suggested from outside").into(), edit: e.clone(), predicted });
                }
                list.extend(self.propose(&cur, &b, &lo, &mut tried)?);
                for q in list {
                    let mut e = json!({"generation": g, "belief": b, "change": q.says, "edit": q.edit, "because": q.because, "predicted": q.predicted, "considered": tried, "before": id(&cur), "kept": false});
                    let (next, verdict) = match mutate(&parse(&cur)?, &q.edit) {
                        Err(x) => (None, format!("the compiler refused it: {x}")),
                        Ok(text) => self.trial(&cur, &text, &b, &q, &hi, &mut e)?,
                    };
                    e["verdict"] = json!(verdict);
                    println!("  {b}: {}  {}\n      {verdict}", q.says, if next.is_some() { "KEPT" } else { "dropped" });
                    if let Some((text, l, h)) = next {
                        kept += 1;
                        e["kept"] = json!(true); e["id"] = json!(kept); e["after"] = json!(id(&text));
                        line.push(e);
                        // What models said under earlier programs is still ammunition against the new checks.
                        let keep = |mut n: Score, o: &Score| { for (k, v) in &o.said { n.said.entry(k.clone()).or_default().extend(v.clone()) } n };
                        (cur, lo, hi) = (text, keep(l, &lo), keep(h, &hi));
                        write(&line, &cur)?;
                        break;
                    }
                    line.push(e);
                    write(&line, &cur)?;
                }
            }
            line.push(json!({"generation": g, "program": id(&cur), "kept": kept - start, "learn": lo.json(), "confirm": hi.json()}));
            write(&line, &cur)?;
            println!("generation {g}  {hi}");
            if kept == start { println!("nothing left that helps"); break }
        }
        put(&self.out.join("report.md"), &report(&self.out)?)
    }
    /// Predict on the learning incidents, then measure on the confirming ones. Only the measurement counts.
    #[allow(clippy::type_complexity)]
    fn trial(&self, old: &str, new: &str, b: &str, q: &Proposal, hi: &Score, e: &mut Value) -> Result<(Option<(String, Score, Score)>, String), String> {
        let (p0, p1) = (parse(old)?, parse(new)?);
        let check = q.edit["check"].is_string();
        let n = self.confirm.len() as u64;
        if check {
            let a = self.arenas(&p0, b, &self.confirm, hi)?;
            let z = match self.arenas(&p1, b, &self.confirm, hi) { Ok(z) => z, Err(x) => return Ok((None, format!("it fails when run: {x}"))) };
            e["measured"] = json!({"wrong_answers_that_pass_per_incident": per(holes(&z), n), "was": per(holes(&a), n), "right_answers_refused": strict(&z)});
            if strict(&z) > 0 { return Ok((None, format!("refuses the right answer in {} of {n} confirming incidents", strict(&z)))) }
            if holes(&z) >= holes(&a) { return Ok((None, "closes nothing on the confirming incidents".into())) }
        }
        let l = self.live(new, &self.learn)?;
        if !check { e["predicted"] = l.json() }
        let h = self.live(new, &self.confirm)?;
        e["live_before"] = hi.json(); e["live_after"] = h.json();
        if !check { e["measured"] = h.json() }
        let (x, y) = (&hi.all, &h.all);
        let (ok, what) = match q.edit["op"].as_str() {
            Some("settle") => (y.wrong <= x.wrong && y.right >= x.right && y.turns < x.turns, "model calls per run"),
            Some("explain" | "set_question" | "add_value") => (h.key() < hi.key(), "answers"),
            _ => (y.wrong <= x.wrong, "wrong answers that pass"),
        };
        let story = format!("{what}: predicted {}, measured {}; live {} -> {}", brief(&e["predicted"]), brief(&e["measured"]), hi, h);
        Ok((if ok { Some((new.into(), l, h)) } else { None }, story))
    }
}
fn brief(v: &Value) -> String {
    if v["wrong_answers_that_pass_per_incident"].is_number() { return format!("{} wrong words pass", num(&v["wrong_answers_that_pass_per_incident"])) }
    let n = |k: &str| v[k].as_f64().unwrap_or(0.0);
    format!("{:.0}% right, {}{} calls", n("right") / (n("right") + n("wrong") + n("refused")).max(1.0) * 100.0, if v["wrong"] == 0 { String::new() } else { format!("{} wrong, ", v["wrong"]) }, num(&v["calls_per_run"]))
}

/// Put back the program exactly as it was before the last kept edit.
pub fn undo(dir: &Path) -> Result<String, String> {
    let l = lineage(dir);
    let gone: Vec<&Value> = l.iter().filter(|e| !e["undo"].is_null()).map(|e| &e["undo"]).collect();
    let e = l.iter().rev().find(|e| e["kept"] == true && !gone.contains(&&e["id"])).ok_or("nothing left to undo")?;
    let now = read(&dir.join("current.tac"))?;
    if json!(id(&now)) != e["after"] { return Err("current.tac is not the program this lineage produced; not touching it".into()) }
    let h = e["before"].as_str().unwrap_or("");
    let was = read(&dir.join("programs").join(format!("{h}.tac")))?;
    if id(&was) != h { return Err(format!("programs/{h}.tac has been changed; not restoring it")) }
    put(&dir.join("current.tac"), &was)?;
    let mut l2 = l.clone();
    l2.push(json!({"undo": e["id"], "program": h}));
    put(&dir.join("lineage.jsonl"), &lines(&l2))?;
    Ok(format!("undid edit {}: {} on `{}`; {} is now {h}", e["id"], e["change"].as_str().unwrap_or(""), e["belief"].as_str().unwrap_or(""), dir.join("current.tac").display()))
}

fn num(v: &Value) -> String {
    let n = v.as_f64().unwrap_or(0.0);
    if n < 100.0 { return if n.fract() == 0.0 { format!("{n:.0}") } else { format!("{n:.2}").trim_end_matches('0').into() } }
    let d = format!("{n:.0}");
    d.chars().enumerate().flat_map(|(i, c)| if i > 0 && (d.len() - i) % 3 == 0 { vec![',', c] } else { vec![c] }).collect()
}
/// What one kept edit did on the confirming incidents, before and after.
fn worth(e: &Value) -> String {
    let (a, z) = (&e["live_before"], &e["live_after"]);
    let mut v = vec![];
    if e["measured"]["was"].is_number() { v.push(format!("wrong words {} → {}", num(&e["measured"]["was"]), num(&e["measured"]["wrong_answers_that_pass_per_incident"]))) }
    for (k, n) in [("right", "right"), ("wrong", "wrong"), ("tokens_per_run", "tokens")] { if a[k] != z[k] || (k == "right" && !e["measured"]["was"].is_number()) { v.push(format!("{n} {} → {}", num(&a[k]), num(&z[k]))) } }
    v.join(", ")
}
/// One page for a person: what changed, why, and what it was worth.
pub fn report(dir: &Path) -> Result<String, String> {
    let l = lineage(dir);
    let gone: Vec<&Value> = l.iter().filter(|e| !e["undo"].is_null()).map(|e| &e["undo"]).collect();
    let gens: Vec<&Value> = l.iter().filter(|e| !e["confirm"].is_null()).collect();
    let edits: Vec<&Value> = l.iter().filter(|e| e["kept"] == true && !e["edit"].is_null()).collect();
    let dropped: Vec<&Value> = l.iter().filter(|e| e["kept"] == false).collect();
    let (a, z) = (gens.first().ok_or("no lineage here")?, gens.last().unwrap());
    let d = dir.display();
    let mut o = format!("# What the program learned\n\nIt started as `{}` and changed itself {} times. Nobody edited it.\n\n", a["from"].as_str().unwrap_or(""), edits.len());
    if let Some(x) = read(&dir.join("exam.json")).ok().and_then(|s| serde_json::from_str::<Value>(&s).ok()) {
        o += &format!("## Final test: {} new incidents, made after the program was frozen\n\n| Program | Right | Wrong but committed | Refused | Model calls per run | Tokens per run |\n|---|---|---|---|---|---|\n", x["incidents"]);
        for r in x["programs"].as_array().into_iter().flatten() { o += &format!("| {} | {} | {} | {} | {} | {} |\n", r["name"].as_str().unwrap_or(""), r["right"], r["wrong"], r["refused"], num(&r["calls_per_run"]), num(&r["tokens_per_run"])) }
        o += "\n";
    }
    o += &format!("## Generation by generation, on the {} incidents used to confirm edits\n\n| Generation | Edits kept | Right | Wrong | Refused | Model calls per run | Tokens per run |\n|---|---|---|---|---|---|---|\n", a["confirm"]["incidents"]);
    for g in gens.iter().filter(|g| g["kept"] != 0) { let c = &g["confirm"]; o += &format!("| {} | {} | {} | {} | {} | {} | {} |\n", g["generation"], g["kept"].as_u64().unwrap_or(0), c["right"], c["wrong"], c["refused"], num(&c["calls_per_run"]), num(&c["tokens_per_run"])) }
    o += &format!("\n## Every change, why, and what it was worth\n\nPredicted on {} incidents, then measured on {} others. Wrong words and tokens are per incident.\n\n| # | Question | Change | Why | Predicted | Measured, before → after |\n|---|---|---|---|---|---|\n", a["learn"]["incidents"], a["confirm"]["incidents"]);
    for e in &edits { o += &format!("| {}{} | {} | {} | {} | {} | {} |\n", e["id"], if gone.contains(&&e["id"]) { " (undone)" } else { "" }, e["belief"].as_str().unwrap_or(""), e["change"].as_str().unwrap_or(""), e["because"].as_str().unwrap_or(""), brief(&e["predicted"]), worth(e)) }
    if dropped.is_empty() { o += "\nEvery edit it tried was kept, so this run does not show whether bad edits get dropped.\n" }
    else { o += "\nTried and dropped:\n\n"; for e in &dropped { o += &format!("- `{}`, {}: {}\n", e["belief"].as_str().unwrap_or(""), e["change"].as_str().unwrap_or(""), e["verdict"].as_str().unwrap_or("")) } }
    let text = read(&dir.join("programs").join(format!("{}.tac", z["program"].as_str().unwrap_or(""))))?;
    let p = parse(&text)?;
    let (mut code, mut asks) = (vec![], vec![]);
    for s in &p.agents[0].body {
        match &s.kind {
            Kind::Let { name, expr: Expr::Settle(b, _), .. } => if let Some(Kind::For { over: Expr::Call(_, a), .. }) = b.first().map(|s| &s.kind) { code.push(format!("**{name}** in `{}`", show_expr(&a[0]))) },
            Kind::Let { name, expr: Expr::Ask(_), .. } => asks.push(format!("**{name}**")),
            _ => {}
        }
    }
    o += "\n## How it answers now\n\n";
    if !code.is_empty() { o += &format!("Code looks for {}. Unless exactly one word there passes every check, it asks the model.\n", code.join(", ")) }
    if !asks.is_empty() { o += &format!("It always asks the model for {}.\n", asks.join(", ")) }
    o += &format!("\n## Check it yourself\n\nThe program is `{d}/current.tac`. `tacit replay {d}/runs/*.jsonl` replays every recording with no model. `tacit undo {d}` takes back the last change.\n");
    Ok(o)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn weak() -> String { std::fs::read_to_string("bench/weak.tac").unwrap() }
    fn apply(text: &str, e: Value) -> Result<String, String> { mutate(&parse(text)?, &e) }
    /// An evolution folder with a chain of real edits in it, as `grow` writes it.
    fn history(name: &str) -> (PathBuf, Vec<String>) {
        let d = std::env::temp_dir().join(format!("tacit-test-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("programs")).unwrap();
        let mut all = vec![weak()];
        for e in [json!({"op": "replace_checks", "belief": "owner", "check": "mentions(grep(i.config, \"{component}.owner\"), owner)"}), json!({"op": "explain", "belief": "owner"}), json!({"op": "settle", "belief": "owner"})] { let t = apply(all.last().unwrap(), e).unwrap(); all.push(t) }
        for t in &all { put(&d.join("programs").join(format!("{}.tac", id(t))), t).unwrap() }
        let l: Vec<Value> = (1..all.len()).map(|i| json!({"id": i, "kept": true, "belief": "owner", "change": "x", "edit": {}, "before": id(&all[i - 1]), "after": id(&all[i])})).collect();
        put(&d.join("lineage.jsonl"), &lines(&l)).unwrap();
        put(&d.join("current.tac"), all.last().unwrap()).unwrap();
        (d, all)
    }
    #[test]
    fn undo_restores_every_earlier_program_byte_for_byte() {
        let (d, all) = history("undo");
        for was in all.iter().rev().skip(1) { undo(&d).unwrap(); assert_eq!(&std::fs::read_to_string(d.join("current.tac")).unwrap(), was) }
        assert!(undo(&d).is_err());
        assert_eq!(lineage(&d).len(), 6, "history is added to, never rewritten");
    }
    #[test]
    fn undo_refuses_files_that_were_tampered_with() {
        let (d, all) = history("tamper");
        std::fs::write(d.join("programs").join(format!("{}.tac", id(&all[2]))), "agent evil").unwrap();
        assert!(undo(&d).unwrap_err().contains("has been changed"));
        std::fs::write(d.join("current.tac"), "something else").unwrap();
        assert!(undo(&d).unwrap_err().contains("not the program"));
    }
    #[test]
    fn settled_code_follows_the_checks() {
        let t = apply(&weak(), json!({"op": "add_check", "belief": "deploy", "check": "mentions(last(grep(i.deploys, component)), deploy)"})).unwrap();
        let t = apply(&t, json!({"op": "settle", "belief": "deploy"})).unwrap();
        assert!(t.contains("for word in words(last(grep(i.deploys, component))) {") && t.contains("if contains(i.deploys, word) {"));
        let t = apply(&t, json!({"op": "add_check", "belief": "deploy", "check": "like(deploy, \"d-#\")"})).unwrap();
        assert!(t.contains("if like(word, \"d-#\") {"));
        assert_eq!(show(&parse(&t).unwrap()), t, "the text view reads back as the same program");
    }
    #[test]
    fn edits_cannot_reach_goals_or_settle_without_somewhere_to_look() {
        assert!(apply(&weak(), json!({"op": "add_check", "belief": "owner", "check": "owner == want.owner"})).unwrap_err().contains("want.owner"));
        assert!(apply(&weak(), json!({"op": "settle", "belief": "owner"})).unwrap_err().contains("where to look"));
    }
    #[test]
    fn shapes_generalise_without_naming_an_answer() {
        let s = |v: &[&str]| shapes(&v.iter().map(|x| x.to_string()).collect::<Vec<_>>());
        assert_eq!(s(&["d-1041", "d-77"]), ["d-#"]);
        assert_eq!(s(&["team-jade", "team-iris"]), ["*", "team-*"]);
        assert_eq!(s(&["checkout", "cart-api"]), ["*"]);
        assert!(like("d-12", "d-#") && !like("d-12x", "d-#") && !like("d-", "d-#") && !like("12", "*"));
    }
}
