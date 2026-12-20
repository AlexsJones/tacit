//! Everything outside the program. A tool works on a private copy of the data, sees nothing else of the machine,
//! has no network, and can alter only what it declares. What it did is recorded, so a replay never does it again.
use crate::syntax::*;
use serde_json::{json, Value};
use std::{collections::{BTreeMap, VecDeque}, path::{Path, PathBuf}, process::{Command, Stdio}};

pub struct World { pub kernel: u64, /** the words a piece of code may use */ pub words: Vec<Tool>, /** Python's order for sets. Fixed, so that a run can be repeated. Changed only to catch code that depends on it */ pub seed: u8, pub dir: PathBuf, temp: bool, live: bool, past: VecDeque<Value>,
    /** what each altered file now holds */ pub now: BTreeMap<String, String>, /** and what it held before the run touched it */ first: BTreeMap<String, String>,
    /** record how long each tool took: only for a program whose goal has a time limit, so no other recording changes */ pub timed: bool }
pub struct Did { /** it was not allowed, so nothing ran */ pub barred: bool, pub ok: bool, pub output: String, pub wrote: BTreeMap<String, String>, pub event: Value }
const KEEP: usize = 20_000;
/// What code prints when a word it uses turns out not to agree with itself.
pub const BROKE: &str = "WORD DISAGREES: ";
/// And when a word breaks what its signature promises.
pub const FALSE: &str = "WORD BROKE ITS RULE: ";
/// For the people who write the two versions. Whoever sees what the other one printed can copy it, and then agreement means nothing:
/// one worker that was right seven times gave in and printed the other's zeros. The recording keeps both, for people to read.
pub fn blind(kernel: u64, s: &str) -> String {
    if kernel < 11 { return s.into() }
    let s = if s.starts_with(DISAGREE) { s.split("\nThe second ").next().unwrap().to_string() + "\nThe second gave something different." } else { s.to_string() };
    s.lines().map(|l| match l.rfind(" and the second ") { Some(i) if l.starts_with("Given (") && l.contains(", the first version ") => format!("{}, and the second gave something different.", &l[..i]), _ => l.to_string() }).collect::<Vec<_>>().join("\n")
}
/// `0.791` and `0.7910` are one answer written in two ways.
pub fn same_number(a: &str, b: &str) -> bool { matches!((a.trim().parse::<f64>(), b.trim().parse::<f64>()), (Ok(x), Ok(y)) if x == y) }
pub const DISAGREE: &str = "The two versions of this word do not agree, so its answer cannot be trusted.";

impl Drop for World { fn drop(&mut self) { if self.temp { let _ = std::fs::remove_dir_all(&self.dir); } } }

/// Plain files only. A link could lead out of the workspace.
fn copy(from: &Path, to: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(to)?;
    for f in std::fs::read_dir(from)? { let f = f?; let (t, out) = (f.file_type()?, to.join(f.file_name())); if t.is_dir() { if f.file_name() != "__pycache__" { copy(&f.path(), &out)? } } else if t.is_file() { std::fs::copy(f.path(), out)?; } }
    Ok(())
}
pub fn inside(p: &str) -> bool { !p.is_empty() && Path::new(p).components().all(|c| matches!(c, std::path::Component::Normal(_))) }

