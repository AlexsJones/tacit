//! Claude as the agent, through `claude -p`, if the environment says CLAUDE=MODEL. It gets the question and nothing else: no tools, no memory, no settings, and an empty folder, so it cannot look at the answers in this repo.
use serde_json::{json, Value}; use std::{fs, io::Write, process::{Command, Stdio}, sync::{atomic::{AtomicUsize, Ordering}, Mutex}, time::{Duration, Instant}};
const BOOK: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../claude.jsonl"); static LOCK: Mutex<()> = Mutex::new(()); static N: AtomicUsize = AtomicUsize::new(0);
fn name() -> Option<String> { std::env::var("CLAUDE").ok().filter(|s| !s.is_empty()) }
pub fn on() -> bool { name().is_some() }
/// What this bet has cost so far, at API prices.
pub fn spent() -> f64 { let bet = std::env::var("BET").unwrap_or_default(); fs::read_to_string(BOOK).unwrap_or_default().lines().filter_map(|l| serde_json::from_str::<Value>(l).ok()).filter(|v| v["bet"] == json!(bet)).filter_map(|v| v["dollars"].as_f64()).sum() }
/// The whole talk as one question, because every call starts afresh.
fn flat(talk: &Value) -> String { let v = talk.as_array().unwrap(); v.iter().enumerate().map(|(i, m)| { let s = m["content"].as_str().unwrap_or(""); if i == 0 { s.to_string() } else if m["role"] == "assistant" { format!("\n\n=== YOUR ANSWER TO THIS WAS\n{s}") } else { format!("\n\n=== AND THEN YOU HEARD\n{s}") } }).collect() }
pub fn model(talk: &Value) -> Result<(String, u64, f64), String> {
    let most = std::env::var("MOST").ok().and_then(|m| m.parse::<f64>().ok()).unwrap_or(4.0); if spent() >= most { return Err(format!("the limit of ${most} for this bet is reached")) }
    let d = std::env::temp_dir().join(format!("tacit-claude-{}-{}", std::process::id(), N.fetch_add(1, Ordering::Relaxed))); fs::create_dir_all(&d).map_err(|e| e.to_string())?; let mut why = String::new();
    for go in 0..3 {
        if go > 0 { std::thread::sleep(Duration::from_secs(10 << go)) } let t = Instant::now();
        let mut c = Command::new("claude").args(["-p", "--model", &name().unwrap(), "--effort", &std::env::var("EFFORT").unwrap_or("low".into()), "--tools", "", "--safe-mode", "--strict-mcp-config", "--setting-sources", "", "--disable-slash-commands", "--no-chrome", "--no-session-persistence", "--max-budget-usd", "0.5", "--output-format", "json", "--system-prompt", "You answer one question, from what it says and nothing else."]).current_dir(&d).env_remove("CLAUDECODE").stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().map_err(|e| e.to_string())?;
        c.stdin.take().unwrap().write_all(flat(talk).as_bytes()).map_err(|e| e.to_string())?; let o = c.wait_with_output().map_err(|e| e.to_string())?;
        let Ok(v) = serde_json::from_slice::<Value>(&o.stdout) else { why = format!("no answer: {}", String::from_utf8_lossy(&o.stderr).trim()); continue }; let n = v["usage"]["output_tokens"].as_u64().unwrap_or(0);
        { let _l = LOCK.lock().unwrap(); let mut b = fs::OpenOptions::new().create(true).append(true).open(BOOK).map_err(|e| e.to_string())?; writeln!(b, "{}", json!({"model": name(), "used": v["modelUsage"].as_object().map(|m| m.keys().cloned().collect::<Vec<_>>()), "turns": v["num_turns"], "wrote": n, "dollars": v["total_cost_usd"], "bet": std::env::var("BET").unwrap_or_default()})).map_err(|e| e.to_string())? }
        if v["is_error"] != json!(false) { why = v["result"].as_str().unwrap_or("an error").chars().take(300).collect(); continue } let _ = fs::remove_dir(&d); return Ok((v["result"].as_str().unwrap_or("").into(), n, t.elapsed().as_secs_f64()))
    } Err(why)
}
