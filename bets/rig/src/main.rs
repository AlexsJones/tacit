//! The rig for the bets.   rig check | rig write OUT [tacit|python] | rig judge OUT
#[allow(dead_code)] #[path = "../../../src/rules.rs"] mod rules;
mod claude; mod plain; mod lead; mod helps; mod key; mod books; mod set_a; mod set_b; mod set_c; mod hidden; mod find; mod paid; mod join; mod evolve; mod race; mod serve;
use serde_json::{json, Value}; use std::{collections::BTreeMap, fs, io::Write, path::{Path, PathBuf}, process::{Command, Stdio}, sync::{atomic::{AtomicUsize, Ordering}, Mutex}, time::Instant};
const HOME: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/..");
fn read(f: &str) -> String { fs::read_to_string(format!("{HOME}/{f}")).unwrap() }
fn want(b: &books::Book, v: &[i64]) -> BTreeMap<String, String> { b.people.iter().zip(v).map(|(p, x)| (p.to_string(), books::cash(*x))).collect() }
fn got(v: &Value) -> Option<BTreeMap<String, String>> { Some(v.as_object()?.iter().map(|(k, v)| (k.clone(), v.as_str().unwrap_or("").into())).collect()) }
fn tacit(p: &str, d: &Path) -> Result<Value, String> { let p = rules::parse(p)?; rules::Run::new(d, &json!({}))?.run(&p) }
const N: u64 = 60;
/// Sixty random books, written out. Practice books start at 100, the ones that decide at 200.
pub fn shelf_dir(from: u64) -> PathBuf { std::env::temp_dir().join(format!("tacit-bet-books-{from}{}", books::world())) }
fn shelf(from: u64) -> (PathBuf, Vec<books::Book>) {
    let d = shelf_dir(from); let b: Vec<_> = (from..from + N).map(books::make).collect(); for (i, b) in b.iter().enumerate() { b.write(&d.join(format!("{i:02}"))) } (d, b)
}
/// Runs somebody's Python on every book at once, in a box with no network and nothing to change.
fn python(code: &str, d: &Path) -> Result<Vec<Value>, String> {
    let run = format!("import sys, json, os\nsrc = sys.argv[1]\nns = {{'__name__': 'w'}}\nexec(compile(src, 'code', 'exec'), ns)\nfor i in range({N}):\n    os.chdir(f'/books/{{i:02}}')\n    print(json.dumps({{k: f'{{v:.2f}}' for k, v in ns['close']().items()}}))\n");
    let o = Command::new("timeout").args(["-k", "2", "60", "bwrap", "--ro-bind", "/usr", "/usr", "--symlink", "usr/bin", "/bin", "--symlink", "usr/lib64", "/lib64", "--symlink", "usr/lib", "/lib", "--proc", "/proc", "--dev", "/dev", "--tmpfs", "/tmp", "--ro-bind"]).arg(d).args(["/books", "--unshare-all", "--die-with-parent", "--new-session", "--clearenv", "--setenv", "PATH", "/usr/bin", "--", "python3", "-c", &run, code]).output().map_err(|e| e.to_string())?;
    let v: Vec<Value> = String::from_utf8_lossy(&o.stdout).lines().filter_map(|l| serde_json::from_str(l).ok()).collect();
    if v.len() == N as usize { Ok(v) } else { Err(String::from_utf8_lossy(&o.stderr).lines().last().unwrap_or("nothing was printed").into()) }
}
/// Runs a worker's own Python once, in the same kind of box: the months and their right balances to read under /books, the best program as `best` to import, nothing to change, no network, 60 seconds. Gives what it printed.
fn script(code: &str, d: &Path, work: &Path) -> String {
    let o = Command::new("timeout").args(["-k", "2", "60", "bwrap", "--ro-bind", "/usr", "/usr", "--symlink", "usr/bin", "/bin", "--symlink", "usr/lib64", "/lib64", "--symlink", "usr/lib", "/lib", "--proc", "/proc", "--dev", "/dev", "--tmpfs", "/tmp", "--ro-bind"]).arg(d).args(["/books", "--ro-bind"]).arg(work).args(["/work", "--chdir", "/books", "--unshare-all", "--die-with-parent", "--new-session", "--clearenv", "--setenv", "PATH", "/usr/bin", "--setenv", "PYTHONPATH", "/work", "--setenv", "PYTHONDONTWRITEBYTECODE", "1", "--", "python3", "-c", code]).output();
    let o = match o { Ok(o) => o, Err(e) => return format!("it could not be run: {e}") }; let mut t: String = String::from_utf8_lossy(&o.stdout).chars().take(4000).collect(); if String::from_utf8_lossy(&o.stdout).chars().count() > 4000 { t += "\n... (cut off after 4,000 characters)" } if !o.status.success() { let e = String::from_utf8_lossy(&o.stderr); let e: Vec<&str> = e.lines().collect(); t += &format!("\nIt stopped with an error{}:\n{}", if o.status.code() == Some(124) { " (60 seconds were over)" } else { "" }, e[e.len().saturating_sub(6)..].join("\n")) } if t.trim().is_empty() { t = "(nothing was printed)".into() } t
}
/// Asks the local model, or DeepSeek if the environment says DEEPSEEK=1. Gives the answer, the tokens it wrote, and the seconds it took.
fn model(talk: &Value, seed: u64, heat: f64, most: u64) -> Result<(String, u64, f64), String> { if claude::on() { return claude::model(talk) } if serve::on() { return serve::model(talk, heat) } if paid::on() { return paid::model(talk, heat, most) }
    let body = json!({"messages": talk, "temperature": heat, "seed": seed, "max_tokens": most, "chat_template_kwargs": {"enable_thinking": false}}); let t = Instant::now();
    let mut c = Command::new("curl").args(["-sS", "-m", "300", "-H", "Content-Type: application/json", "-d", "@-", "http://127.0.0.1:8124/v1/chat/completions"]).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().map_err(|e| e.to_string())?;
    c.stdin.take().unwrap().write_all(body.to_string().as_bytes()).map_err(|e| e.to_string())?; let o = c.wait_with_output().map_err(|e| e.to_string())?; let v: Value = serde_json::from_slice(&o.stdout).map_err(|e| e.to_string())?;
    Ok((v["choices"][0]["message"]["content"].as_str().ok_or(v.to_string())?.into(), v["usage"]["completion_tokens"].as_u64().unwrap_or(0), t.elapsed().as_secs_f64()))
}
/// The last block of code in a reply.
fn block(s: &str) -> Option<String> { let p: Vec<&str> = s.split("```").collect(); (p.len() > 2).then(|| p[(p.len() - 1) / 2 * 2 - 1]).and_then(|b| b.split_once('\n')).map(|x| x.1.to_string()) }
const SAME: &str = "Every percentage is rounded to the nearest penny. \"This month\" is the month of the month end, and invoices and payments dated after the month end do not count for anything. `full` is an invoice's amount in pounds, and `left` is what is left on it.";
fn ask(arm: &str, says: &str) -> String {
    let files = "The files: period.txt, customers.csv (customer), invoices.csv (invoice, customer, date, kind, currency, amount), bank.csv (date, invoice, amount) with the payments in pounds, and rates.csv (date, currency, pounds).";
    let job = format!("This company has one more house rule:\n\n{says}\n\n{SAME}\n\nAdd the rule, and change nothing else that the program does. Think it through in a few short lines. Then give the complete new program in one code block.");
    if arm == "tacit" { format!("{}\n\nTHE PROGRAM NOW, which works out what each customer owes at the month end\n```tacit\n{}```\n{files}\n\n{job}", read("02-write/RULES.md"), read("02-write/base.tacit")) }
    else { format!("THE PROGRAM NOW, which works out what each customer owes at the month end\n```python\n{}```\n{files}\n\n{job} It must still define `close()`, use only the standard library, and not run anything by itself.", read("02-write/base.py")) }
}
fn gold(r: &set_a::Rule) -> String { read("02-write/base.tacit").replace("    owed[customer] += left", &format!("    {}\n    owed[customer] += left", r.tacit.0)).replace("give owed", &format!("{}\ngive owed", r.tacit.1)).replace("total owed for each customer in customers", "total owed for each customer in customers\ntotal n for each customer in customers\ntotal spent for each customer in customers\ntotal extra for each customer in customers") }
fn judge(arm: &str, code: &str, r: &set_a::Rule, d: &Path, b: &[books::Book]) -> (usize, String) {
    let out: Result<Vec<Value>, String> = if arm == "tacit" { (0..b.len()).map(|i| tacit(code, &d.join(format!("{i:02}")))).collect() } else { python(code, d) };
    match out { Err(e) => (0, format!("did not run: {e}")), Ok(v) => { let y: Vec<bool> = v.iter().zip(b).map(|(v, b)| got(v) == Some(want(b, &(r.right)(b)))).collect(); let n = y.iter().filter(|y| **y).count(); (n, if n == b.len() { "right".into() } else { let i = y.iter().position(|y| !y).unwrap(); let (g, w) = (got(&v[i]).unwrap_or_default(), want(&b[i], &(r.right)(&b[i]))); let c = w.iter().find(|(k, x)| g.get(*k) != Some(x)).map(|(k, x)| format!("{k}: {} and not {x}", g.get(k).cloned().unwrap_or("nothing".into()))).unwrap_or_default(); format!("wrong on {} of {} books, first on {i:02}, {c}", b.len() - n, b.len()) }) } }
}
/// What the agent is told after a try that was not right: the error, or one practice month where it is wrong.
fn feedback(arm: &str, code: Option<String>, r: &set_a::Rule, d: &Path, b: &[books::Book]) -> Option<String> {
    let end = "\n\nFind the mistake, and think it through in a few short lines. Then give the complete corrected program in one code block."; let Some(code) = code else { return Some(format!("There is no code block in your answer.{end}")) };
    let out: Result<Vec<Value>, String> = if arm == "tacit" { (0..b.len()).map(|i| tacit(&code, &d.join(format!("{i:02}")))).collect() } else { python(&code, d) };
    let v = match out { Err(e) => return Some(format!("Your program does not run. The error is:\n{e}{end}")), Ok(v) => v }; let bad: Vec<usize> = (0..b.len()).filter(|i| got(&v[*i]) != Some(want(&b[*i], &(r.right)(&b[*i])))).collect(); let i = *bad.first()?;
    let (k, g, w) = (&b[i], got(&v[i]).unwrap_or_default(), (r.right)(&b[i])); let mut s = format!("Your program runs, but it is wrong in {} of {} practice months. One of them, with the month end {}:\n", bad.len(), b.len(), books::iso(k.end));
    for (n, (p, w)) in k.people.iter().zip(&w).enumerate().filter(|(_, (p, w))| g.get(**p) != Some(&books::cash(**w))).take(3) {
        s += &format!("\n{p}: your program says {}, and the right balance is {}. Their invoices and payments up to the month end:\n", g.get(*p).map_or("nothing", |x| x), books::cash(*w));
        for i in k.due().filter(|i| i.who == n) { s += &format!("- {} dated {}, kind {}, {} {}{}; paid: {}\n", i.n, books::iso(i.day), i.kind, i.cur, books::cash(i.amount), if i.cur == "GBP" { String::new() } else { format!(" = {} pounds", books::cash(k.pounds(i))) }, { let p: Vec<String> = k.paid(i).iter().map(|p| format!("{} on {}", books::cash(p.1), books::iso(p.0))).collect(); if p.is_empty() { "nothing".into() } else { p.join(", ") } }) }
    }
    Some(s + end)
}
/// The last code in a talk, and how many tries it took.
fn last(f: &Path) -> Option<(Option<String>, usize)> { let v: Value = serde_json::from_str(&fs::read_to_string(f).ok()?).ok()?; let a: Vec<&str> = v.as_array()?.iter().filter(|m| m["role"] == "assistant").filter_map(|m| m["content"].as_str()).collect(); Some((block(a.last()?), a.len())) }
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    match a.first().map(|s| s.as_str()) {
        Some("ask") => return evolve::ask(), /* rig account OUT: what a swarm with Tacit did, step by step, and where it stood still. From its own log, so it shows nothing that the swarm could not see */ Some("account") => return lead::account(&a[1]), /* rig effort-look FROM OUT: asks the model. The first question of each side from the rehearsal in FROM, at each reasoning effort: does a worker finish its answer? */ Some("effort-look") => return lead::effort_look(&a[1], &a[2]), /* rig improve N DRAW OUT: the main agent gets the program that there is, with the accounts of its runs, and writes a changed one. It is tried out with workers that pretend, on the past months of company DRAW. No worker is asked */ Some("improve") => return lead::improve(a[1].parse().unwrap(), a[2].parse().unwrap(), &a[3]), /* rig verdict OUT "20 40" "31 32 33 34 35" TACIT-SIDE PLAIN-SIDE [ALONE-SIDE]: bet 3 decided from the result files */ Some("verdict") => std::process::exit(lead::verdict(&a[1], &a[2], &a[3], &a[4], &a[5], a.get(6).map(|x| x.as_str()))), Some("race-doctor") => std::process::exit(!race::doctor() as i32), Some("race-check") => std::process::exit(!race::check(&a[1]) as i32), Some("race-draw") => return race::draw(&a[1]), Some("race-report") => return race::report(&a[1], &a[2]), Some("helps-practice") => { for n in [5, 10, 20, 40] { helps::practice(n, 40) } return } Some("helps-look") => return helps::look(a[1].parse().unwrap(), 200), Some("helps-tune") => return helps::tune(a[1].parse().unwrap(), a[2].parse().unwrap()), Some("helps-simple") => return helps::simple(a[1].parse().unwrap(), a[2].parse().unwrap()), Some("helps-weigh") => return helps::weighing(a[1].parse().unwrap(), a[2].parse().unwrap()), Some("lead") => return lead::lead(&a[1], &a[2]), Some("lead-judge") => return lead::judge(&a[1]), Some("half") => return lead::half(&a[1]), Some("pool") => return lead::pool_left(), Some("conditions") => return lead::conditions(&a[1]), Some("old") => return lead::old(), Some("facts") => return lead::facts(&a[1], &a[2]), Some("peel") => return lead::peel(&a[1], &a[2]), Some("whole") => return lead::whole(&a[1]), Some("many") => return lead::many(a[1].parse().unwrap(), a[2].parse().unwrap()), Some("readings") => return lead::readings(a[1].parse().unwrap(), a[2].parse().unwrap()), Some("tangled") => return lead::tangled(a[1].parse().unwrap(), a[2].parse().unwrap(), &a[3]), Some("plain-whole") => return plain::whole(&a[1]), Some("plain") => return plain::plain(a[1].parse().unwrap(), a[2].parse().unwrap(), &a[3]), Some("crowd") => return lead::crowd(a.get(1).map_or(6, |x| x.parse().unwrap())), Some("proof-look") => return lead::proof_look(a[1].parse().unwrap(), a[2].parse().unwrap(), &a[3]), Some("marks") => return lead::marks(), Some("lead-show") => return lead::show(), Some("big") => { let (d, r, _) = lead::big(a[1].parse().unwrap(), a[2].parse().unwrap()); println!("{}", d.display()); for r in r { println!("{} {}", r.id, r.says) } return } Some("lead-brief") => return lead::brief(), Some("helps-found") => return helps::found(20), Some("helps-early") => return helps::early(a[1].parse().unwrap()), Some("helps-judge") => return helps::judge(&a[1], a[2].parse().unwrap()), Some("helps-weights") => return helps::weights(a[1].parse().unwrap(), a[2].parse().unwrap()), Some("helps-ceiling") => return helps::ceiling(a[1].parse().unwrap(), a[2].parse().unwrap()), Some("key-size") => return key::size(a.get(1).and_then(|n| n.parse().ok()).unwrap_or(20)), Some("key") => std::process::exit(!key::key(a.get(1).and_then(|n| n.parse().ok()).unwrap_or(100)) as i32),
        // rig race SEED|rehearsal OUT. 7 means that the server went away: the same command carries on
        Some("race") => { let ok = race::race(&a[1], &a[2]); race::report(&a[1], &a[2]); std::process::exit(if ok { 0 } else { 7 }) } _ => {} }
    let set = std::env::var("SET").unwrap_or("a".into()); let rules: &[set_a::Rule] = match set.as_str() { "a" => &set_a::RULES, "b" => &set_b::RULES, "c" => &set_c::RULES, _ => panic!("no such set") };
    let (d, b) = shelf(std::env::var("BOOKS").ok().and_then(|s| s.parse().ok()).unwrap_or(if set == "a" || set == "b" { 0 } else { 200 }));
    match a.first().map(|s| s.as_str()) {
        Some("find-check") => find::check(),
        Some("find-brief") => println!("{}", find::brief(&find::months(300, &hidden::FIRST[a[1].parse::<usize>().unwrap()]))),
        Some("find") => { let out = PathBuf::from(&a[1]); let r = &find::list(); find::find(r, &out, 1200.0); find::fresh(r, &out, 600.0); find::decide(r, &out); if paid::on() { println!("spent so far: ${:.3}", paid::spent()) } }
        Some("find-rehearse") => { let out = PathBuf::from(&a[1]); find::find(&hidden::REHEARSAL, &out, 180.0); find::fresh(&hidden::REHEARSAL, &out, 60.0); find::decide(&hidden::REHEARSAL, &out) }
        // Only the search, and only for the rules named: rig find-only OUT 3.24,4.18
        Some("find-only") => { let all = find::list(); let r: Vec<_> = all.into_iter().filter(|r| a[2].split(',').any(|x| x == r.id)).collect(); find::find(&r, &PathBuf::from(&a[1]), 600.0); println!("spent so far: ${:.3}", paid::spent()) }
        // rig evolve SEED OUT FROM, then rig evolve-judge OUT FROM
        Some("evolve-replay") => std::process::exit(!evolve::replay(&a[1]) as i32), Some("evolve") => evolve::evolve(&a[1], &a[2], a[3].parse().unwrap()), Some("evolve-judge") => evolve::judge(&a[1], a[2].parse().unwrap()),
        Some("join-crowd") => join::crowd(),
        Some("join-check") => join::check(),
        // rig join SEED PAIRS [SKIP]
        Some("join") => join::join(a[1].parse().unwrap(), a[2].parse().unwrap(), a.get(3).and_then(|s| s.parse().ok()).unwrap_or(0)),
        Some("spent") => println!("${:.4}", paid::spent()),
        Some("find-decide") => find::decide(&find::list(), &PathBuf::from(&a[1])),
        Some("check") => {
            let base = read("02-write/base.tacit"); let py = python(&read("02-write/base.py"), &d).unwrap();
            let same = (0..b.len()).filter(|i| { let w = Some(want(&b[*i], &b[*i].plain())); got(&tacit(&base, &d.join(format!("{i:02}"))).unwrap()) == w && got(&py[*i]) == w }).count(); println!("the two starting programs agree with the right answers on {same} of {} books", b.len());
            for r in rules { let hit: usize = b.iter().map(|b| b.plain().iter().zip((r.right)(b)).filter(|(x, y)| **x != *y).count()).sum(); let (_, s) = judge("tacit", &gold(r), r, &d, &b); println!("{:5} changes {hit:3} of {} balances   by hand in Tacit: {s}", r.id, b.len() * 6) }
        }
        Some("write") => {
            let out = PathBuf::from(&a[1]); fs::create_dir_all(&out).unwrap(); let t = Instant::now(); let log = Mutex::new(fs::OpenOptions::new().create(true).append(true).open(out.join("log.jsonl")).unwrap());
            let jobs: Vec<(&str, usize)> = ["tacit", "python"].into_iter().filter(|x| a.get(2).is_none_or(|y| y == x)).flat_map(|x| (0..rules.len()).map(move |i| (x, i))).collect(); let next = AtomicUsize::new(0);
            std::thread::scope(|s| for _ in 0..4 { s.spawn(|| loop {
                let Some((arm, i)) = jobs.get(next.fetch_add(1, Ordering::Relaxed)) else { break }; let f = out.join(format!("{arm}-{}.md", rules[*i].id)); if f.exists() { continue }
                match model(&json!([{"role": "user", "content": ask(arm, rules[*i].says)}]), 1, 0.0, 3000) { Ok((s, n, t)) => { fs::write(&f, &s).unwrap(); writeln!(log.lock().unwrap(), "{}", json!({"arm": arm, "rule": rules[*i].id, "tokens": n, "seconds": t})).unwrap() } Err(e) => eprintln!("{arm} {}: {e}", rules[*i].id) }
            }); }); println!("{:.0} seconds", t.elapsed().as_secs_f64());
        }
        Some("tries") => {
            let out = PathBuf::from(&a[1]); fs::create_dir_all(&out).unwrap(); let (pd, pb) = shelf(100); let t = Instant::now(); let limit: f64 = a[2].parse().unwrap(); let log = Mutex::new(fs::OpenOptions::new().create(true).append(true).open(out.join("log.jsonl")).unwrap());
            let jobs: Vec<(&str, usize)> = (0..rules.len()).flat_map(|i| [("tacit", i), ("python", i)]).collect(); let next = AtomicUsize::new(0);
            std::thread::scope(|s| for _ in 0..4 { s.spawn(|| 'job: loop {
                let Some((arm, i)) = jobs.get(next.fetch_add(1, Ordering::Relaxed)) else { break }; let r = &rules[*i]; let f = out.join(format!("{arm}-{}.json", r.id)); if f.exists() { continue }
                let mut talk = vec![json!({"role": "user", "content": ask(arm, r.says)})];
                for k in 1..=3 {
                    if t.elapsed().as_secs_f64() > limit { eprintln!("out of time before try {k} of {arm} {}", r.id); if k == 1 { continue 'job } else { break } }
                    let (s, n, sec) = match model(&json!(talk), 1, 0.0, 3000) { Ok(x) => x, Err(e) => { eprintln!("{arm} {}: {e}", r.id); continue 'job } };
                    let say = feedback(arm, block(&s), r, &pd, &pb); talk.push(json!({"role": "assistant", "content": s})); writeln!(log.lock().unwrap(), "{}", json!({"arm": arm, "rule": r.id, "try": k, "tokens": n, "seconds": sec, "practice": say.as_deref().map_or("right", |s| s.split("\n\n").next().unwrap())})).unwrap();
                    match say { Some(m) if k < 3 => talk.push(json!({"role": "user", "content": m})), _ => break }
                }
                if talk.last().unwrap()["role"] == "user" { talk.pop(); } fs::write(&f, serde_json::to_string_pretty(&talk).unwrap()).unwrap()
            }); }); println!("{:.0} seconds", t.elapsed().as_secs_f64());
        }
        // What an agent would be told if it handed back the starting program, and what it would be told if it was right.
        Some("told") => { let (pd, pb) = shelf(100); for (arm, f) in [("tacit", "base.tacit"), ("python", "base.py")] { println!("=== {arm}\n{}\n", feedback(arm, Some(read(&format!("02-write/{f}"))), &rules[4], &pd, &pb).unwrap()) } println!("=== all twenty right ones pass: {}", rules.iter().all(|r| feedback("tacit", Some(gold(r)), r, &pd, &pb).is_none())); println!("=== {}", feedback("tacit", Some("let x = set()".into()), &rules[4], &pd, &pb).unwrap()) }
        Some("decide") => {
            let out = PathBuf::from(&a[1]); for arm in ["tacit", "python"] {
                let (mut n, mut at) = (0, [0; 4]); for r in rules { let Some((c, k)) = last(&out.join(format!("{arm}-{}.json", r.id))) else { println!("{arm:6} {:5} no answer", r.id); continue }; let (y, why) = c.map_or((0, "no code in the reply".into()), |c| judge(arm, &c, r, &d, &b)); if y == b.len() { n += 1; at[k] += 1 } println!("{arm:6} {:5} after {k}: {why}", r.id) }
                println!("{arm}: {n} of {} right, of which {} at the first try, {} at the second, {} at the third\n", rules.len(), at[1], at[2], at[3])
            }
        }
        Some("judge") => {
            let out = PathBuf::from(&a[1]); for arm in ["tacit", "python"] {
                let mut n = 0; for r in rules { let Ok(s) = fs::read_to_string(out.join(format!("{arm}-{}.md", r.id))) else { continue }; let (k, why) = block(&s).map_or((0, "no code in the reply".into()), |c| judge(arm, &c, r, &d, &b)); n += (k == b.len()) as usize; println!("{arm:6} {:5} {why}", r.id) }
                println!("{arm}: {n} of {} right first time\n", rules.len())
            }
        }
        _ => println!("rig check | write OUT [tacit|python] | judge OUT"),
    }
}