impl World {
    /// No tools: values are read straight from the data directory, as they always were.
    pub fn plain(dir: PathBuf) -> World { World { kernel: 1, words: vec![], seed: 0, dir, temp: false, live: true, past: VecDeque::new(), now: BTreeMap::new(), first: BTreeMap::new(), timed: false } }
    /// `past` is what an earlier recording says happened. With `live`, the run carries on for real once that is used up.
    pub fn open(data: &Path, work: Option<PathBuf>, past: Vec<Value>, live: bool) -> Result<World, String> {
        static N: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let temp = work.is_none();
        let dir = work.unwrap_or_else(|| std::env::temp_dir().join(format!("tacit-{}-{}", std::process::id(), N.fetch_add(1, std::sync::atomic::Ordering::Relaxed))));
        if live {
            if !temp && dir.exists() {
                if past.is_empty() { return Err(format!("{}: already exists; a run starts from a fresh copy of its data", dir.display())) }
                // Carrying on rebuilds the files from the recording. What the stopped run left is moved aside, never deleted.
                let aside = (1..).map(|n| PathBuf::from(format!("{}.stopped-{n}", dir.display()))).find(|p| !p.exists()).unwrap();
                std::fs::rename(&dir, &aside).map_err(|e| format!("{}: {e}", dir.display()))?;
                eprintln!("the files the stopped run left are in {}; carrying on rebuilds {} from the recording", aside.display(), dir.display());
            }
            copy(data, &dir).map_err(|e| format!("{}: {e}", data.display()))?;
        }
        Ok(World { kernel: crate::run::KERNEL, words: vec![], seed: 0, dir, temp, live, past: past.into(), now: BTreeMap::new(), first: BTreeMap::new(), timed: false })
    }
    pub fn catching_up(&self) -> bool { self.live && !self.past.is_empty() }
    fn next(&mut self, kind: &str, key: &Value) -> Result<Option<Value>, String> {
        let Some(e) = self.past.pop_front() else { return if self.live { Ok(None) } else { Err(format!("DIVERGED: the recording has no {kind} of {key}")) } };
        if e["event"] != kind || e["key"] != *key { return Err(format!("DIVERGED: recorded {} of {}, now {kind} of {key}", e["event"].as_str().unwrap_or("?"), e["key"])) }
        Ok(Some(e))
    }
    /// The content of a file, as a value the program watches.
    pub fn file(&mut self, name: &str, record: bool) -> Result<(String, Option<Value>), String> {
        if !inside(name) { return Err(format!("file({name:?}): must stay inside the data directory")) }
        if !record { return std::fs::read_to_string(self.dir.join(name)).map(|s| (s, None)).map_err(|e| format!("file({name:?}): {e}")) }
        if let Some(e) = self.next("file", &json!(name))? { if self.live { std::fs::write(self.dir.join(name), e["text"].as_str().unwrap_or("")).map_err(|e| e.to_string())? } return Ok((e["text"].as_str().unwrap_or("").into(), Some(e))) }
        let s = std::fs::read_to_string(self.dir.join(name)).map_err(|e| format!("file({name:?}): {e}"))?;
        let e = json!({"event": "file", "key": name, "text": s});
        Ok((s, Some(e)))
    }
    pub fn act(&mut self, t: &Tool, args: &BTreeMap<String, String>, approved: bool) -> Result<Did, String> {
        // Whatever the compiler did or did not say: only inside the workspace, and only what was declared.
        let writes = match &t.body { Body::Replace(f, ..) | Body::Write(f, _) => Some(f), Body::Run(_) | Body::Python(_) => None };
        if matches!(t.body, Body::Python(_)) && !t.changes.is_empty() { return Err(format!("KERNEL: `{}` is code that only looks, so it cannot change files", t.name)) }
        if let Some(f) = t.changes.iter().chain(writes).find(|f| !inside(f)) { return Err(format!("KERNEL: `{}` would change {f:?}, outside the workspace", t.name)) }
        if let Some(f) = writes.filter(|f| !t.changes.contains(f)) { return Err(format!("KERNEL: `{}` would change {f:?} without saying so", t.name)) }
        // The same name and arguments mean nothing if the tool behind them has changed.
        // So does code that may use other words.
        let key = if matches!(t.body, Body::Python(_)) && !self.words.is_empty() { json!([t.name, args, crate::model::id(&show_tool(t)), self.vocabulary()]) } else if self.kernel >= 2 { json!([t.name, args, crate::model::id(&show_tool(t))]) } else { json!([t.name, args]) };
        if let Some(e) = self.next("act", &key)? {
            let wrote: BTreeMap<String, String> = e["wrote"].as_object().into_iter().flatten().map(|(k, v)| (k.clone(), v.as_str().unwrap_or("").into())).collect();
            // Resuming: put the workspace back to where the recording left it.
            if self.live { for (f, s) in &wrote { std::fs::write(self.dir.join(f), s).map_err(|e| e.to_string())? } }
            for f in &t.changes { if let Some(s) = e["first"][f].as_str() { self.first.entry(f.clone()).or_insert(s.into()); } }
            self.now.extend(wrote.clone());
            return Ok(Did { barred: e["barred"] == true, ok: e["ok"] == true, output: e["output"].as_str().unwrap_or("").into(), wrote, event: e });
        }
        let was = self.files(t);
        let barred = t.approval && !approved;
        let t0 = std::time::Instant::now();
        let (ok, output) = if barred { (false, format!("`{}` needs a person to approve it, and nobody has. Nothing was done.", t.name)) } else { self.perform(t, args)? };
        let ms = t0.elapsed().as_millis() as u64;
        let wrote: BTreeMap<String, String> = self.files(t).into_iter().filter(|(k, v)| was.get(k) != Some(v)).collect();
        let first: BTreeMap<String, String> = was.into_iter().filter(|(k, _)| wrote.contains_key(k) && !self.first.contains_key(k)).collect();
        self.now.extend(wrote.clone());
        let output = if output.len() > KEEP { output.chars().take(KEEP).collect::<String>() + "\n... cut" } else { output };
        let mut event = json!({"event": "act", "key": key, "ok": ok, "output": output, "wrote": wrote, "first": first, "barred": barred});
        if self.timed && ms > 0 { event["ms"] = json!(ms) }
        self.first.extend(first);
        Ok(Did { barred, ok, output, wrote, event })
    }
    /// Put every altered file back to how it was at an earlier point. Follows from what is recorded, so it needs no record of its own.
    pub fn restore(&mut self, then: &BTreeMap<String, String>) -> Result<bool, String> {
        let back: BTreeMap<String, String> = self.now.keys().map(|f| (f.clone(), then.get(f).or(self.first.get(f)).cloned().unwrap_or_default())).filter(|(f, s)| self.now[f] != *s).collect();
        if self.live { for (f, s) in &back { std::fs::write(self.dir.join(f), s).map_err(|e| format!("{f}: {e}"))? } }
        let any = !back.is_empty();
        self.now.extend(back);
        Ok(any)
    }
    /// Every promise a word makes, tried on many awkward values, and then its results damaged to see whether a rule would notice. No model, and the same every time.
    pub fn attack(&self, name: &str, start: &Value, tries: u32) -> Result<Value, String> {
        let t = Tool { name: "attack".into(), params: ["word", "start", "tries"].map(|n| (n.to_string(), Ty::Text)).to_vec(), says: String::new(), changes: vec![], approval: false, body: Body::Python(include_str!("attack.py").into()), twin: None, alone: false, gives: None, always: vec![], line: 0 };
        let (ok, out) = self.perform(&t, &[("word", name.to_string()), ("start", start.to_string()), ("tries", tries.to_string())].map(|(k, v)| (k.to_string(), v)).into())?;
        out.lines().rev().find(|l| l.starts_with('{')).filter(|_| ok).and_then(|l| serde_json::from_str(l).ok()).ok_or(out)
    }
    pub fn vocabulary(&self) -> String { if self.words.is_empty() { String::new() } else { crate::model::id(&self.words.iter().map(show_tool).collect::<String>()) } }
    fn files(&self, t: &Tool) -> BTreeMap<String, String> { t.changes.iter().map(|f| (f.clone(), std::fs::read_to_string(self.dir.join(f)).unwrap_or_default())).collect() }
    fn perform(&self, t: &Tool, args: &BTreeMap<String, String>) -> Result<(bool, String), String> {
        // Two versions, written apart. Where they differ, at least one is wrong and nobody knows which.
        if let Some(twin) = t.twin.as_ref().filter(|_| !t.alone && t.gives.is_none()) {
            let one = Tool { twin: None, ..t.clone() };
            let two = Tool { body: Body::Python(twin.clone()), ..one.clone() };
            let ((ok, a), (ok2, b)) = (self.perform(&one, args)?, self.perform(&two, args)?);
            let short = |s: &str| if s.starts_with("Traceback") { let n = s.chars().count(); s.chars().skip(n.saturating_sub(500)).collect() } else if s.chars().count() > 600 { s.chars().take(600).collect::<String>() + " ..." } else if s.is_empty() { "(nothing)".into() } else { s.to_string() };
            // Failing and printing nothing both mean "no answer for that".
            if self.kernel >= 10 && ok != ok2 && (if ok { &a } else { &b }).trim().is_empty() { return Ok((true, String::new())) }
            return Ok(if ok && ok2 && (a == b || self.kernel >= 10 && same_number(&a, &b)) { (true, a) } else if !ok && !ok2 { (false, format!("Both versions failed. The first said:\n{}", short(&a))) } else { (false, format!("{DISAGREE}\nThe first {}:\n{}\nThe second {}:\n{}", if ok { "printed" } else { "failed" }, short(&a), if ok2 { "printed" } else { "failed" }, short(&b))) });
        }
        let put = |f: &str, s: String| std::fs::write(self.dir.join(f), s).map_err(|e| format!("{f}: {e}"));
        match &t.body {
            Body::Write(f, a) => { put(f, args[a].clone())?; Ok((true, format!("{f} written"))) }
            Body::Replace(f, a, b) => {
                let s = std::fs::read_to_string(self.dir.join(f)).map_err(|e| format!("{f}: {e}"))?;
                let (old, new) = (&args[a], &args[b]);
                if old.is_empty() || old == new { return Ok((false, format!("Nothing changed: `{a}` and `{b}` must differ, and `{a}` must not be empty."))) }
                match s.matches(old.as_str()).count() {
                    1 => { put(f, s.replacen(old.as_str(), new, 1))?; Ok((true, format!("{f} changed"))) }
                    0 => Ok((false, format!("Nothing changed: that text is not in {f}. Copy `{a}` exactly from the file, without line numbers."))),
                    n => Ok((false, format!("Nothing changed: that text appears {n} times in {f}. Include more of the lines around it."))),
                }
            }
            Body::Run(_) | Body::Python(_) => {
                // Each argument stays one argument, whatever is in it. No shell is involved.
                let (mut argv, mut open): (Vec<String>, bool) = (vec![], false);
                // A word with a signature is called through it, so that nothing gets past its rules.
                let signed = format!("import sys, words\nwords._say({:?}, *sys.argv[1:])", t.name);
                if let Body::Python(code) = &t.body {
                    let code = if t.gives.is_some() { &signed } else { code };
                    argv = ["python3", "-s", "-P", "-c", code].map(String::from).to_vec();
                    if !self.words.is_empty() {
                        let all: Vec<Value> = self.words.iter().filter_map(|w| match &w.body { Body::Python(c) => Some(match &w.gives { Some(g) => json!([w.name, w.params.iter().map(|p| &p.0).collect::<Vec<_>>(), c, w.twin, {"takes": w.params.iter().map(|p| p.1.to_string()).collect::<Vec<_>>(), "gives": g.to_string(), "always": w.always}]), None => json!([w.name, w.params.iter().map(|p| &p.0).collect::<Vec<_>>(), c, w.twin]) }), _ => None }).collect();
                        // Never edit either file: an error shown to a model carries their line numbers, so an edit changes what old runs saw. Add a new one.
                        argv = vec!["python3".into(), "-s".into(), "-P".into(), "-c".into(), (if self.kernel >= 14 { include_str!("words14.py") } else if self.kernel >= 13 { include_str!("words13.py") } else if self.kernel >= 10 { include_str!("words.py") } else { include_str!("words5.py") }).into(), json!(all).to_string(), code.clone()];
                    }
                    argv.extend(t.params.iter().map(|(n, _)| args[n].clone()));
                }
                if let Body::Run(p) = &t.body { for x in p { match x {
                    Part::Lit(l) => for (i, w) in l.split(' ').enumerate() { if i > 0 { open = false } if !w.is_empty() { if open { argv.last_mut().unwrap().push_str(w) } else { argv.push(w.into()) } open = true } },
                    Part::Ref(r) => { if open { argv.last_mut().unwrap().push_str(&args[r]) } else { argv.push(args[r].clone()) } open = true }
                } } }
                for f in &t.changes { let f = self.dir.join(f); if !f.exists() { std::fs::write(&f, "").map_err(|e| e.to_string())? } }
                let dir = self.dir.canonicalize().map_err(|e| e.to_string())?;
                // Not `python3 -I`: it ignores PYTHONHASHSEED, and then the same code can give two answers. The box clears the environment anyway.
                let seed = self.seed.to_string();
                let mut c = Command::new("timeout");
                c.args(["-k", "2", "30", "bwrap", "--ro-bind", "/usr", "/usr", "--symlink", "usr/bin", "/bin", "--symlink", "usr/lib64", "/lib64", "--symlink", "usr/lib", "/lib", "--proc", "/proc", "--dev", "/dev", "--tmpfs", "/tmp", "--ro-bind"]).arg(&dir).arg("/work");
                for f in &t.changes { c.arg("--bind").arg(dir.join(f)).arg(format!("/work/{f}")); }
                c.args(["--chdir", "/work", "--unshare-all", "--die-with-parent", "--new-session", "--clearenv", "--setenv", "PATH", "/usr/bin", "--setenv", "PYTHONDONTWRITEBYTECODE", "1", "--setenv", "PYTHONHASHSEED", &seed, "--"]).args(&argv);
                let o = c.stdin(Stdio::null()).output().map_err(|e| format!("cannot run tools: {e}"))?;
                let mut s = format!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr));
                if o.status.code() == Some(124) { s += "\nstopped after 30 seconds" }
                Ok((o.status.success(), s.trim_end().to_string()))
            }
        }
    }
}

