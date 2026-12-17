//! DeepSeek V4 Pro, with a limit on what it may cost. The key comes from the environment and goes to curl through a pipe: it is never in a file, a log or the list of processes.
use serde_json::{json, Value}; use std::{fs, io::Write, process::{Command, Stdio}, sync::{atomic::{AtomicUsize, Ordering}, Mutex}, time::{Duration, Instant, SystemTime}};
/// Dollars in all, over every bet. Alex allows $5, and there was $4.05 on the account when this was written.
const CAP: f64 = 4.0; const BOOK: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../spent.jsonl"); static LOCK: Mutex<()> = Mutex::new(()); static N: AtomicUsize = AtomicUsize::new(0);
pub fn on() -> bool { std::env::var("DEEPSEEK").as_deref() == Ok("1") }
pub fn spent() -> f64 { fs::read_to_string(BOOK).unwrap_or_default().lines().filter_map(|l| serde_json::from_str::<Value>(l).ok()).filter_map(|v| v["dollars"].as_f64()).sum() }
/// Twice the price from 01:00 to 04:00 and from 06:00 to 10:00 UTC, Monday to Friday.
fn peak() -> bool { let s = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).unwrap().as_secs(); let (day, h) = ((s / 86_400 + 4) % 7, s % 86_400 / 3600); (1..=5).contains(&day) && ((1..4).contains(&h) || (6..10).contains(&h)) }
pub fn model(talk: &Value, heat: f64, most: u64) -> Result<(String, u64, f64), String> {
    let key = std::env::var("DEEPSEEK_API_KEY").map_err(|_| "there is no key in the environment")?; // THINK=low, high or max lets a finder think before it answers, and then there is more room. Fresh agents never do.
    let think = std::env::var("THINK").ok().filter(|_| most == 3000); let flash = std::env::var("FLASH").as_deref() == Ok("1"); let mut body = json!({"model": if flash { "deepseek-flash" } else { "deepseek-v4-pro" }, "messages": talk, "temperature": heat, "max_tokens": most, "thinking": {"type": "disabled"}});
    if let Some(e) = &think { body["thinking"] = json!({"type": "enabled"}); body["reasoning_effort"] = json!(e); body["max_tokens"] = json!(24_000) }
    let f = std::env::temp_dir().join(format!("tacit-ask-{}-{}.json", std::process::id(), N.fetch_add(1, Ordering::Relaxed))); let mut why = String::new();
    for go in 0..4 {
        { let _l = LOCK.lock().unwrap(); let cap = std::env::var("MOST").ok().and_then(|m| m.parse::<f64>().ok()).unwrap_or(CAP).min(CAP); if spent() >= cap { return Err(format!("the limit of ${cap} is reached")) } } if go > 0 { std::thread::sleep(Duration::from_secs(5 << go)) }
        fs::write(&f, body.to_string()).map_err(|e| e.to_string())?; let t = Instant::now();
        let mut c = Command::new("curl").args(["-K", "-"]).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().map_err(|e| e.to_string())?;
        c.stdin.take().unwrap().write_all(format!("silent\nmax-time = 600\nurl = \"https://api.deepseek.com/chat/completions\"\nheader = \"Content-Type: application/json\"\nheader = \"Authorization: Bearer {key}\"\ndata-binary = \"@{}\"\n", f.display()).as_bytes()).map_err(|e| e.to_string())?;
        let o = c.wait_with_output().map_err(|e| e.to_string())?; let _ = fs::remove_file(&f); let Ok(v) = serde_json::from_slice::<Value>(&o.stdout) else { why = "no answer".into(); continue };
        let u = &v["usage"]; let Some(out) = u["completion_tokens"].as_u64() else { why = v["error"]["message"].as_str().unwrap_or("an answer without a count").into(); continue }; let hit = u["prompt_cache_hit_tokens"].as_u64().unwrap_or(0); let miss = u["prompt_tokens"].as_u64().unwrap_or(0) - hit;
        let (a, b, c) = if flash { (0.003, 0.15, 0.6) } else { (0.022, 0.66, 1.98) }; let d = (hit as f64 * a + miss as f64 * b + out as f64 * c) / 1e6 * if peak() { 2.0 } else { 1.0 };
        { let _l = LOCK.lock().unwrap(); let mut b = fs::OpenOptions::new().create(true).append(true).open(BOOK).map_err(|e| e.to_string())?; writeln!(b, "{}", json!({"cached": hit, "read": miss, "wrote": out, "dollars": (d * 1e6).round() / 1e6, "bet": std::env::var("BET").unwrap_or_default()})).map_err(|e| e.to_string())? }
        return Ok((v["choices"][0]["message"]["content"].as_str().unwrap_or("").into(), out, t.elapsed().as_secs_f64()))
    } Err(why)
}
