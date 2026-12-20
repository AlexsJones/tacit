//! The only source of nondeterminism. Everything a model does arrives as one `Reply`.
use serde_json::{json, Value};
use std::{collections::VecDeque, io::Write, process::{Command, Stdio}};

#[derive(Clone, Debug)]
pub struct Reply { pub tool: String, pub args: Value, pub prompt: u64, pub cached: u64, pub output: u64,
    /** where it came close to choosing something else */ pub forks: Value, pub ms: u64,
    /** chosen by whoever forked the run, not by the model */ pub forced: bool }
pub enum Model { Script(VecDeque<String>), Live { url: String, seed: u64, temp: f64 }, Replay(VecDeque<Value>),
    /// Repeat what was recorded, then carry on for real.
    Resume { past: VecDeque<Value>, url: String, seed: u64, temp: f64 } }

pub fn hash(v: &Value) -> String {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in v.to_string().bytes() { h = (h ^ b as u64).wrapping_mul(0x100000001b3) }
    format!("{h:016x}")
}

impl Model {
    pub fn catching_up(&self) -> bool { matches!(self, Model::Resume { past, .. } if !past.is_empty()) }
    pub fn turn(&mut self, msgs: &[Value], tools: &Value, ask: &str, max: u32, req: &str) -> Result<Reply, String> {
        let est = |m: &[Value]| m.iter().map(|x| x.to_string().len() as u64 / 4).sum();
        match self {
            // `open x`, `search x: pattern`, `arrive x: answer`, `use tool {json}`; anything else is the answer
            Model::Script(q) => {
                let s = q.pop_front().ok_or(format!("the script ran out of model replies at ask `{ask}`"))?;
                let (tool, args) = if let Some(r) = s.strip_prefix("open ") { ("open", json!({"name": r})) }
                    else if let Some((n, p)) = s.strip_prefix("search ").and_then(|r| r.split_once(": ")) { ("search", json!({"name": n, "pattern": p})) }
                    else if let Some((n, v)) = s.strip_prefix("arrive ").and_then(|r| r.split_once(": ")) { (&*format!("arrive_{n}"), json!({"value": v})) }
                    else if let Some((n, a)) = s.strip_prefix("use ").map(|r| r.split_once(' ').unwrap_or((r, "{}"))) { (n, serde_json::from_str(a).map_err(|e| format!("script: {s:?}: {e}"))?) }
                    else { ("answer", json!({"value": s})) };
                Ok(Reply { tool: tool.into(), args, prompt: est(msgs), cached: 0, output: 0, forks: Value::Null, ms: 0, forced: false })
            }
            Model::Resume { past, url, seed, temp } if past.is_empty() => Model::Live { url: url.clone(), seed: *seed, temp: *temp }.turn(msgs, tools, ask, max, req),
            Model::Replay(q) | Model::Resume { past: q, .. } => {
                let t = q.pop_front().ok_or(format!("DIVERGED at ask `{ask}`: the recording has no more model turns"))?;
                if t["request"] != json!(req) { return Err(format!("DIVERGED at ask `{ask}` (recorded as `{}`): the model would now see something different", t["ask"].as_str().unwrap_or("?"))) }
                if t["tool"] == "!error" { return Err(t["args"]["error"].as_str().unwrap_or("").into()) }
                Ok(Reply { tool: t["tool"].as_str().unwrap_or("").into(), args: t["args"].clone(), prompt: t["prompt"].as_u64().unwrap_or(0), cached: t["cached"].as_u64().unwrap_or(0), output: t["output"].as_u64().unwrap_or(0), forks: t["forks"].clone(), ms: t["ms"].as_u64().unwrap_or(0), forced: t["forced"] == true })
            }
            Model::Live { url, seed, temp } => {
                let body = json!({"messages": msgs, "tools": tools, "tool_choice": "required", "temperature": temp, "seed": seed, "max_tokens": max,
                    "cache_prompt": true, "logprobs": true, "top_logprobs": 2, "chat_template_kwargs": {"enable_thinking": false}});
                let began = std::time::Instant::now();
                let mut c = Command::new("curl").args(["-sS", "-m", "900", "-H", "Content-Type: application/json", "--data-binary", "@-", &format!("{url}/v1/chat/completions")])
                    .stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().map_err(|e| e.to_string())?;
                c.stdin.take().unwrap().write_all(body.to_string().as_bytes()).map_err(|e| e.to_string())?;
                let o = c.wait_with_output().map_err(|e| e.to_string())?;
                let v: Value = serde_json::from_slice(&o.stdout).map_err(|_| format!("model call failed: {}{}", String::from_utf8_lossy(&o.stderr), String::from_utf8_lossy(&o.stdout)))?;
                if !v["error"].is_null() { return Err(format!("model error: {}", v["error"])) }
                let (m, u) = (&v["choices"][0]["message"], &v["usage"]);
                let f = &m["tool_calls"][0]["function"];
                let (tool, args) = match f["name"].as_str() {
                    Some(n) => (n.to_string(), serde_json::from_str(f["arguments"].as_str().unwrap_or("{}")).unwrap_or(json!({}))),
                    None => ("none".into(), json!({"text": m["content"]})),
                };
                let said = format!("{tool} {args}");
                Ok(Reply { tool, args, prompt: u["prompt_tokens"].as_u64().unwrap_or(0), cached: u["prompt_tokens_details"]["cached_tokens"].as_u64().unwrap_or(0), output: u["completion_tokens"].as_u64().unwrap_or(0), forks: forks(&v["choices"][0]["logprobs"]["content"], &said), ms: began.elapsed().as_millis() as u64, forced: false })
            }
        }
    }
}

/// The first few places where what it chose, rather than how it was spelled out, was in real doubt. Servers that do not say give none.
fn forks(tokens: &Value, chose: &str) -> Value {
    let core = |s: &str| s.trim_matches(|c: char| !c.is_alphanumeric()).to_string();
    let (mut said, mut out) = (String::new(), vec![]);
    for t in tokens.as_array().into_iter().flatten() {
        let p = t["logprob"].as_f64().unwrap_or(0.0).exp();
        let word = t["token"].as_str().unwrap_or("");
        let other = t["top_logprobs"].as_array().into_iter().flatten().find(|a| a["token"] != t["token"]);
        let real = |a: &Value| { let (x, y) = (core(word), core(a["token"].as_str().unwrap_or(""))); !x.is_empty() && !y.is_empty() && x != y && chose.contains(&x) && !word.contains('<') && !a["token"].as_str().unwrap_or("").contains('<') };
        if let (true, Some(a), true) = (p < 0.8, other.filter(|a| real(a)), out.len() < 3) {
            let tail: String = said.lines().last().unwrap_or("").chars().rev().take(30).collect::<Vec<_>>().into_iter().rev().collect();
            let r = |x: f64| (x * 1000.0).round() / 1000.0;
            out.push(json!({"after": if said.ends_with('\n') { String::new() } else { tail }, "took": word, "p": r(p), "or": a["token"], "or_p": r(a["logprob"].as_f64().unwrap_or(0.0).exp())}));
        }
        said += word;
    }
    if out.is_empty() { Value::Null } else { json!(out) }
}
pub fn name(url: &str) -> String {
    Command::new("curl").args(["-sS", "-m", "5", &format!("{url}/v1/models")]).output().ok().and_then(|o| serde_json::from_slice::<Value>(&o.stdout).ok()).and_then(|v| v["data"][0]["id"].as_str().map(String::from)).unwrap_or("unknown".into())
}

/// A fingerprint of some text.
pub fn id(text: &str) -> String { hash(&serde_json::json!(text)) }
