mod check; mod compare; mod evolve; mod grow; mod model; mod reach; mod rules; mod run; mod syntax; mod why; mod world;
use model::Model; use run::*; use serde_json::{json, Value}; use std::{collections::BTreeMap, path::{Path, PathBuf}, process::exit}; use syntax::*;

const HELP: &str = "tacit check FILE            compile-time checks
tacit test FILE             run every test with scripted models, and every test of a goal alone with none
tacit audit FILE            delete each commit check in turn; does any test notice?
tacit run FILE --model URL  run for real  [--policy cards|eager|none] [--data DIR] [--plan F] [--out LOG] [--seed N] [--json]
                            [--work DIR] keep the changed files  [--approve TOOL,..] let these tools act
                            [--resume LOG] carry on a run that was cut short
tacit plan FILE --model URL  let a model lay the waypoints to the goal, and print the program  [--out LOG]
tacit fork LOG TURN [CHOICE] --model URL --out LOG2   go back to a turn, choose differently, and carry on from there
                            CHOICE is an answer, or {\"tool\": ..., \"args\": {...}}; without one the model chooses again  [--seed N] [--temp T]
tacit status LOG            what became of each goal: reached, not done, refused or undone, each result, and what was spent
tacit why LOG [WAYPOINT]    how the run got there, worked out from the recording with no model  [--json]
tacit grown FILE LOG        the program as a run left it, with the waypoints it gave itself
tacit id FILE               what exactly this language is: one fingerprint for the whole, and one for each part
tacit compare FILE FILE2    what changed between two versions  [--json]
tacit without FILE WORD     the program with one word taken out, and whatever was built from it
tacit call FILE WORD [ARG..] run one word with no model  [--data DIR]
tacit rules FILE            run rules written in Tacit itself, with no model  [--data DIR] [--given JSON] [--with LINES, rules others left behind, joined to it]
tacit swarm FILE            run a program that improves a program   --goal START --show SHOW --past DIR --out DIR --ask COMMAND [--minutes 60] [--replay LOG] [--resume yes]
tacit learn FILE LINE       measure one rule on past months, and take it in only if it puts something right and spoils nothing  --with LINES --past DIR  [--from LINES, what another swarm left behind, in place of LINE]
tacit attack FILE [WORD..]   try what each signature promises on many awkward values, with no model, then see whether its rules would notice a wrong answer
                            [--data DIR] [--start JSON] calls to start from  [--tries N] [--json]
tacit replay LOG [FILE]     re-run a recording with no model; names the first thing that would change
tacit replay LOG...         check that many recordings replay exactly
tacit compile LOG...        learn which reads to hoist into each prompt; prints a plan
tacit mutate FILE EDIT      apply one typed edit (JSON) and print the new program, or refuse it
tacit break FILE GOALS      hunt for wrong answers that pass the checks  --cases DIR --want DIR [--only 00,01]
tacit judge FILE GOALS LOG... score recordings against the goals         --want DIR
tacit evolve FILE GOALS     improve a program by itself, generation after generation
                            --cases DIR --want DIR --learn 00,01 --confirm 02,03 --model URL --out DIR [--generations 8]
                            [--suggest EDITS] one JSON edit per line; they face the same gate
tacit propose FILE GOALS    what evolve would try next, with no model   --cases DIR --want DIR --learn 00,01
tacit undo DIR              take back the last kept edit, exactly
tacit report DIR            one page: what changed, why, and what it was worth";

/// Whoever answers the questions of a swarm: a command that gets who asks and the talk so far, and gives the answer.
fn asker(c: String) -> rules::swarm::Asker {
    Box::new(move |who, talk| {
                let mut w = c.split_whitespace(); let mut p = std::process::Command::new(w.next().unwrap_or("")).args(w).stdin(std::process::Stdio::piped()).stdout(std::process::Stdio::piped()).spawn().map_err(|e| format!("{c}: {e}"))?;
                std::io::Write::write_all(&mut p.stdin.take().unwrap(), json!({"who": who, "talk": talk}).to_string().as_bytes()).map_err(|e| e.to_string())?; let out = p.wait_with_output().map_err(|e| e.to_string())?; let v: Value = serde_json::from_slice(&out.stdout).map_err(|_| "there was no answer".to_string())?;
                match v["text"].as_str() { Some(t) => Ok(rules::swarm::Said { text: t.into(), tokens: v["tokens"].as_u64().unwrap_or(0), seconds: v["seconds"].as_f64().unwrap_or(0.0) }), None => Err(v["error"].as_str().unwrap_or("there was no answer").into()) } })
}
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
/// The way a run actually went: where it arrived, what it did in between, and where it had to go back.
fn route(log: &[Value]) -> Option<String> {
    let (mut out, mut steps, mut any) = (vec!["start".to_string()], 0, false);
    for e in log { match e["event"].as_str().unwrap_or("") {
        "turn" => steps += 1,
        "arrive" => { any = true; out.push(format!("({steps}) → {}", e["name"].as_str().unwrap_or(""))); steps = 0 }
        "back" => { out.push(format!("({steps}) ↩ back to {}", e["to"].as_str().unwrap_or("where it opened"))); steps = 0 }
        "graft" => out.push(format!("({steps}) ✎ laid {}", e["name"].as_str().unwrap_or(""))),
        "reopen" => out.push(format!("({steps}) ↺ {} reopened", e["name"].as_str().unwrap_or(""))),
        _ => {}
    } }
    if steps > 0 && any { out.push(format!("({steps}) …")) }
    any.then(|| out.join(" "))
}
/// A goal alone: a state of the world and some results go in, and reached, open or refused comes out. No agent and no model.
/// A check is applied once every result it mentions is given, as it would be on the way. Returns failures, and the goal's state.
fn goal_test(p: &Program, t: &Test, dir: &Path, policy: Policy) -> (Vec<String>, String) {
    let Some(a) = p.aims.iter().find(|a| a.name == t.agent) else { return (vec![format!("no goal {}", t.agent)], String::new()) };
    let ag = Agent { name: format!("goal {}", a.name), param: a.param.clone(), ctx: a.ctx.clone(), body: vec![] };
    let w = match if p.tools.is_empty() { Ok(world::World::plain(dir.into())) } else { world::World::open(dir, None, vec![], true) } { Ok(w) => w, Err(e) => return (vec![e], String::new()) };
    let mut r = match Rt::new(p, &ag, Model::Script(Default::default()), policy, Value::Null, w, &t.with, vec![]) { Ok(r) => r, Err(e) => return (vec![e], String::new()) };
    let mut known = vec![];
    for (n, e) in &t.given {
        let val = match r.eval(e) { Ok(v) => v.0, Err(e) => return (vec![e], String::new()) };
        let ty = a.gives.iter().find(|g| g.0 == *n).map_or(Ty::Text, |g| g.1.clone());
        r.declare(Cell { name: n.clone(), val, ty, label: Label::Public, version: 1, deps: Default::default(), origin: "given".into(), cause: Default::default() });
        known.push(n.clone());
    }
    let (mut refused, mut failed, mut open) = (vec![], false, a.gives.iter().any(|g| !known.contains(&g.0)));
    for c in &a.accept {
        let on = results_in(a, c);
        if !on.iter().all(|n| known.contains(n)) { open = true; continue }
        match r.eval(&c.expr) { Ok((Val::B(true), _)) => {} Ok(_) => { failed = true; refused.extend(lands_on(&[], &on)) } Err(e) => return (vec![e], String::new()) }
    }
    let state = if failed { "refused" } else if open { "open" } else { "reached" };
    let mut f = vec![];
    // `reached`, `open` and `refused` say what became of the goal; `refused(NAME)`, which result was refused. They may sit inside any expectation.
    fn verdicts(e: &Expr, state: &str, refused: &[String]) -> Expr {
        match e {
            Expr::Ref(w) if ["reached", "open", "refused"].contains(&w.as_str()) => Expr::Bool(state == w),
            Expr::Call(w, v) if w == "refused" => Expr::Bool(matches!(v.as_slice(), [Expr::Ref(n)] if refused.contains(n))),
            Expr::Bin(o, a, b) => Expr::Bin(o.clone(), Box::new(verdicts(a, state, refused)), Box::new(verdicts(b, state, refused))),
            Expr::Call(w, v) => Expr::Call(w.clone(), v.iter().map(|x| verdicts(x, state, refused)).collect()),
            x => x.clone(),
        }
    }
    for x in &t.expects {
        let ok = match r.eval(&verdicts(&x.expr, state, &refused)) { Ok((Val::B(b), _)) => b, Ok(_) => false, Err(e) => { f.push(e); continue } };
        if !ok { f.push(format!("expected {}, and the goal is {state}{}", x.src, if refused.is_empty() { String::new() } else { format!(", refusing {}", refused.join(", ")) })) }
    }
    (f, state.into())
}
/// Run one test; returns failures.
fn test<'a>(p: &'a Program, t: &'a Test, dir: &Path, policy: Policy) -> (Vec<String>, Option<Rt<'a>>) {
    if t.goal { return (goal_test(p, t, dir, policy).0, None) }
    let Some(a) = p.agents.iter().find(|a| a.name == t.agent) else { return (vec![format!("no agent {}", t.agent)], None) };
    let w = match if p.tools.is_empty() { Ok(world::World::plain(dir.into())) } else { world::World::open(dir, None, vec![], true) } { Ok(w) => w, Err(e) => return (vec![e], None) };
    let mut r = match Rt::new(p, a, Model::Script(t.mocks.clone().into()), policy, Value::Null, w, &t.with, t.after.clone()) { Ok(r) => r, Err(e) => return (vec![e], None) };
    r.approved = t.approved.clone();
    if let Err(e) = r.exec() { return (vec![e], Some(r)) }
    let f = t.expects.iter().filter_map(|x| match r.eval(&x.expr) { Ok((Val::B(true), _)) => None, Ok(_) => Some(format!("expected {}", x.src)), Err(e) => Some(e) }).collect();
    (f, Some(r))
}
/// Remove the k-th check of an agent, wherever it is nested.
fn drop_check(b: &mut [Stmt], k: &mut usize) -> Option<(usize, String, String)> {
    for s in b {
        let line = s.line;
        match &mut s.kind {
            Kind::Commit { name, checks, .. } => { if *k < checks.len() { let c = checks.remove(*k); return Some((line, name.clone(), c.src)) } *k -= checks.len() }
            Kind::For { body, .. } => if let Some(x) = drop_check(body, k) { return Some(x) },
            Kind::If { then, other, .. } => { if let Some(x) = drop_check(then, k).or_else(|| drop_check(other, k)) { return Some(x) } }
            _ => {}
        }
    }
    None
}
fn policy(s: &str) -> Policy { match s { "cards" => Policy::Cards, "eager" => Policy::Eager, "none" => Policy::None, x => die(&format!("unknown policy {x}")) } }

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let (mut pos, mut opt) = (vec![], BTreeMap::new());
    let mut i = 0;
    while i < a.len() { if let Some(k) = a[i].strip_prefix("--") { if k == "json" { opt.insert("json".to_string(), "1".to_string()); } else { i += 1; opt.insert(k.into(), a.get(i).cloned().unwrap_or_else(|| die(&format!("--{k} needs a value")))); } } else { pos.push(a[i].clone()) } i += 1 }
    let o = |k: &str| opt.get(k).map(|s| s.as_str());
    let pol = policy(o("policy").unwrap_or("cards"));
    let dir = |f: &str| o("data").map(PathBuf::from).unwrap_or_else(|| Path::new(f).parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(Path::new(".")).into());
    if pos.len() < 2 { println!("{HELP}"); exit(if pos.is_empty() { 0 } else { 2 }) }
    let f = &pos[1];
    match pos[0].as_str() {
        "check" => { let (_, p) = load(f); if !report(f, &p, false) { exit(1) } println!("ok") }
        "test" => {
            let (_, p) = load(f); if !report(f, &p, true) { exit(1) }
            let mut bad = 0;
            for t in &p.tests {
                let (fail, r) = test(&p, t, &dir(f), pol);
                println!("{} {}{}", if fail.is_empty() { "PASS" } else { "FAIL" }, t.name, if t.goal { format!(" (the goal {} alone, no model: {})", t.agent, goal_test(&p, t, &dir(f), pol).1) } else { String::new() });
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
            for (ai, ag) in p.agents.iter().enumerate() { for k in 0.. {
                let mut q = p.clone();
                let Some((line, name, src)) = drop_check(&mut q.agents[ai].body, &mut { k }) else { break };
                let by: Vec<_> = q.tests.iter().filter(|t| t.agent == ag.name && !test(&q, t, &dir(f), pol).0.is_empty()).map(|t| t.name.clone()).collect();
                if by.is_empty() { weak += 1; println!("UNPROVEN {f}:{line} commit {name} requires {src}\n         deleting this check breaks no test") } else { println!("proven   {f}:{line} {src}  <- {:?}", by[0]) }
            } }
            if weak > 0 { exit(1) }
        }
        "rules" => {
            let s = std::fs::read_to_string(f).unwrap_or_else(|e| die(&format!("{f}: {e}"))); let given = o("given").map_or(json!({}), |g| serde_json::from_str(g).unwrap_or_else(|e| die(&format!("--given: {e}"))));
            let left = o("with").map_or(String::new(), |w| std::fs::read_to_string(&w).unwrap_or_else(|e| die(&format!("{w}: {e}")))); let go = || { let p = rules::parse(&rules::join(&s, &left.lines().collect::<Vec<_>>())?)?; let mut r = rules::Run::new(&dir(f), &given)?; let v = r.run(&p)?; Ok::<_, String>(json!({"gives": v, "fired": r.fired.iter().map(|(k, n)| (k.clone(), json!(n))).collect::<serde_json::Map<_, _>>()})) };
            match go() { Ok(v) => println!("{v}"), Err(e) => die(&e) }
        }
        "swarm" => {
            // The goal, the past months and the limit are given here, by a person. The program can read them, and change none of them.
            let need = |k: &str| o(k).map(|s| s.to_string()).unwrap_or_else(|| die(&format!("--{k} is missing"))); let file = |p: &str| std::fs::read_to_string(p).unwrap_or_else(|e| die(&format!("{p}: {e}")));
            let ask: rules::swarm::Asker = match o("replay") { Some(l) => rules::swarm::recorded(&file(&l)), None => asker(need("ask")) };
            // --resume yes keeps every answer, and the same command carries on where it was. Then a server that is away stops everything, and costs no worker.
            let again = o("resume").is_some(); let out = std::path::PathBuf::from(need("out")); let runs = o("runs").map_or(usize::MAX, |r| r.parse().unwrap_or_else(|_| die("--runs needs a number"))); let ask = if o("replay").is_some() { ask } else { rules::swarm::limited(ask, runs, if again { rules::swarm::answers(&out.join("answers.jsonl")) } else { 0 }) }; let ask = if again { std::fs::create_dir_all(&out).unwrap_or_else(|e| die(&e.to_string())); let _ = std::fs::remove_file(out.join("log.jsonl")); rules::swarm::kept(&out.join("answers.jsonl"), ask).unwrap_or_else(|e| die(&e)) } else { ask };
            let go = || { let mut w = rules::swarm::World::new(dir(f), file(&need("goal")), file(&need("show")), rules::past(Path::new(&need("past")))?, ask, Path::new(&need("out")), o("minutes").and_then(|m| m.parse::<f64>().ok()).unwrap_or(60.0) * 60.0)?; w.strict = again; w.unproven = o("unproven").is_some(); w.most = runs; rules::swarm::run(std::sync::Arc::new(w), &file(f)) };
            match go() { Ok(v) => for l in v { println!("{l}") }, Err(e) => die(&e) }
        }
        "lead" => {
            // The main agent gets the goal and writes the program. A person gives the goal, the past months, the texts and the limits, and no agent can change them.
            let need = |k: &str| o(k).map(|s| s.to_string()).unwrap_or_else(|| die(&format!("--{k} is missing"))); let file = |p: &str| std::fs::read_to_string(p).unwrap_or_else(|e| die(&format!("{p}: {e}"))); let out = PathBuf::from(need("out")); std::fs::create_dir_all(&out).unwrap_or_else(|e| die(&e.to_string()));
            let runs: usize = need("runs").parse().unwrap_or_else(|_| die("--runs needs a number")); let keep = |f: &str, c: String, most: usize| { let f = out.join(f); rules::swarm::kept(&f, rules::swarm::limited(asker(c), most, rules::swarm::answers(&f))).unwrap_or_else(|e| die(&e)) };
            let go = || rules::swarm::Job { goal: file(&need("goal")), show: file(&need("show")), past: rules::past(Path::new(&need("past")))?, texts: PathBuf::from(need("texts")), out: out.clone(), runs, seconds: o("minutes").and_then(|m| m.parse::<f64>().ok()).unwrap_or(60.0) * 60.0 }.lead(&file(f), &keep("answers-main.jsonl", need("ask"), 3), keep("answers.jsonl", need("ask"), runs));
            // --write yes: the main agent only writes. Its program is tried out with workers that pretend, no worker is asked, and the folder with the program is printed.
            if o("write").is_some() { match (|| rules::swarm::Job { goal: file(&need("goal")), show: file(&need("show")), past: rules::past(Path::new(&need("past")))?, texts: PathBuf::from(need("texts")), out: out.clone(), runs, seconds: o("minutes").and_then(|m| m.parse::<f64>().ok()).unwrap_or(60.0) * 60.0 }.write(&file(f), &keep("answers-main.jsonl", need("ask"), 3)))() { Ok(d) => println!("{}", d.display()), Err(e) => die(&e) } return }
            match go() { Ok(v) => for l in v { println!("{l}") }, Err(e) => die(&e) }
        }
        "learn" => {
            // Measured first. Only a line that puts something right and spoils nothing is added to the lines that are held.
            let (lines, past) = match (o("with"), o("past")) { (Some(l), Some(p)) => (l.to_string(), p.to_string()), _ => die("tacit learn FILE \"rule NAME at WAYPOINT: ...\" --with LINES --past DIR") }; let s = std::fs::read_to_string(f).unwrap_or_else(|e| die(&format!("{f}: {e}")));
            if let Some(from) = o("from") {
                let read = |p: &str| -> Vec<String> { std::fs::read_to_string(p).unwrap_or_default().lines().map(|l| l.to_string()).collect() }; let held = read(&lines);
                let (now, no) = rules::past(Path::new(&past)).and_then(|m| rules::gather(&s, &held, &read(from), &m)).unwrap_or_else(|e| die(&e)); std::fs::write(&lines, now.iter().map(|l| format!("{l}\n")).collect::<String>()).unwrap_or_else(|e| die(&format!("{lines}: {e}")));
                for l in now.iter().filter(|l| !held.contains(l)) { println!("taken in  {l}") } for (l, why) in &no { println!("refused   {l}\n          {why}") } return
            }
            let line = pos.get(2).map(|l| l.trim().to_string()).unwrap_or_else(|| die("which line?")); let held = std::fs::read_to_string(&lines).unwrap_or_default(); let held: Vec<&str> = held.lines().collect();
            match rules::past(Path::new(&past)).and_then(|m| rules::prove(&s, &held, &line, &m)) {
                Err(e) => die(&format!("not taken in. {e}")),
                Ok(p) => { println!("puts right {} of the {} balances that were wrong, and spoils {} of the {} that were right", p.fixed, p.wrong, p.spoiled, p.fine); if !p.earned() { die("not taken in. A line has to put something right and spoil nothing") } let mut f = std::fs::OpenOptions::new().create(true).append(true).open(&lines).unwrap_or_else(|e| die(&format!("{lines}: {e}"))); use std::io::Write; writeln!(f, "{line}").unwrap(); println!("taken in") }
            }
        }
        "run" | "plan" | "fork" => {
            // A fork is a recording up to one turn, a different choice there, and then whatever follows.
            let (mut f, mut fork, mut parent, mut data) = (f.clone(), Value::Null, vec![], None);
            if pos[0] == "fork" {
                parent = read_log(&f).unwrap_or_else(|e| die(&e));
                let n: usize = pos.get(2).and_then(|n| n.parse().ok()).unwrap_or_else(|| die("fork LOG TURN [CHOICE]"));
                let at = parent.iter().enumerate().filter(|(_, e)| e["event"] == "turn").nth(n.max(1) - 1).map(|x| x.0).unwrap_or_else(|| die(&format!("the recording has no turn {n}")));
                let was = json!({"tool": parent[at]["tool"], "args": parent[at]["args"]});
                let choice = pos.get(3).map(|c| serde_json::from_str::<Value>(c).ok().filter(|v| v["tool"].is_string()).unwrap_or_else(|| {
                    if !parent[at]["tool"].as_str().unwrap_or("").starts_with("arrive_") { die(&format!("turn {n} was not an answer, so give the whole choice: {{\"tool\": ..., \"args\": {{...}}}}")) }
                    json!({"tool": parent[at]["tool"], "args": {"value": c}})
                }));
                fork = json!({"of": grow::id(&lines(&parent)), "turn": n, "was": was, "now": choice});
                f = parent[0]["program"].as_str().unwrap_or("").into();
                let mut cut = parent[..at].to_vec();
                if let Some(c) = choice { cut.push(json!({"event": "turn", "ask": parent[at]["ask"], "request": parent[at]["request"], "tool": c["tool"], "args": c["args"], "forced": true})) }
                if cut[0]["by"]["program"].as_str().is_some_and(|i| i != grow::id(&syntax::show(&load(&f).1))) { die("the program has changed since this was recorded") }
                data = Some(PathBuf::from(parent[0]["data"].as_str().unwrap_or(".")));
                parent = cut;
            }
            let f = &f;
            let (_, p) = load(f); if !report(f, &p, true) { exit(1) }
            let plan = o("plan").map_or(Value::Null, |x| serde_json::from_str(&std::fs::read_to_string(x).unwrap_or_else(|e| die(&e.to_string()))).unwrap_or_else(|e| die(&e.to_string())));
            let (url, seed) = (o("model").unwrap_or_else(|| die("--model URL is required")).to_string(), o("seed").and_then(|s| s.parse().ok()).unwrap_or(1));
            let past = o("resume").map_or(std::mem::take(&mut parent), |l| read_log(l).unwrap_or_else(|e| die(&e)));
            let of = |k: &[&str]| past.iter().filter(|e| k.contains(&e["event"].as_str().unwrap_or(""))).cloned().collect::<Vec<_>>();
            let seed: u64 = seed;
            let at: String = url.clone();
            let head = if o("resume").is_some() { past.first().cloned() } else { None };
            if let Some(h) = &head { fork = h["fork"].clone() }
            let temp: f64 = o("temp").and_then(|t| t.parse().ok()).or(head.as_ref().and_then(|h| h["by"]["temp"].as_f64())).unwrap_or(0.0);
            let seed = head.as_ref().and_then(|h| h["by"]["seed"].as_u64()).unwrap_or(seed);
            let model = if past.is_empty() { Model::Live { url, seed, temp } } else { Model::Resume { past: of(&["turn"]).into(), url, seed, temp } };
            // Carrying on from a recording means keeping the rules it was made under.
            let kernel = past.first().map_or(0, |h| h["kernel"].as_u64().unwrap_or(1));
            let by = head.map_or_else(|| if reach::has_reach(&p.agents[0].body) { json!({"model": model::name(&at), "seed": seed, "temp": temp, "program": grow::id(&syntax::show(&p))}) } else { Value::Null }, |h| h["by"].clone());
            let x = Extra { past: of(&["file", "act"]), by, fork, kernel, replay: false, planning: pos[0] == "plan", work: o("work").map(PathBuf::from), approved: o("approve").map_or(vec![], |s| s.split(',').map(String::from).collect()), sink: o("out").or(o("resume")).map(PathBuf::from) };
            let (log, r, res) = record(f, &p, model, pol, plan, data.unwrap_or_else(|| dir(f)), x).unwrap_or_else(|e| die(&e));
            if pos[0] == "plan" {
                if let Err(e) = res { eprintln!("stopped: {e}"); exit(1) }
                print!("{}", syntax::show(&reach::grown(&p, &log).unwrap_or_else(|e| die(&e)))); return
            }
            let c = &r.cost;
            if o("json").is_some() {
                println!("{}", json!({"error": res.as_ref().err(), "outcomes": r.outcomes.iter().map(|o| json!({"name": o.name, "value": o.value, "committed": o.committed, "attempts": o.attempts, "settled": o.settled})).collect::<Vec<_>>(),
                    "values": r.cells.iter().filter(|c| c.label != Label::Secret).map(|c| (c.name.clone(), json!(clip(&c.val.to_string(), 200)))).collect::<serde_json::Map<_, _>>(),
                    "turns": c.turns, "reads": c.reads, "prompt": c.prompt, "cached": c.cached, "output": c.output, "peak": c.peak}));
            } else {
                r.outcomes.iter().for_each(show);
                if let Some(w) = route(&log) { println!("  route: {w}") }
                println!("  cost: {} model turns, {} prompt tokens ({} cached), {} output, largest prompt {}", c.turns, c.prompt, c.cached, c.output, c.peak);
            }
            if let Err(e) = res { eprintln!("stopped: {e}"); exit(1) }
        }
        // Every event must come out the same, including a run that stopped part-way.
        "status" => {
            let log = read_log(f).unwrap_or_else(|e| die(&e));
            let Some(h) = log.first().filter(|h| h["event"] == "run") else { die(&format!("{f}: not a recording")) };
            let file = h["program"].as_str().unwrap_or("");
            let p = std::fs::read_to_string(file).ok().and_then(|s| parse(&s).ok()).unwrap_or_default();
            let ended = log.iter().any(|e| e["event"] == "end");
            let (mut steps, mut tokens, mut ms, mut at) = (0u64, 0u64, 0u64, BTreeMap::new());
            let mut ends = BTreeMap::new();
            for e in &log { match e["event"].as_str().unwrap_or("") {
                "turn" => { steps += 1; tokens += e["prompt"].as_u64().unwrap_or(0) + e["output"].as_u64().unwrap_or(0); ms += e["ms"].as_u64().unwrap_or(0) }
                "act" => ms += e["ms"].as_u64().unwrap_or(0),
                "commit" if e["ok"] == true => { at.insert(e["name"].as_str().unwrap_or("").to_string(), (e["value"].clone(), steps)); }
                "commit" => { at.remove(e["name"].as_str().unwrap_or("")); }
                "goal" => { ends.insert(e["name"].as_str().unwrap_or("").to_string(), e.clone()); }
                _ => {}
            } }
            let time = |ms: u64| format!("{}m{:02}s", ms / 60_000, ms / 1000 % 60);
            let mut set_out: Vec<&Aim> = p.aims.iter().filter(|a| ends.contains_key(&a.name) || log.iter().any(|e| e["event"] == "turn" && e["ask"] == a.name.as_str())).collect();
            if set_out.is_empty() && ends.is_empty() { println!("{f}: no goal block was set out for in this run ({steps} steps)"); }
            set_out.dedup_by_key(|a| a.name.clone());
            for (name, e) in &ends { if !p.aims.iter().any(|a| a.name == *name) { println!("goal {name}   {}   {}", e["state"].as_str().unwrap_or("?").to_uppercase(), e["why"].as_str().unwrap_or("")) } }
            for a in set_out {
                let e = ends.get(&a.name);
                let state = e.map_or("NOT DONE".to_string(), |e| e["state"].as_str().unwrap_or("?").to_uppercase());
                let (s, k, m) = e.map_or((steps, tokens, ms), |e| (e["steps"].as_u64().unwrap_or(0), e["tokens"].as_u64().unwrap_or(0), e["ms"].as_u64().unwrap_or(0)));
                let got = a.gives.iter().filter(|g| at.contains_key(&g.0)).count();
                let mut lim = vec![format!("{s} of {} steps", a.steps)];
                lim.push(a.ms.map_or(time(m), |n| format!("{} of {}", time(m), time(n))));
                lim.push(a.tokens.map_or(format!("{k} tokens"), |n| format!("{k} of {n} tokens")));
                println!("goal {}   {state}{}   {}", a.name, if a.gives.is_empty() { String::new() } else { format!("   {got} of {} results", a.gives.len()) }, lim.join(" · "));
                for (g, _) in &a.gives { match at.get(g) { Some((v, n)) => println!("  {g:12} {v}   accepted at step {n}"), None => println!("  {g:12} (open)") } }
                if let Some(w) = e.and_then(|e| e["why"].as_str()).filter(|w| !w.is_empty()) { println!("  {w}") }
                if e.is_none() && !ended { println!("  stopped at step {steps}: the run was cut short. Carry on with: tacit run {file} --resume {f}") }
            }
        }
        "replay" => {
            let mut bad = 0;
            let (logs, file): (Vec<&String>, _) = if pos.len() == 3 && pos[2].ends_with(".tac") { (vec![f], Some(pos[2].clone())) } else { (pos[1..].iter().collect(), None) };
            for l in &logs {
                let rec = read_log(l).unwrap_or_else(|e| die(&e));
                let h = rec.first().cloned().unwrap_or_else(|| die(&format!("{l}: empty recording")));
                let name = file.clone().unwrap_or_else(|| h["program"].as_str().unwrap_or("").into());
                let (_, p) = load(&name); if !report(&name, &p, true) { exit(1) }
                let model = Model::Replay(rec.iter().filter(|e| e["event"] == "turn").cloned().collect());
                let x = Extra { past: rec.iter().filter(|e| e["event"] == "file" || e["event"] == "act").cloned().collect(), replay: true, by: h["by"].clone(), kernel: h["kernel"].as_u64().unwrap_or(1), fork: h["fork"].clone(), planning: h["planning"] == true, approved: h["approved"].as_array().into_iter().flatten().filter_map(|a| a.as_str().map(String::from)).collect(), ..Extra::default() };
                let (log, r, res) = record(h["program"].as_str().unwrap_or(""), &p, model, policy(h["policy"].as_str().unwrap_or("cards")), h["plan"].clone(), PathBuf::from(h["data"].as_str().unwrap_or(".")), x).unwrap_or_else(|e| die(&e));
                if logs.len() == 1 { r.outcomes.iter().for_each(show) }
                // Text form: a number survives a round trip through JSON only as text.
                let differs = (0..rec.len().max(log.len())).find(|&i| rec.get(i).map(|v| v.to_string()) != log.get(i).map(|v| v.to_string()));
                match (differs, res) {
                    (None, _) => if logs.len() == 1 { println!("  replayed exactly, no model used") },
                    // Cut short: everything up to where it stops must still match.
                    (Some(i), _) if i >= rec.len() - 1 && rec.last().is_some_and(|e| e["event"] != "end") => { bad += 1; eprintln!("{l}: unfinished; its first {} events replay exactly. Carry on with --resume", rec.len()) }
                    (_, Err(e)) if e.starts_with("DIVERGED") => { bad += 1; eprintln!("{l}: stopped: {e}") }
                    (Some(i), _) => { bad += 1; eprintln!("{l}: DIVERGED at event {i}: recorded {}, now {}", rec.get(i).map_or("nothing".into(), |v| clip(&v.to_string(), 160)), log.get(i).map_or("nothing".into(), |v| clip(&v.to_string(), 160))) }
                }
            }
            if logs.len() > 1 { println!("{} of {} recordings replayed exactly, no model used", logs.len() - bad, logs.len()) }
            if bad > 0 { exit(1) }
        }
        "id" => { let (id, parts) = compare::identity(&load(f).1); println!("{id}"); for (k, n, h) in parts { println!("  {} {k} {n}", &h[..16]) } }
        "compare" => {
            let v = compare::compare(&load(f).1, &load(pos.get(2).unwrap_or_else(|| die("compare FILE FILE2"))).1);
            if o("json").is_some() { println!("{v}"); return }
            println!("{}", if v["same"] == true { "the same language" } else { "two different languages" });
            for c in v["changes"].as_array().unwrap() { let l = |k: &str| c[k].as_array().into_iter().flatten().filter_map(|x| x.as_str()).collect::<Vec<_>>().join(", "); println!("  {} {} {}{}{}\n      {}", c["change"].as_str().unwrap(), c["kind"].as_str().unwrap(), c["name"].as_str().unwrap(), if l("what").is_empty() { String::new() } else { format!(": {}", l("what")) }, if l("uses").is_empty() { String::new() } else { format!(" (built from {})", l("uses")) }, clip(c["says"].as_str().unwrap_or(""), 160)) }
        }
        "without" => { let (p, gone) = compare::without(&load(f).1, pos.get(2).unwrap_or_else(|| die("without FILE WORD"))).unwrap_or_else(|e| die(&e)); eprintln!("removed: {}", gone.join(", ")); print!("{}", syntax::show(&p)) }
        "call" => {
            let (_, p) = load(f); let t = p.tools.iter().find(|t| Some(&t.name) == pos.get(2)).unwrap_or_else(|| die("call FILE WORD [ARG..]: no such word"));
            if !t.looks() { die("only tools that look can be called this way") }
            if pos.len() - 3 != t.params.len() { die(&format!("{} takes {} value(s)", t.name, t.params.len())) }
            let mut w = world::World::open(&dir(f), None, vec![], true).unwrap_or_else(|e| die(&e));
            w.words = p.tools.iter().filter(|t| t.twin.is_some()).cloned().collect();
            let d = w.act(t, &t.params.iter().map(|x| x.0.clone()).zip(pos[3..].iter().cloned()).collect(), false).unwrap_or_else(|e| die(&e));
            println!("{}", d.output); drop(w); if !d.ok { exit(1) }
        }
        "attack" => {
            let (_, p) = load(f); report(f, &p, true); let mut w = world::World::open(&dir(f), None, vec![], true).unwrap_or_else(|e| die(&e)); w.words = p.tools.iter().filter(|t| t.twin.is_some()).cloned().collect();
            let names: Vec<String> = p.tools.iter().filter(|t| t.gives.is_some() && (pos.len() < 3 || pos[2..].contains(&t.name))).map(|t| t.name.clone()).collect(); if names.is_empty() { die("attack FILE [WORD..]: no such word with a signature") }
            let start: Value = o("start").map_or(json!([]), |s| serde_json::from_str(s).unwrap_or_else(|e| die(&format!("--start: {e}")))); let tries = o("tries").map_or(400u32, |n| n.parse().unwrap_or_else(|_| die("--tries N")));
            let mut bad = false; let mut all = vec![];
            for n in &names {
                let a = w.attack(n, &start, tries).unwrap_or_else(|e| json!({"word": n, "error": e})); bad |= a["error"].is_string() || a["broke"].is_object();
                if o("json").is_none() { println!("{}", world::attacked(&a)) } all.push(a);
            }
            if o("json").is_some() { println!("{}", json!(all)) } drop(w); if bad { exit(1) }
        }
        "grown" => { let (_, p) = load(f); print!("{}", syntax::show(&reach::grown(&p, &read_log(pos.get(2).unwrap_or_else(|| die("grown FILE LOG"))).unwrap_or_else(|e| die(&e))).unwrap_or_else(|e| die(&e)))) }
        "why" => {
            let rec = read_log(f).unwrap_or_else(|e| die(&e));
            let h = rec.first().cloned().unwrap_or_else(|| die("empty recording"));
            let (_, p) = load(h["program"].as_str().unwrap_or(""));
            if h["by"]["program"].as_str().is_some_and(|i| i != grow::id(&syntax::show(&p))) { die("the program has changed since this was recorded") }
            // Replaying it fills in what each step rested on, and proves the recording is whole.
            let of = |k: &[&str]| rec.iter().filter(|e| k.contains(&e["event"].as_str().unwrap_or(""))).cloned().collect::<Vec<_>>();
            let x = Extra { past: of(&["file", "act"]), replay: true, kernel: h["kernel"].as_u64().unwrap_or(1), approved: h["approved"].as_array().into_iter().flatten().filter_map(|a| a.as_str().map(String::from)).collect(), ..Extra::default() };
            let (log, _, res) = record("", &p, Model::Replay(of(&["turn"]).into()), policy(h["policy"].as_str().unwrap_or("cards")), h["plan"].clone(), PathBuf::from("."), x).unwrap_or_else(|e| die(&e));
            if let Err(e) = res { if rec.last().is_some_and(|e| e["event"] == "end") { die(&e) } }
            let s = why::why(&reach::grown(&p, &log).unwrap_or_else(|e| die(&e)), &log, pos.get(2).map(|s| s.as_str())).unwrap_or_else(|e| die(&e));
            if o("json").is_some() { println!("{}", s.json) } else { print!("{}", s.text) }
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
        "evolve" | "propose" => {
            let need = |k: &str| o(k).unwrap_or_else(|| die(&format!("--{k} is required"))).to_string();
            let list = |k: &str| need(k).split(',').map(String::from).collect::<Vec<_>>();
            let (_, p) = load(f); if !report(f, &p, true) { exit(1) }
            let lab = grow::Lab { goals: goals(pos.get(2).unwrap_or_else(|| die("evolve FILE GOALS"))), cases: need("cases").into(), want: need("want").into(), out: if pos[0] == "propose" { PathBuf::new() } else { need("out").into() }, url: if pos[0] == "propose" { String::new() } else { need("model") }, learn: list("learn"), confirm: o("confirm").map_or(vec![], |_| list("confirm")), generations: o("generations").and_then(|s| s.parse().ok()).unwrap_or(8),
                suggest: o("suggest").map_or(vec![], |f| read_log(f).unwrap_or_else(|e| die(&e))) };
            if lab.learn.iter().any(|c| lab.confirm.contains(c)) { die("an incident cannot be used both to learn and to confirm") }
            if pos[0] == "propose" { lab.preview(f) } else { lab.grow(f) }.unwrap_or_else(|e| die(&e));
        }
        "undo" => println!("{}", grow::undo(Path::new(f)).unwrap_or_else(|e| die(&e))),
        "report" => { let r = grow::report(Path::new(f)).unwrap_or_else(|e| die(&e)); grow::put(&Path::new(f).join("report.md"), &r).unwrap_or_else(|e| die(&e)); print!("{r}") }
        _ => { println!("{HELP}"); exit(2) }
    }
}