/// What an attack found, in words.
pub fn attacked(a: &Value) -> String {
    let s = |v: &Value| v.as_str().unwrap_or("").to_string(); let list = |v: &Value| v.as_array().into_iter().flatten().map(s).collect::<Vec<_>>();
    let mut o = format!("{}: ", s(&a["word"]));
    if a["error"].is_string() { return o + &s(&a["error"]) }
    o += &format!("tried on {} values, gave an answer for {}", a["tried"], a["gave"]);
    if a["broke"].is_object() { let b = &a["broke"]; o += &format!("\n  BROKE ITS RULE {} time(s). Given {}, it gave {}, which breaks this rule: {}", b["times"], s(&b["given"]), s(&b["gave"]), s(&b["rule"])) }
    for f in a["failed"].as_array().into_iter().flatten().take(3) { o += &format!("\n  gave nothing {} time(s), for example given {}: {}", f["times"], s(&f["given"]), s(&f["why"])) }
    let (no, yes) = (list(&a["unnoticed"]), list(&a["noticed"]));
    if !no.is_empty() { o += &format!("\n  no rule would notice if {}", no.join("; or if ")) }
    if !yes.is_empty() { o += &format!("\n  its rules notice if {}", yes.join("; or if ")) }
    for n in list(&a["notes"]) { o += &format!("\n  {n}") }
    o
}
