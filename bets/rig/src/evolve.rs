//! Bet 5: makes the books, starts the Tacit program and the one with plain notes, and judges what they give. Everything in between happens inside Tacit.
use crate::{books, find::{run, Months}, hidden::{Hidden, FIRST, FOURTH, SECOND, THIRD}, join::truth, rules, set_a, set_b, set_c, HOME}; use serde_json::{json, Value}; use std::{collections::HashSet, fs, io::Read, process::Command, time::Instant};
const OUT: [&str; 16] = ["1.1", "1.12", "2.20", "2.44", "3.13", "4.33", "2.9", "2.17", "2.31", "2.34", "2.45", "3.35", "3.7", "1.16", "2.12", "2.41"]; const MONTHS: usize = 20;
pub fn seen() -> Vec<Hidden> { [&FIRST[..], &SECOND[..], &THIRD[..], &FOURTH[..], &crate::hidden::REHEARSAL[..]].concat() }
/// The rules that bet 5 can draw from.
pub fn pool() -> Vec<Hidden> { let no: HashSet<&str> = seen().iter().map(|r| r.id).chain(OUT).collect(); let mut had = HashSet::new(); set_a::RULES.iter().chain(&set_b::RULES).chain(&set_c::RULES).filter(|r| !no.contains(r.id) && had.insert(r.id)).map(|r| Hidden { id: r.id, says: r.says, right: r.right, line: "" }).collect() }
pub fn changes(m: &Months) -> usize { m.start.iter().zip(&m.right).map(|(a, b)| a.iter().filter(|(k, v)| b[*k] != **v).count()).sum() }
/// RULES=3.12,2.3,4.6 for a rehearsal with known rules. Otherwise three are drawn, with the first 8 digits of a commit as the seed.
fn three(seed: &str, past: u64) -> Vec<Hidden> {
    if let Ok(r) = std::env::var("RULES") { return r.split(',').map(|i| *seen().iter().find(|r| r.id == i).unwrap()).collect() }
    let mut p = pool(); println!("{} rules to draw from, seed {seed}", p.len()); let mut r = books::Rng(u64::from_str_radix(seed, 16).unwrap()); for i in (1..p.len()).rev() { p.swap(i, r.to(0, i as i64) as usize) }
    let mut v = vec![]; for r in p { let n = changes(&truth(past, &[r])); if n < 15 { println!("left out: {} changes only {n} of 360 balances", r.id); continue } v.push(r); if v.len() == 3 { break } } v
}
pub fn evolve(seed: &str, out: &str, from: u64) {
    let r = three(seed, from); let out = format!("{HOME}/{out}"); fs::create_dir_all(&out).unwrap(); fs::write(format!("{out}/rules.json"), json!({"seed": seed, "from": from, "rules": r.iter().map(|r| r.id).collect::<Vec<_>>()}).to_string()).unwrap();
    let m = truth(from, &r); for (i, t) in m.right.iter().enumerate() { fs::write(m.dir.join(format!("{i:02}.csv")), "name,right\n".to_string() + &t.iter().map(|(k, v)| format!("{k},{v}\n")).collect::<String>()).unwrap() }
    println!("the three rules together make {} of 360 past balances wrong", changes(&m)); let t = Instant::now(); let me = std::env::current_exe().unwrap();
    std::thread::scope(|s| for a in ["evolve", "notes"] { let (out, dir, me) = (&out, &m.dir, &me); s.spawn(move || {
        let o = Command::new(format!("{HOME}/../target/release/tacit")).args(["swarm", &format!("{HOME}/05-evolve/{a}.tacit"), "--goal", &format!("{HOME}/05-evolve/start.tacit"), "--show", &format!("{HOME}/05-evolve/show.tacit"), "--past"]).arg(dir).args(["--out", &format!("{out}/{a}"), "--minutes", "50", "--ask", &format!("{} ask", me.display())]).args(if a == "notes" { &["--unproven", "yes"][..] } else { &[] }).output().unwrap();
        fs::write(format!("{out}/{a}/lines.txt"), &o.stdout).unwrap(); println!("{a}: {:.0} seconds{}", t.elapsed().as_secs_f64(), if o.status.success() { String::new() } else { format!(", {}", String::from_utf8_lossy(&o.stderr).trim()) })
    }); });
}
/// Answers one question of a swarm. Tacit does not know who does it.
pub fn ask() {
    let mut s = String::new(); std::io::stdin().read_to_string(&mut s).unwrap(); let v: Value = serde_json::from_str(&s).unwrap(); if v["who"] == "main" { for (k, m) in [("CLAUDE", "CLAUDE_MAIN"), ("EFFORT", "EFFORT_MAIN")] { if let Ok(x) = std::env::var(m) { std::env::set_var(k, x) } } } let seed = v["who"].as_str().unwrap_or("").bytes().fold(v["talk"].as_array().map_or(0, |t| t.len() as u64), |h, b| h * 31 + b as u64) % 1_000_000;
    println!("{}", match crate::model(&v["talk"], seed, 0.7, 3000) { Ok((t, n, s)) => json!({"text": t, "tokens": n, "seconds": s}), Err(e) => json!({"error": e}) })
}
/// Exact, two-sided: how likely is it that chance alone is this lopsided?
fn sign(up: usize, down: usize) -> f64 { let n = up + down; let c = |k: usize| (0..k).fold(1.0, |x, i| x * (n - i) as f64 / (i + 1) as f64); ((0..=up.min(down)).map(c).sum::<f64>() * 2.0 / 2f64.powi(n as i32)).min(1.0) }
pub fn judge(out: &str, from: u64) {
    let out = format!("{HOME}/{out}"); let j: Value = serde_json::from_str(&fs::read_to_string(format!("{out}/rules.json")).unwrap()).unwrap(); let all: Vec<Hidden> = pool().into_iter().chain(seen()).collect(); let r: Vec<Hidden> = j["rules"].as_array().unwrap().iter().map(|i| *all.iter().find(|r| r.id == i.as_str().unwrap()).unwrap()).collect();
    let goal = fs::read_to_string(format!("{HOME}/05-evolve/start.tacit")).unwrap(); let cut = |mut m: Months| { m.books.truncate(MONTHS); m.start.truncate(MONTHS); m.right.truncate(MONTHS); m }; let new = cut(truth(from, &r)); let total: usize = new.right.iter().map(|x| x.len()).sum(); println!("20 new months, {total} balances, {} of them changed by the rules\n", changes(&new));
    let mut won = vec![]; for a in ["evolve", "notes"] {
        let l: Vec<String> = fs::read_to_string(format!("{out}/{a}/lines.txt")).unwrap_or_default().lines().map(|l| l.to_string()).collect(); println!("{}", if a == "evolve" { "TACIT, which improved itself" } else { "PLAIN NOTES, turned into rules at the end" }); for x in &l { println!("   {x}") }
        let per = |l: &[&str]| -> Vec<usize> { match rules::join(&goal, l).and_then(|p| run(&p, &new)) { Ok(o) => o.iter().zip(&new.right).map(|(a, b)| b.iter().filter(|(k, v)| a.get(*k) == Some(v)).count()).collect(), Err(e) => { println!("   it does not run: {e}"); vec![0; MONTHS] } } };
        let (s, w) = (per(&[]), per(&l.iter().map(|s| s.as_str()).collect::<Vec<_>>())); let (up, down) = (s.iter().zip(&w).filter(|(a, b)| b > a).count(), s.iter().zip(&w).filter(|(a, b)| b < a).count()); let p = sign(up, down); let mut n = 0;
        for r in &r { let one = cut(truth(from, &[*r])); let best = l.iter().filter_map(|x| { let o = run(&rules::join(&goal, &[x]).ok()?, &one).ok()?; let (mut fixed, mut wrong, mut spoiled) = (0, 0, 0); for i in 0..MONTHS { for (k, v) in &one.right[i] { let ok = o[i].get(k) == Some(v); if one.start[i][k] != *v { wrong += 1; fixed += ok as usize } else { spoiled += !ok as usize } } } Some((fixed, wrong, spoiled, x.clone())) }).max_by_key(|x| (x.0, usize::MAX - x.2));
            let ok = best.as_ref().is_some_and(|b| b.1 > 0 && b.0 * 10 >= b.1 * 8); n += ok as usize; println!("   {} {}  {}\n          {}", if ok { "FOUND    " } else { "not found" }, r.id, r.says, match best { Some((f, w, s, x)) => format!("best line puts right {f} of {w} and spoils {s}: {x}"), None => "there are no lines".into() }) }
        println!("   found {n} of 3. Balances right: {} of {total} with the starting program, {} with these lines. Better in {up} months, worse in {down}, p = {p:.6}\n", s.iter().sum::<usize>(), w.iter().sum::<usize>()); won.push((n, up > down && p < 0.05, w));
    }
    let (t, n) = (&won[0], &won[1]); let (up, down) = (t.2.iter().zip(&n.2).filter(|(a, b)| a > b).count(), t.2.iter().zip(&n.2).filter(|(a, b)| a < b).count()); println!("Tacit against plain notes: better in {up} months, worse in {down}, p = {:.4}\n\nBET 5: {}", sign(up, down), if t.0 >= 2 && t.1 { "PASSED" } else { "not passed" })
}
/// Runs a recording again without asking anyone. Does it still give the same lines?
pub fn replay(out: &str) -> bool {
    let out = format!("{HOME}/{out}"); let v: Value = serde_json::from_str(&fs::read_to_string(format!("{out}/rules.json")).unwrap()).unwrap(); let r: Vec<Hidden> = v["rules"].as_array().unwrap().iter().map(|i| *seen().iter().chain(pool().iter()).find(|r| Some(r.id) == i.as_str()).unwrap()).collect();
    let m = truth(v["from"].as_u64().unwrap(), &r); for (i, t) in m.right.iter().enumerate() { fs::write(m.dir.join(format!("{i:02}.csv")), "name,right\n".to_string() + &t.iter().map(|(k, v)| format!("{k},{v}\n")).collect::<String>()).unwrap() }
    let mut all = true; for a in ["evolve", "notes"] { let was = fs::read_to_string(format!("{out}/{a}/lines.txt")).unwrap(); let o = Command::new(format!("{HOME}/../target/release/tacit")).args(["swarm", &format!("{HOME}/05-evolve/{a}.tacit"), "--goal", &format!("{HOME}/05-evolve/start.tacit"), "--show", &format!("{HOME}/05-evolve/show.tacit"), "--past"]).arg(&m.dir).arg("--out").arg(std::env::temp_dir().join(format!("tacit-again-{}-{a}", std::process::id()))).args(["--replay", &format!("{out}/{a}/log.jsonl"), "--unproven", "yes"]).output().unwrap();
        let same = o.stdout == was.as_bytes(); all &= same; println!("{out} {a}: {}", if same { format!("the same {} lines", was.lines().count()) } else { format!("DIFFERENT\nwas:\n{was}now:\n{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr)) }) } all
}
