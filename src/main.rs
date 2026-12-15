mod check; mod evolve; mod model; mod run; mod syntax;
use model::Model; use run::*; use serde_json::{json, Value}; use std::{collections::BTreeMap, path::{Path, PathBuf}, process::exit}; use syntax::*;

const HELP: &str = "tacit check FILE            compile-time checks
tacit test FILE             run every test with scripted models
tacit audit FILE            delete each commit check in turn; does any test notice?
tacit run FILE --model URL  run for real  [--policy cards|eager|none] [--data DIR] [--plan F] [--out LOG] [--seed N] [--json]
tacit replay LOG FILE       re-run a recording with no model; names the first ask that would change
tacit compile LOG...        learn which reads to hoist into each prompt; prints a plan
tacit mutate FILE EDIT      apply one typed edit (JSON) and print the new program, or refuse it
tacit break FILE GOALS      hunt for wrong answers that pass the checks  --cases DIR --want DIR [--only 00,01]
tacit judge FILE GOALS LOG... score recordings against the goals         --want DIR";

fn die(m: &str) -> ! { eprintln!("error: {m}"); exit(2) }
fn load(f: &str) -> (String, Program) { let s = std::fs::read_to_string(f).unwrap_or_else(|e| die(&format!("{f}: {e}"))); let p = parse(&s).unwrap_or_else(|e| die(&format!("{f}: {e}"))); if !p.goals.is_empty() { die(&format!("{f}: goals belong to people and live in their own file")) } (s, p) }
fn goals(f: &str) -> Vec<Goal> { let s = std::fs::read_to_string(f).unwrap_or_else(|e| die(&format!("{f}: {e}"))); parse(&s).unwrap_or_else(|e| die(&format!("{f}: {e}"))).goals }
fn report(f: &str, p: &Program, quiet: bool) -> bool {
    let d = check::check(p);
    for x in &d { if !quiet || x.error { println!("{f}:{}: {} {}{}", x.line, x.code, x.msg, if x.fix.is_empty() { String::new() } else { format!("\n    fix: {}", x.fix) }) } }
    !d.iter().any(|x| x.error)
}
fn show(o: &Outcome) {
    println!("  {} {} = {:?}   {} after {} attempt{}", if o.committed { "✔" } else { "✘" }, o.name, clip(&o.value, 70), if o.committed { "committed" } else { "REJECTED" }, o.attempts, if o.attempts == 1 { "" } else { "s" });
    for (c, ok) in &o.checks { println!("      {} {c}", if *ok { "✔" } else { "✘" }) }
    for (d, (v, how)) in &o.basis { println!("      from {d} v{v} ({how})") }
    if !o.unopened.is_empty() { println!("      only its name and first line were seen: {}", o.unopened.join(", ")) }
    for n in &o.notes { println!("      ↺ {n}") }
}
/// Run one test; returns failures.
fn test<'a>(p: &'a Program, t: &'a Test, dir: &Path, policy: Policy) -> (Vec<String>, Option<Rt<'a>>) {
    let Some(a) = p.agents.iter().find(|a| a.name == t.agent) else { return (vec![format!("no agent {}", t.agent)], None) };
    let mut r = match Rt::new(p, a, Model::Script(t.mocks.clone().into()), policy, Value::Null, dir.into(), &t.with, t.after.clone()) { Ok(r) => r, Err(e) => return (vec![e], None) };
    if let Err(e) = r.exec() { return (vec![e], Some(r)) }
    let f = t.expects.iter().filter_map(|x| match r.eval(&x.expr) { Ok((Val::B(true), _)) => None, Ok(_) => Some(format!("expected {}", x.src)), Err(e) => Some(e) }).collect();
    (f, Some(r))
}
fn policy(s: &str) -> Policy { match s { "cards" => Policy::Cards, "eager" => Policy::Eager, "none" => Policy::None, x => die(&format!("unknown policy {x}")) } }

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let (mut pos, mut opt) = (vec![], BTreeMap::new());
    let mut i = 0;
    while i < a.len() { if let Some(k) = a[i].strip_prefix("--") { if k == "json" { opt.insert("json".to_string(), "1".to_string()); } else { i += 1; opt.insert(k.into(), a.get(i).cloned().unwrap_or_else(|| die(&format!("--{k} needs a value")))); } } else { pos.push(a[i].clone()) } i += 1 }
    let o = |k: &str| opt.get(k).map(|s| s.as_str());
    let pol = policy(o("policy").unwrap_or("cards"));
    let dir = |f: &str| o("data").map(PathBuf::from).unwrap_or_else(|| Path::new(f).parent().unwrap_or(Path::new(".")).into());
    if pos.len() < 2 { println!("{HELP}"); exit(if pos.is_empty() { 0 } else { 2 }) }
    let f = &pos[1];
    match pos[0].as_str() {
        "check" => { let (_, p) = load(f); if !report(f, &p, false) { exit(1) } println!("ok") }
        "test" => {
            let (_, p) = load(f); if !report(f, &p, true) { exit(1) }
            let mut bad = 0;
            for t in &p.tests {
                let (fail, r) = test(&p, t, &dir(f), pol);
                println!("{} {}", if fail.is_empty() { "PASS" } else { "FAIL" }, t.name);
                for x in &fail { println!("  !! {x}") }
                if let Some(r) = r { r.outcomes.iter().for_each(show) }
                bad += !fail.is_empty() as i32;
            }
            println!("\n{} passed, {bad} failed", p.tests.len() as i32 - bad);
            if bad > 0 { exit(1) }
        }
        "audit" => {
            let (_, p) = load(f); let mut weak = 0;
            if let Some(t) = p.tests.iter().find(|t| !test(&p, t, &dir(f), pol).0.is_empty()) { die(&format!("{:?} already fails; audit needs passing tests", t.name)) }
            for (ai, ag) in p.agents.iter().enumerate() { for (si, s) in ag.body.iter().enumerate() { if let Kind::Commit { name, checks, .. } = &s.kind { for k in 0..checks.len() {
                let mut q = p.clone();
                if let Kind::Commit { checks, .. } = &mut q.agents[ai].body[si].kind { checks.remove(k); }
                let by: Vec<_> = q.tests.iter().filter(|t| t.agent == ag.name && !test(&q, t, &dir(f), pol).0.is_empty()).map(|t| t.name.clone()).collect();
                if by.is_empty() { weak += 1; println!("UNPROVEN {}:{} commit {name} requires {}\n         deleting this check breaks no test", f, s.line, checks[k].src) } else { println!("proven   {}:{} {}  <- {:?}", f, s.line, checks[k].src, by[0]) }
            } } } }
            if weak > 0 { exit(1) }
        }
        "run" | "replay" => {
            let replay = pos[0] == "replay";
            let rec: Vec<Value> = if replay { std::fs::read_to_string(f).unwrap_or_else(|e| die(&e.to_string())).lines().filter_map(|l| serde_json::from_str(l).ok()).collect() } else { vec![] };
            let f = if replay { pos.get(2).unwrap_or_else(|| die("replay LOG FILE")) } else { f };
            let (_, p) = load(f); if !report(f, &p, true) { exit(1) }
            let h = rec.first().cloned().unwrap_or(Value::Null);
            let plan = if replay { h["plan"].clone() } else { o("plan").map_or(Value::Null, |x| serde_json::from_str(&std::fs::read_to_string(x).unwrap_or_else(|e| die(&e.to_string()))).unwrap_or_else(|e| die(&e.to_string()))) };
            let (model, pol, dir) = if replay { (Model::Replay(rec.iter().filter(|e| e["event"] == "turn").cloned().collect()), policy(h["policy"].as_str().unwrap_or("cards")), PathBuf::from(h["data"].as_str().unwrap_or("."))) }
                else { (Model::Live { url: o("model").unwrap_or_else(|| die("--model URL is required")).into(), seed: o("seed").and_then(|s| s.parse().ok()).unwrap_or(1) }, pol, dir(f)) };
            let ag = p.agents.first().unwrap_or_else(|| die("no agent"));
            let head = json!({"event": "run", "program": f, "policy": format!("{pol:?}").to_lowercase(), "data": dir, "plan": plan});
            let mut r = Rt::new(&p, ag, model, pol, plan, dir, &[], vec![]).unwrap_or_else(|e| die(&e));
            let res = r.exec();
            if let Some(out) = o("out") { std::fs::write(out, std::iter::once(&head).chain(&r.log).map(|v| v.to_string() + "\n").collect::<String>()).unwrap_or_else(|e| die(&e.to_string())) }
            let c = &r.cost;
            if o("json").is_some() {
                println!("{}", json!({"error": res.as_ref().err(), "outcomes": r.outcomes.iter().map(|o| json!({"name": o.name, "value": o.value, "committed": o.committed, "attempts": o.attempts})).collect::<Vec<_>>(),
                    "values": r.cells.iter().filter(|c| c.label != Label::Secret).map(|c| (c.name.clone(), json!(clip(&c.val.to_string(), 200)))).collect::<serde_json::Map<_, _>>(),
                    "turns": c.turns, "reads": c.reads, "prompt": c.prompt, "cached": c.cached, "output": c.output, "peak": c.peak}));
            } else {
                r.outcomes.iter().for_each(show);
                println!("  cost: {} model turns, {} prompt tokens ({} cached), {} output, largest prompt {}", c.turns, c.prompt, c.cached, c.output, c.peak);
            }
            if let Err(e) = res { eprintln!("stopped: {e}"); exit(1) }
            if replay { println!("  replayed exactly, no model used") }
        }
        "compile" => {
            let mut n = 0; let mut seen: BTreeMap<String, BTreeMap<(String, String, String), u32>> = BTreeMap::new();
            for f in &pos[1..] {
                n += 1; let mut once = std::collections::HashSet::new(); let mut agent = String::new();
                for l in std::fs::read_to_string(f).unwrap_or_else(|e| die(&e.to_string())).lines() {
                    let e: Value = serde_json::from_str(l).unwrap_or(Value::Null); let s = |k: &str| e[k].as_str().unwrap_or("").to_string();
                    if e["event"] == "run" { agent = load(&s("program")).1.agents[0].name.clone() }
                    if e["event"] == "read" { let k = (s("name"), s("tool"), s("key")); let site = format!("{agent}/{}", s("ask")); if once.insert((site.clone(), k.clone())) { *seen.entry(site).or_default().entry(k).or_default() += 1 } }
                }
            }
            let plan: serde_json::Map<_, _> = seen.into_iter().map(|(site, m)| (site, json!(m.into_iter().filter(|(_, c)| *c * 2 >= n).map(|((name, tool, key), c)| if tool == "open" { json!({"tool": tool, "name": name, "line": key.parse::<u64>().unwrap_or(1), "seen": format!("{c}/{n}")}) } else { json!({"tool": tool, "name": name, "pattern": key, "seen": format!("{c}/{n}")}) }).collect::<Vec<_>>()))).collect();
            println!("{}", serde_json::to_string_pretty(&plan).unwrap());
        }
        "mutate" => {
            let (_, p) = load(f);
            let e: Value = serde_json::from_str(pos.get(2).unwrap_or_else(|| die("mutate FILE EDIT"))).unwrap_or_else(|e| die(&format!("edit is not JSON: {e}")));
            print!("{}", evolve::mutate(&p, &e).unwrap_or_else(|e| die(&e)));
        }
        "break" => {
            let (_, p) = load(f); let g = goals(pos.get(2).unwrap_or_else(|| die("break FILE GOALS")));
            let (cases, want) = (PathBuf::from(o("cases").unwrap_or_else(|| die("--cases DIR"))), PathBuf::from(o("want").unwrap_or_else(|| die("--want DIR"))));
            let only: Vec<&str> = o("only").map_or(vec![], |s| s.split(',').collect());
            println!("{}", evolve::hunt(&p, &g, &cases, &want, &only).unwrap_or_else(|e| die(&e)));
        }
        "judge" => {
            let (_, p) = load(f); let g = goals(pos.get(2).unwrap_or_else(|| die("judge FILE GOALS LOG...")));
            for l in &pos[3..] { println!("{}", evolve::judge(&p, &g, Path::new(o("want").unwrap_or_else(|| die("--want DIR"))), l).unwrap_or_else(|e| die(&e))) }
        }
        _ => { println!("{HELP}"); exit(2) }
    }
}
