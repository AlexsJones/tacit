//! Any model server with an OpenAI chat API, such as vLLM. Answers come in pieces, so a gateway sees that something is happening. When the server or the network is away, it waits and tries again.
use serde_json::{json, Value}; use std::{io::Write, process::{Command, Stdio}, sync::atomic::{AtomicUsize, Ordering}, time::{Duration, Instant}};
static N: AtomicUsize = AtomicUsize::new(0); fn env(k: &str, or: &str) -> String { std::env::var(k).ok().filter(|s| !s.is_empty()).unwrap_or(or.into()) }
pub fn on() -> bool { !env("BASE_URL", "").is_empty() }
#[derive(Debug, PartialEq)] enum Got { Said(String, u64), /** worth another try */ Again(String), /** it will never work like this */ Never(String) }
fn short(s: &str) -> String { s.trim().chars().take(300).collect() }
/// What came back: whole, or cut off somewhere?
fn read(code: &str, body: &str) -> Got {
    if ["400", "401", "403", "404", "422"].contains(&code) { return Got::Never(format!("the server said {code}: {}", short(body))) } if code != "200" { return Got::Again(if code == "000" { "no connection, or it was cut off".into() } else { format!("the server said {code}: {}", short(body)) }) }
    let (mut text, mut tokens, mut whole, mut pieces) = (String::new(), 0, false, 0); let mut take = |v: &Value, k: &str| -> Option<String> { if !v["error"].is_null() { return Some(short(&v["error"].to_string())) } let c = &v["choices"][0]; if let Some(s) = c[k]["content"].as_str() { text += s } whole |= c["finish_reason"].is_string(); if let Some(n) = v["usage"]["completion_tokens"].as_u64() { tokens = n } pieces += 1; None };
    let lines: Vec<&str> = body.lines().filter_map(|l| l.strip_prefix("data:")).map(|l| l.trim()).collect();
    if lines.is_empty() { match serde_json::from_str::<Value>(body) { Ok(v) => if let Some(e) = take(&v, "message") { return Got::Again(e) }, Err(_) => return Got::Again(format!("not an answer: {}", short(body))) } } else { for l in lines.iter().filter(|l| **l != "[DONE]") { match serde_json::from_str::<Value>(l) { Ok(v) => if let Some(e) = take(&v, "delta") { return Got::Again(e) }, Err(_) => return Got::Again("the answer was cut off".into()) } } }
    if !whole { return Got::Again(format!("the answer was cut off after {pieces} pieces")) } let t = text.rsplit_once("</think>").map_or(text.as_str(), |x| x.1).trim().to_string(); Got::Said(t, if tokens > 0 { tokens } else { pieces })
}
/// Does the server end answers at a time limit of its own? Yes, if the last two tries were both cut off after five minutes or more, at nearly the same second. Then a third try would end the same way.
fn limit(cuts: &[f64]) -> bool { match cuts { [.., a, b] => a.min(*b) >= 300.0 && (a - b).abs() <= 0.05 * a.max(*b), _ => false } }
/// Gives the answer, the tokens it wrote (thinking included), and the seconds of the try that worked.
pub fn model(talk: &Value, heat: f64) -> Result<(String, u64, f64), String> {
    let mut body = json!({"model": env("MODEL", ""), "messages": talk, "temperature": heat, "max_tokens": env("MAX_TOKENS", "24000").parse::<u64>().map_err(|e| e.to_string())?});
    if env("STREAM", "1") != "0" { body["stream"] = json!(true); body["stream_options"] = json!({"include_usage": true}) } if let Value::Object(x) = serde_json::from_str::<Value>(&env("EXTRA", "{}")).map_err(|e| format!("EXTRA: {e}"))? { for (k, v) in x { body[k] = v } }
    let f = std::env::temp_dir().join(format!("tacit-ask-{}-{}.json", std::process::id(), N.fetch_add(1, Ordering::Relaxed))); let (began, most) = (Instant::now(), env("RETRY_MINUTES", "240").parse::<f64>().map_err(|e| e.to_string())? * 60.0); let mut n = 0; let mut cuts: Vec<f64> = vec![];
    loop {
        std::fs::write(&f, body.to_string()).map_err(|e| e.to_string())?; let t = Instant::now(); let key = env("API_KEY", "");
        let mut c = Command::new("curl").args(["-K", "-"]).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().map_err(|e| format!("curl: {e}"))?;
        // The key goes through a pipe: it is never in a file or in the list of processes. Five silent minutes count as a broken connection.
        c.stdin.take().unwrap().write_all(format!("silent\nno-buffer\nconnect-timeout = 20\nspeed-limit = 1\nspeed-time = 300\nmax-time = 3000\nurl = \"{}/chat/completions\"\nheader = \"Content-Type: application/json\"\n{}data-binary = \"@{}\"\nwrite-out = \"\\n%{{http_code}}\"\n", env("BASE_URL", "").trim_end_matches('/'), if key.is_empty() { String::new() } else { format!("header = \"Authorization: Bearer {key}\"\n") }, f.display()).as_bytes()).map_err(|e| e.to_string())?;
        let o = c.wait_with_output().map_err(|e| e.to_string())?; let s = String::from_utf8_lossy(&o.stdout).to_string(); let (b, code) = s.rsplit_once('\n').unwrap_or(("", "000")); let sec = t.elapsed().as_secs_f64();
        let why = match read(code.trim(), b) { Got::Said(t, k) => { let _ = std::fs::remove_file(&f); return Ok((t, k, sec)) } Got::Never(e) => { let _ = std::fs::remove_file(&f); return Err(e) } Got::Again(e) => e };
        // An answer that the server ends at its own time limit, twice, is an answer that said nothing: like one that used all its tokens. Asking again would cost the same time and end the same way.
        if why.starts_with("the answer was cut off") { let pieces = why.strip_prefix("the answer was cut off after ").and_then(|x| x.split(' ').next()).and_then(|x| x.parse::<u64>().ok()).unwrap_or(0); cuts.push(sec); if limit(&cuts) { eprintln!("try {} was cut off after {sec:.0} s, like the one before: the server ends answers there. It counts as an answer that said nothing.", n + 1); let _ = std::fs::remove_file(&f); return Ok((String::new(), pieces, sec)) } } else { cuts.clear() }
        n += 1; eprintln!("try {n} failed after {sec:.0} s: {why}"); let wait = (5u64 << n.min(6)).min(300); if began.elapsed().as_secs_f64() + wait as f64 > most { let _ = std::fs::remove_file(&f); return Err(format!("{why}, {n} times in {:.0} minutes", began.elapsed().as_secs_f64() / 60.0)) } std::thread::sleep(Duration::from_secs(wait));
    }
}
#[cfg(test)]
mod tests {
    #[test] fn a_time_limit_of_the_server_is_seen_at_the_second_cut() { assert!(!limit(&[600.0])); assert!(limit(&[600.0, 599.0])); assert!(limit(&[40.0, 600.0, 612.0])); assert!(!limit(&[600.0, 120.0])); assert!(!limit(&[20.0, 21.0])); assert!(!limit(&[])); }
    use super::*;
    const A: &str = "data: {\"choices\":[{\"delta\":{\"reasoning_content\":\"hm\"}}]}\n\ndata: {\"choices\":[{\"delta\":{\"content\":\"so\"}}]}\n\n"; const B: &str = "data: {\"choices\":[{\"delta\":{\"content\":\" it is\"},\"finish_reason\":\"stop\"}]}\n\ndata: {\"choices\":[],\"usage\":{\"completion_tokens\":41}}\n\ndata: [DONE]\n";
    #[test] fn whole_answers_and_broken_ones() {
        assert_eq!(read("200", &format!("{A}{B}")), Got::Said("so it is".into(), 41)); assert!(matches!(read("200", A), Got::Again(_))); assert!(matches!(read("000", A), Got::Again(_))); assert!(matches!(read("503", "busy"), Got::Again(_))); assert!(matches!(read("401", "no key"), Got::Never(_))); assert!(matches!(read("200", "data: {\"error\":\"out of memory\"}"), Got::Again(_)));
        assert_eq!(read("200", "{\"choices\":[{\"message\":{\"content\":\"<think>a ``` b</think>\\nyes\"},\"finish_reason\":\"stop\"}],\"usage\":{\"completion_tokens\":9}}"), Got::Said("yes".into(), 9));
        // thought until there was no room left, and said nothing: that is an answer, and not a broken connection
        assert_eq!(read("200", "data: {\"choices\":[{\"delta\":{},\"finish_reason\":\"length\"}]}"), Got::Said("".into(), 1));
    }
    /// A server that cuts the first answer off, and then gives a whole one.
    #[test] fn a_cut_answer_is_asked_again() {
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap(); let at = l.local_addr().unwrap(); let h = std::thread::spawn(move || { let mut asked = vec![]; for b in [A.to_string(), format!("{A}{B}")] { let (mut s, _) = l.accept().unwrap(); let mut r = std::io::BufReader::new(s.try_clone().unwrap()); let (mut head, mut len) = (String::new(), 0); loop { let mut x = String::new(); std::io::BufRead::read_line(&mut r, &mut x).unwrap(); if let Some(n) = x.to_lowercase().strip_prefix("content-length:") { len = n.trim().parse().unwrap() } if x.trim().is_empty() { break } head += &x } let mut q = vec![0; len]; std::io::Read::read_exact(&mut r, &mut q).unwrap(); asked.push((head, String::from_utf8(q).unwrap())); write!(s, "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nConnection: close\r\n\r\n{b}").unwrap() } asked });
        std::env::set_var("BASE_URL", format!("http://{at}/v1/")); std::env::set_var("MODEL", "m"); std::env::set_var("API_KEY", "k"); std::env::set_var("EXTRA", "{\"top_k\":5}"); let (t, n, _) = model(&json!([{"role": "user", "content": "hi"}]), 0.7).unwrap(); assert_eq!((t.as_str(), n), ("so it is", 41));
        let asked = h.join().unwrap(); let q: Value = serde_json::from_str(&asked[1].1).unwrap(); assert!(asked[1].0.starts_with("POST /v1/chat/completions ") && asked[1].0.contains("Bearer k")); assert_eq!((&q["model"], &q["stream"], &q["top_k"], &q["max_tokens"]), (&json!("m"), &json!(true), &json!(5), &json!(24000)));
    }
}
