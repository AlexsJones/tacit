//! The rig for the bets.   rig check | rig write OUT [tacit|python] | rig judge OUT
#[allow(dead_code)] #[path = "../../../src/rules.rs"] mod rules;
mod books; mod set_a; mod set_b;
use serde_json::{json, Value}; use std::{collections::BTreeMap, fs, io::Write, path::{Path, PathBuf}, process::{Command, Stdio}, sync::{atomic::{AtomicUsize, Ordering}, Mutex}, time::Instant};
const HOME: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/..");
fn read(f: &str) -> String { fs::read_to_string(format!("{HOME}/{f}")).unwrap() }
fn want(b: &books::Book, v: &[i64]) -> BTreeMap<String, String> { b.people.iter().zip(v).map(|(p, x)| (p.to_string(), books::cash(*x))).collect() }
fn got(v: &Value) -> Option<BTreeMap<String, String>> { Some(v.as_object()?.iter().map(|(k, v)| (k.clone(), v.as_str().unwrap_or("").into())).collect()) }
fn tacit(p: &str, d: &Path) -> Result<Value, String> { let p = rules::parse(p)?; rules::Run::new(d, &json!({}))?.run(&p) }
const N: u64 = 60;
fn shelf() -> (PathBuf, Vec<books::Book>) {
    let d = std::env::temp_dir().join("tacit-bet-books"); let b: Vec<_> = (0..N).map(books::make).collect(); for (i, b) in b.iter().enumerate() { b.write(&d.join(format!("{i:02}"))) } (d, b)
}
/// Runs somebody's Python on every book at once, in a box with no network and nothing to change.
fn python(code: &str, d: &Path) -> Result<Vec<Value>, String> {
    let run = format!("import sys, json, os\nsrc = sys.argv[1]\nns = {{'__name__': 'w'}}\nexec(compile(src, 'code', 'exec'), ns)\nfor i in range({N}):\n    os.chdir(f'/books/{{i:02}}')\n    print(json.dumps({{k: f'{{v:.2f}}' for k, v in ns['close']().items()}}))\n");
    let o = Command::new("timeout").args(["-k", "2", "60", "bwrap", "--ro-bind", "/usr", "/usr", "--symlink", "usr/bin", "/bin", "--symlink", "usr/lib64", "/lib64", "--symlink", "usr/lib", "/lib", "--proc", "/proc", "--dev", "/dev", "--tmpfs", "/tmp", "--ro-bind"]).arg(d).args(["/books", "--unshare-all", "--die-with-parent", "--new-session", "--clearenv", "--setenv", "PATH", "/usr/bin", "--", "python3", "-c", &run, code]).output().map_err(|e| e.to_string())?;
    let v: Vec<Value> = String::from_utf8_lossy(&o.stdout).lines().filter_map(|l| serde_json::from_str(l).ok()).collect();
    if v.len() == N as usize { Ok(v) } else { Err(String::from_utf8_lossy(&o.stderr).lines().last().unwrap_or("nothing was printed").into()) }
}
fn model(q: &str, seed: u64) -> Result<(String, u64, f64), String> {
    let body = json!({"messages": [{"role": "user", "content": q}], "temperature": 0.0, "seed": seed, "max_tokens": 3000, "chat_template_kwargs": {"enable_thinking": false}}); let t = Instant::now();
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
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect(); let (d, b) = shelf(); let rules: &[set_a::Rule] = if std::env::var("SET").as_deref() == Ok("b") { &set_b::RULES } else { &set_a::RULES };
    match a.first().map(|s| s.as_str()) {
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
                match model(&ask(arm, rules[*i].says), 1) { Ok((s, n, t)) => { fs::write(&f, &s).unwrap(); writeln!(log.lock().unwrap(), "{}", json!({"arm": arm, "rule": rules[*i].id, "tokens": n, "seconds": t})).unwrap() } Err(e) => eprintln!("{arm} {}: {e}", rules[*i].id) }
            }); }); println!("{:.0} seconds", t.elapsed().as_secs_f64());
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
