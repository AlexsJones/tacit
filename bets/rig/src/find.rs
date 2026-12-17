//! Bet 3: an agent sees only past months and finds one rule nobody told it. Then fresh agents do new months, with its line and without it.
use crate::{block, books, got, hidden::{Hidden, FIRST, SECOND, THIRD, FOURTH}, model, read, rules, shelf, tacit, want};
use serde_json::{json, Value}; use std::{collections::BTreeMap, fs, io::Write, path::{Path, PathBuf}, sync::{atomic::{AtomicUsize, Ordering}, Mutex}, time::Instant};
const TRIES: usize = 12; const FRESH: usize = 4;
/// The past months and the new ones. Each round has its own, and its own rules.
pub fn round() -> u64 { std::env::var("TRY").ok().and_then(|t| t.parse().ok()).unwrap_or(1) } fn past() -> u64 { 100 + 200 * round() } fn new() -> u64 { past() + 100 }
pub fn list() -> Vec<Hidden> { match round() { 1 => FIRST.to_vec(), 2 => SECOND.to_vec(), 3 => THIRD.to_vec(), _ => FOURTH.to_vec() } }
pub type Say = BTreeMap<String, String>;
/// FORM=2 is Tacit after the check with DeepSeek: a rule about an invoice sees the customer's other invoices, money is kept to the penny, and a line has to earn its place.
/// FORM=3 is bet 4's: rules at a waypoint do not see each other, and what they change is added up.
fn form() -> bool { matches!(std::env::var("FORM").as_deref(), Ok("2" | "3")) } fn file(a: &str, b: &str, c: &str) -> String { read(match std::env::var("FORM").as_deref() { Ok("3") => c, Ok("2") => b, _ => a }) }
pub fn start() -> String { file("03-find/start.tacit", "03-find/start-2.tacit", "04-join/start.tacit") } fn page() -> String { file("03-find/RULES.md", "03-find/RULES-2.md", "04-join/RULES.md") } fn names() -> &'static str { if form() { NAMES_2 } else { NAMES } }
const NAMES_2: &str = "The program has two waypoints.\n- `invoice`: runs for each invoice, after all of them have been worked out. There are `date`, `kind`, `currency`, `amount`, `rate`, `full` (the amount in pounds), `payments` (rows with `payments.date` and `payments.amount`), `paid` (their sum) and `left`. A rule here changes `left`, or says `skip` to leave the invoice out.\n- `customer`: runs for each customer, after all the invoices. There is `balance`. A rule here changes `balance`.\nIn both, `mine` is all of the customer's invoices, with `mine.date`, `mine.kind`, `mine.currency`, `mine.amount`, `mine.full`, `mine.paid` and `mine.left`, and there are `month_start` and `month_end`.";
/// A folder of months, what the starting program says about each, and the right balances.
pub struct Months { pub dir: PathBuf, pub books: Vec<books::Book>, pub start: Vec<Say>, pub right: Vec<Say> }
pub fn months(from: u64, r: &Hidden) -> Months { let (dir, books) = shelf(from); Months { start: books.iter().map(|b| want(b, &b.plain())).collect(), right: books.iter().map(|b| want(b, &(r.right)(b))).collect(), dir, books } }
pub fn run(code: &str, m: &Months) -> Result<Vec<Say>, String> { (0..m.books.len()).map(|i| tacit(code, &m.dir.join(format!("{i:02}"))).and_then(|v| got(&v).ok_or("it did not give back an amount for each customer".into()))).collect() }
fn pennies(s: &str) -> i64 { s.replace('.', "").parse().unwrap_or(0) }
/// Of the balances that the rule changes, how many are right now. Of the others, how many are still right.
#[derive(Default, Clone, Copy, Debug)] pub struct Score { pub fixed: usize, pub wrong: usize, pub kept: usize, pub fine: usize }
fn score(out: &[Say], m: &Months, which: impl Fn(usize) -> bool) -> Score {
    let mut s = Score::default(); for i in (0..out.len()).filter(|i| which(*i)) { for (k, r) in &m.right[i] { let ok = out[i].get(k) == Some(r); if m.start[i][k] != *r { s.wrong += 1; s.fixed += ok as usize } else { s.fine += 1; s.kept += ok as usize } } } s
}
impl Score { pub fn spoiled(&self) -> usize { self.fine - self.kept } }
/// One customer in one month, as the books show it.
fn case(m: &Months, i: usize, who: &str, says: &str, by: &str) -> String {
    let b = &m.books[i]; let right = &m.right[i][who]; let d = pennies(right) - pennies(says); let n = b.people.iter().position(|p| *p == who).unwrap();
    let mut s = format!("Month end {}, {who}: {by} says {says}, right is {right} ({})\n", books::iso(b.end), if d == 0 { "the same".into() } else { format!("{} {}", books::cash(d.abs()), if d > 0 { "more" } else { "less" }) });
    for i in b.due().filter(|i| i.who == n) { let p = b.paid(i); s += &format!("  - {} kind {}, {} {}{}, {}, left {}\n", books::iso(i.day), i.kind, i.cur, books::cash(i.amount), if i.cur == "GBP" { String::new() } else { format!(" = {} pounds", books::cash(b.pounds(i))) }, if p.is_empty() { "no payment".into() } else { format!("paid {}", p.iter().map(|p| format!("{} on {}", books::cash(p.1), books::iso(p.0))).collect::<Vec<_>>().join(" and ")) }, books::cash(b.left(i))) } s
}
/// Some cases to look at: half of them the ones with the fewest invoices, the rest as they come.
fn pick(m: &Months, n: usize, seed: u64, yes: impl Fn(usize, &str) -> bool) -> Vec<(usize, String)> {
    let mut v: Vec<(usize, String, usize)> = vec![]; for (i, b) in m.books.iter().enumerate() { for (w, p) in b.people.iter().enumerate() { let k = b.due().filter(|x| x.who == w).count(); if k > 0 && yes(i, p) { v.push((i, p.to_string(), k)) } } }
    let mut r = books::Rng(seed); for i in (1..v.len()).rev() { let j = r.to(0, i as i64) as usize; v.swap(i, j) } let few = { let mut f = v.clone(); f.sort_by_key(|x| x.2); f.truncate(n / 2); f }; let rest: Vec<_> = v.into_iter().filter(|x| !few.contains(x)).take(n - few.len()).collect(); few.into_iter().chain(rest).map(|x| (x.0, x.1)).collect()
}
const NAMES: &str = "The program has two waypoints.\n- `invoice`: runs for each invoice. There are `date`, `kind`, `currency`, `amount`, `rate`, `full` (the amount in pounds), `payments` (rows with `payments.date` and `payments.amount`), `paid` (their sum) and `left`. A rule here changes `left`, or says `skip` to leave the invoice out.\n- `customer`: runs for each customer, after all the invoices. There are `balance`, and `mine`, the customer's invoices, with `mine.date`, `mine.kind`, `mine.currency`, `mine.amount`, `mine.full`, `mine.paid` and `mine.left`. A rule here changes `balance`.\n`month_start` and `month_end` can be used in both.";
pub fn brief(m: &Months) -> String {
    let mut s = format!("{}\n\nTHE PROGRAM NOW, which works out what each customer owes at the month end\n```tacit\n{}```\n{}\n\nThe company has ONE house rule that nobody wrote down, and the program does not know it. So some of its balances are wrong. Here are past months, with the balances that turned out to be right.\n\n", page(), start(), names());
    s += "WHERE THE PROGRAM WAS WRONG\n"; for (i, p) in pick(m, 12, 1, |i, p| m.start[i][p] != m.right[i][p]) { s += &case(m, i, &p, &m.start[i][&p], "the program") }
    s += "\nWHERE IT WAS RIGHT\n"; for (i, p) in pick(m, 8, 2, |i, p| m.start[i][p] == m.right[i][p]) { s += &case(m, i, &p, &m.start[i][&p], "the program") }
    s + "\nFind the house rule, and leave it behind as one line of Tacit, for whoever does the next months. First compare: what do the wrong ones have in common that the right ones do not have? Is the difference always the same amount, or a share of something, and of what? Check your idea against several cases, in a few short lines. Then give your line in a code block, like this:\n```tacit\nrule NAME at WAYPOINT: when CONDITION ACTION\n```\nIt is tried on all the past months, and you hear how it did. You can try again."
}
/// The one rule line in a reply.
pub fn line(s: &str) -> Result<String, String> {
    let b = block(s).ok_or("There is no code block in your answer.")?; let v: Vec<&str> = b.lines().map(|l| l.trim()).filter(|l| !l.is_empty() && !l.starts_with("//")).collect();
    match v.as_slice() { [l] if l.starts_with("rule ") && l.contains(" at ") => Ok(l.to_string()), [_] => Err("It has to begin with `rule NAME at WAYPOINT:`.".into()), _ => Err(format!("It has to be one line, and there are {} in your code block.", v.len())) }
}
fn with(l: &str) -> String { format!("{}{l}\n", start()) }
pub fn heard(l: &Result<String, String>, m: &Months, k: usize) -> (String, Score) {
    let end = "\n\nThink again, in a few short lines, and give one line in a code block."; let l = match l { Ok(l) => l, Err(e) => return (format!("{e}{end}"), Score::default()) };
    let out = match run(&with(l), m) { Ok(o) => o, Err(e) => return (format!("Your line does not run. The error is:\n{e}{end}"), Score::default()) }; let s = score(&out, m, |_| true); if s.fixed == s.wrong && s.kept == s.fine { return ("right".into(), s) }
    let mut t = format!("Your line puts right {} of the {} balances that were wrong, and spoils {} of the {} that were right.\n", s.fixed, s.wrong, s.fine - s.kept, s.fine); if form() && s.fixed > 0 { t += if s.spoiled() == 0 { "It has earned its place as it is, but it is not the whole rule yet.\n" } else { "So it has not earned its place.\n" } }
    let a = pick(m, 4, 10 + k as u64, |i, p| m.start[i][p] != m.right[i][p] && out[i].get(p) != Some(&m.right[i][p])); if !a.is_empty() { t += "\nSTILL WRONG WITH YOUR LINE\n"; for (i, p) in a { t += &case(m, i, &p, out[i].get(&p).map_or("nothing", |x| x), "your line") } }
    let a = pick(m, 3, 20 + k as u64, |i, p| m.start[i][p] == m.right[i][p] && out[i].get(p) != Some(&m.right[i][p])); if !a.is_empty() { t += "\nSPOILED BY YOUR LINE\n"; for (i, p) in a { t += &case(m, i, &p, out[i].get(&p).map_or("nothing", |x| x), "your line") } } (t + end, s)
}
fn pool(n: usize, f: impl Fn(usize) + Sync) { let next = AtomicUsize::new(0); std::thread::scope(|s| for _ in 0..if crate::paid::on() { 40 } else { 4 } { s.spawn(|| loop { let i = next.fetch_add(1, Ordering::Relaxed); if i >= n { break } f(i) }); }) }
fn note(out: &Path) -> Mutex<fs::File> { Mutex::new(fs::OpenOptions::new().create(true).append(true).open(out.join("log.jsonl")).unwrap()) }
/// Each finder works alone, and leaves behind the line that did best on the past months.
pub fn find(rules: &[Hidden], out: &Path, limit: f64) {
    fs::create_dir_all(out).unwrap(); let t = Instant::now(); let log = note(out);
    pool(rules.len(), |i| {
        let r = &rules[i]; let f = out.join(format!("{}-found.json", r.id)); if f.exists() { return } let m = months(past(), r); let mut talk = vec![json!({"role": "user", "content": brief(&m)})]; let mut best: (i64, String) = (0, String::new());
        for k in 1..=TRIES {
            if t.elapsed().as_secs_f64() > limit { eprintln!("{}: out of time before try {k}", r.id); break } let (s, n, sec) = match model(&json!(talk), (i * 100 + k) as u64, 0.7, 3000) { Ok(x) => x, Err(e) => { eprintln!("{}: {e}", r.id); break } };
            let l = if n >= 3000 && block(&s).is_none() { Err("Your answer was cut off, because it was too long, and there was no line in it yet. Keep your thinking much shorter.".into()) } else { line(&s) }; let (say, sc) = heard(&l, &m, k); let v = sc.fixed as i64 - (sc.fine - sc.kept) as i64; if let Ok(l) = &l { if sc.wrong > 0 && v > best.0 && (!form() || sc.spoiled() == 0) { best = (v, l.clone()) } }
            writeln!(log.lock().unwrap(), "{}", json!({"rule": r.id, "try": k, "tokens": n, "seconds": sec, "line": l.clone().unwrap_or_else(|e| format!("({e})")), "fixed": sc.fixed, "wrong": sc.wrong, "spoiled": sc.fine - sc.kept, "ran": sc.wrong > 0})).unwrap();
            talk.push(json!({"role": "assistant", "content": s})); if say == "right" { break } talk.push(json!({"role": "user", "content": say}));
        }
        fs::write(&f, serde_json::to_string_pretty(&json!({"rule": r.id, "line": best.1, "talk": talk})).unwrap()).unwrap()
    }); println!("finding: {:.0} seconds", t.elapsed().as_secs_f64())
}
/// A fresh agent's job. Tacit has joined what was left behind, so there is nothing to type out again.
fn job(l: &str) -> String { format!("{}\n\nTHIS MONTH'S PROGRAM\n```tacit\n{}```\n{}\n\nThe company also has house rules. The ones that earlier agents found and left behind are the lines after `give owed`{}. They are already part of the program, and may be all there is.\n\nA new month has ended, and you answer for what each customer owes. The program runs as it is, together with whatever you add. Think in a few short lines about whether anything has to be added. Then give only the rule lines to add, in one code block, each like `rule NAME at WAYPOINT: when CONDITION ACTION`. If nothing has to be added, give an empty code block.", page(), rules::join(&start(), &[l]).unwrap(), names(), if l.is_empty() { " (there are none yet)" } else { "" }) }
/// The program a fresh agent answers with: what it was given, and the lines it adds. With proof first, each of those is measured on the past months, and only what earns its place is taken in.
fn joined(l: &str, reply: &str, past: &[rules::Month]) -> Result<(String, Vec<String>), String> {
    let b = block(reply).unwrap_or_default(); let mut held: Vec<&str> = vec![l]; let mut out = vec![];
    if !form() { return Ok((rules::join(&start(), &std::iter::once(l).chain(b.lines()).collect::<Vec<_>>())?, vec![])) }
    for x in b.lines().map(|x| x.trim()).filter(|x| !x.is_empty() && !x.starts_with("//") && !held.contains(x)).collect::<Vec<_>>() { match rules::prove(&start(), &held, x, past) { Ok(p) if p.earned() => { out.push(format!("taken in: {x}")); held.push(x) } Ok(p) => out.push(format!("refused, puts right {} and spoils {}: {x}", p.fixed, p.spoiled)), Err(e) => out.push(format!("refused, {e}: {x}")) } }
    Ok((rules::join(&start(), &held)?, out))
}
pub fn over(m: &Months) -> Vec<rules::Month> { (0..m.books.len()).map(|i| (m.dir.join(format!("{i:02}")), m.right[i].clone())).collect() }
/// Fresh agents on months nobody has seen. Each writes its own program, and answers for its own quarter of the months.
pub fn fresh(list: &[Hidden], out: &Path, limit: f64) {
    let t = Instant::now(); let log = note(out); let n = list.len() * 2 * FRESH;
    pool(n, |j| {
        let (r, with, a) = (&list[j / (2 * FRESH)], j / FRESH % 2 == 0, j % FRESH); let f = out.join(format!("{}-{}-{a}.md", r.id, if with { "with" } else { "without" })); if f.exists() || t.elapsed().as_secs_f64() > limit { return }
        let l = fs::read_to_string(out.join(format!("{}-found.json", r.id))).ok().and_then(|s| serde_json::from_str::<Value>(&s).ok()).and_then(|v| v["line"].as_str().map(|s| s.to_string())).unwrap_or_default();
        match model(&json!([{"role": "user", "content": job(if with { &l } else { "" })}]), 5000 + j as u64, 0.7, 2000) { Ok((s, n, sec)) => { fs::write(&f, &s).unwrap(); writeln!(log.lock().unwrap(), "{}", json!({"rule": r.id, "fresh": a, "with": with, "tokens": n, "seconds": sec})).unwrap() } Err(e) => eprintln!("{}: {e}", r.id) }
    }); println!("fresh agents: {:.0} seconds", t.elapsed().as_secs_f64())
}
pub fn decide(list: &[Hidden], out: &Path) {
    let mut pass = 0; for r in list {
        let m = months(new(), r); let past = over(&months(past(), r)); let l = fs::read_to_string(out.join(format!("{}-found.json", r.id))).ok().and_then(|s| serde_json::from_str::<Value>(&s).ok()).map(|v| v["line"].as_str().unwrap_or("").to_string()).unwrap_or_default();
        let arm = |w: &str| -> Score { let mut t = Score::default(); for a in 0..FRESH { let o = fs::read_to_string(out.join(format!("{}-{w}-{a}.md", r.id))).ok().and_then(|s| joined(if w == "with" { &l } else { "" }, &s, &past).and_then(|(c, n)| { for n in n { println!("   {} {w} {a}: {n}", r.id) } run(&c, &m) }).map_err(|e| println!("   {} {w} {a}: {e}", r.id)).ok()).unwrap_or(vec![Say::new(); m.books.len()]); let s = score(&o, &m, |i| i % FRESH == a); t = Score { fixed: t.fixed + s.fixed, wrong: t.wrong + s.wrong, kept: t.kept + s.kept, fine: t.fine + s.fine } } t };
        let (a, b) = (arm("with"), arm("without")); let p = |x: usize, y: usize| if y == 0 { 100.0 } else { 100.0 * x as f64 / y as f64 }; let ok = p(a.fixed, a.wrong) >= 80.0 && p(b.fixed, b.wrong) < 20.0; pass += ok as usize;
        println!("{} {}\n   the rule:  {}\n   its line:  {}\n   affected balances right, on new months: with it {:.0}% ({} of {}), without it {:.0}% ({} of {}). The others still right: {:.0}% and {:.0}%", if ok { "PASS" } else { "no  " }, r.id, r.says, if l.is_empty() { "(none)" } else { &l }, p(a.fixed, a.wrong), a.fixed, a.wrong, p(b.fixed, b.wrong), b.fixed, b.wrong, p(a.kept, a.fine), p(b.kept, b.fine))
    } println!("\n{pass} of {} rules", list.len())
}
/// Are the rules and their right answers sound? Nothing here asks a model.
pub fn check() {
    for from in [past(), new()] { for r in &list() { let m = months(from, r); let a = score(&run(&start(), &m).unwrap(), &m, |_| true); let b = score(&run(&with(r.line), &m).unwrap(), &m, |_| true); println!("months from {from}  {:5} changes {:3} of {} balances. The program alone: {} right, {} still right. With one line by hand: {} right, {} still right", r.id, a.wrong, a.wrong + a.fine, a.fixed, a.kept, b.fixed, b.kept) } }
}
