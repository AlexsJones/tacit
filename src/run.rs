//! The runtime: a versioned store, the transcript, and commit.
//! Every value has a version. Every belief remembers which versions it was formed from.
use crate::{model::*, reach, syntax::*, world::World};
use serde_json::{json, Value};
use std::{collections::BTreeMap, path::PathBuf};

#[derive(Clone, Debug, PartialEq)]
pub enum Val { S(String), I(i64), B(bool), L(Vec<String>) }
impl std::fmt::Display for Val { fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result { match self { Val::S(s) => write!(f, "{s}"), Val::I(i) => write!(f, "{i}"), Val::B(b) => write!(f, "{b}"), Val::L(v) => write!(f, "{}", v.join("\n")) } } }

/// How a belief came to depend on a value.
pub type Deps = BTreeMap<String, (u32, String)>;
#[derive(Clone)]
pub struct Cell { pub name: String, pub val: Val, pub ty: Ty, pub label: Label, pub version: u32, pub deps: Deps, pub origin: String,
    /// Why a measured value is what it is. It does not rest on this: what was measured is true whatever led to it.
    pub cause: Deps }
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Policy { None, Eager, Cards }

#[derive(Clone, Default)]
pub struct Mark { msgs: usize, pub told: BTreeMap<String, u32>, pub seen: Deps }
pub struct Outcome { pub name: String, pub committed: bool, pub attempts: u32, pub value: String, pub checks: Vec<(String, bool)>, pub basis: Deps, pub unopened: Vec<String>, pub notes: Vec<String>, /** still in scope */ pub live: bool, /** answered by code */ pub settled: bool }
#[derive(Default)]
pub struct Cost { pub turns: u64, pub prompt: u64, pub cached: u64, pub output: u64, pub reads: u64, pub peak: u64, pub acts: u64, /** model and tool time, as recorded */ pub ms: u64 }

/// Why something was not accepted: checks that were false, what it rested on that has moved, and a refused answer underneath it.
pub struct Verdict { pub failed: Vec<String>, pub stale: Vec<(String, String)>, pub on: Option<String> }
impl Verdict { pub fn ok(&self) -> bool { self.failed.is_empty() && self.stale.is_empty() && self.on.is_none() } }

pub struct Rt<'a> {
    pub cells: Vec<Cell>, pub outcomes: Vec<Outcome>, pub cost: Cost, pub log: Vec<Value>,
    /** the goal blocks of the program */ pub aims: Vec<Aim>, /** what became of each goal set out for: reached, not done, refused, undone */ pub states: BTreeMap<String, String>,
    pub tools: Vec<Tool>, pub world: World, pub approved: Vec<String>,
    /** fields to look at again when the world changes */ pub watched: Vec<(String, Expr)>,
    /** everything the model was ever sent, kept for tests */ #[cfg(test)] pub shown: Vec<Value>,
    /** what tools called inside checks said, for the files as they were */ looked: BTreeMap<String, (bool, String)>,
    /** what the driver gave each call it made */ pub given: BTreeMap<String, String>, /** calls that failed */ pub flops: Vec<String>, /** words it added to the language */ pub coined: Vec<String>, /** what the goal asks for */ pub aim: String, /** the second author's own last script for each word, whether or not it got in */ pub seconds: BTreeMap<String, (usize, String)>, /** something to tell the worker about the word just made */ pub remark: String, /** how often the two versions of a word have differed in a row */ pub split: BTreeMap<String, u32>,
    pub traced: bool, /** the rules this recording was made under; old ones keep theirs */ pub kernel: u64, /** only lay the waypoints, do not set out */ pub planning: bool, pub head: Option<Value>, /** where the recording is kept as it happens, and how much of it is there */ pub sink: Option<(PathBuf, usize)>,
    pub agent: &'a Agent, model: Model, pub policy: Policy, plan: Value,
    pub msgs: Vec<Value>, pub now: Mark, marks: BTreeMap<String, Mark>, asks: usize, after: Vec<(usize, String, Expr)>,
    /// Outer values that rest on a refused belief whose scope has ended.
    tainted: BTreeMap<String, String>,
    /// What decided that the current code runs at all.
    pub control: Vec<Deps>,
}
/// 13: a word written as a function gives back a value and not text; an agent is told which file a value came from; a word's code is shown once and not again for every line number asked for.
/// 12: files are followed even when a program starts with no tools. Before, both authors were left to guess their names and columns until the first word existed.
/// 11: neither author is shown what the other one's version gave; one who cannot agree is replaced by someone new; a description may not contain the answer.
/// 10: two versions agree if they give the same number, or if neither has an answer; a silent second version is told it was silent; a worker's own sum does not outvote two versions.
/// 9: a refusal says what would count.
/// 8: a value already shown in full is not offered for opening.
/// 7: code that gives two answers to the same question is refused as a word.
/// 6: the second author keeps their script and may look again when the two differ, and the code of a word can be read.
/// 5: words can use other words and be replaced by better ones, and the second author is told what the program is for.
/// 4: what a tool printed when it failed is not evidence either.
/// 3: a value the driver typed into a tool is not evidence that the tool found it.
/// 2: a turn's fingerprint covers the tools on offer, and an action's record covers what the tool really does.
pub const KERNEL: u64 = 15;
pub const SMALL: usize = 200;
const PAGE: usize = 80;
const HITS: usize = 25;
const SYSTEM: &str = "You are the judgement step inside a program. The program tells you which named values exist. \
Short values are shown. Long values are only listed: read them with `search` (best for finding something) or `open` before relying on them. \
Never guess what an unread value contains. When you know the answer, call `answer` with just the value and no explanation.";

pub fn grep(t: &str, pat: &str) -> Vec<String> {
    let p: Vec<String> = pat.split('|').map(|x| x.trim().to_lowercase()).filter(|x| !x.is_empty()).collect();
    t.lines().enumerate().filter(|(_, l)| { let l = l.to_lowercase(); p.iter().any(|x| l.contains(x)) }).map(|(i, l)| format!("{}: {l}", i + 1)).collect()
}

impl<'a> Rt<'a> {
    pub fn new(p: &Program, agent: &'a Agent, model: Model, policy: Policy, plan: Value, world: World, with: &[(String, Expr)], after: Vec<(usize, String, Expr)>) -> Result<Self, String> {
        let mut world = world; world.timed = p.aims.iter().any(|a| a.ms.is_some());
        let mut r = Rt { cells: vec![], outcomes: vec![], cost: Cost::default(), log: vec![], aims: p.aims.clone(), states: BTreeMap::new(), tools: p.tools.clone(), world, approved: vec![], watched: vec![], traced: reach::has_reach(&agent.body), #[cfg(test)] shown: vec![], looked: BTreeMap::new(), given: BTreeMap::new(), flops: vec![], coined: vec![], aim: String::new(), seconds: BTreeMap::new(), remark: String::new(), split: BTreeMap::new(), kernel: if reach::has_reach(&agent.body) { KERNEL } else { 1 }, planning: false, head: None, sink: None, agent, model, policy, plan, msgs: vec![json!({"role": "system", "content": if reach::has_reach(&agent.body) { reach::SYSTEM } else { SYSTEM }})],
            now: Mark::default(), marks: BTreeMap::new(), asks: 0, after, tainted: BTreeMap::new(), control: vec![] };
        for f in &p.contexts.iter().find(|c| c.name == agent.ctx).ok_or("no such context")?.fields {
            let name = format!("{}.{}", agent.param, f.name);
            let over = with.iter().find(|(n, _)| *n == name);
            // Any tool could read it there.
            if f.label == Label::Secret && !r.tools.is_empty() && show_expr(&f.init).contains("file(") { return Err(format!("KERNEL: `{name}` is secret, and its file would be within reach of every tool")) }
            let val = match if over.is_none() { r.load(&f.init)? } else { None } { Some(v) => { r.watched.push((name.clone(), f.init.clone())); v } None => r.eval(over.map_or(&f.init, |x| &x.1))?.0 };
            r.declare(Cell { name, val, ty: f.ty.clone(), label: f.label, version: 1, deps: Deps::new(), cause: Deps::new(), origin: f.src.clone() });
        }
        if let Some((n, _)) = with.iter().find(|(n, _)| r.get(n).is_none()) { return Err(format!("`with {n}`: no such field")) }
        Ok(r)
    }
    pub fn get(&self, n: &str) -> Option<&Cell> { self.cells.iter().find(|c| c.name == n) }
    /// These rules hold whatever the compiler did or did not say about a program.
    pub fn secret_among(&self, d: &Deps) -> Option<String> { d.keys().find(|k| self.get(k).is_some_and(|c| c.label == Label::Secret)).cloned() }
    /// Nothing secret may reach a model: not its value, and not by whether something is asked.
    pub fn may_tell(&self, d: &Deps) -> Result<(), String> {
        match self.secret_among(d).or_else(|| self.control.iter().find_map(|c| self.secret_among(c))) { Some(s) => Err(format!("KERNEL: `{s}` is secret and must not reach a model")), None => Ok(()) }
    }
    /// The checks that are false. With `told`, the model learns the result, so a check may not look at a secret.
    pub fn failing(&mut self, checks: &[Check], told: bool) -> Result<Vec<String>, String> {
        let mut out = vec![];
        for c in checks {
            // A tool that failed has not shown anything, whatever it printed.
            if let Some(said) = self.look(&c.expr)? { out.push(format!("{} (it failed: {})", c.src, clip(said.lines().last().unwrap_or(""), 160))); continue }
            let (v, d) = self.eval(&c.expr)?;
            if told { self.may_tell(&d)? }
            if v != Val::B(true) { out.push(if self.echoed(&c.expr)? { format!("{} (a value you typed into the tool yourself does not count)", c.src) } else { c.src.clone() }) }
        }
        Ok(out)
    }
    /// Run the tools a check calls, before it is read. They may only look, and the answer is kept for as long as the files stay the same.
    /// Returns what a tool said if one of them failed.
    fn look(&mut self, e: &Expr) -> Result<Option<String>, String> {
        let (f, a) = match e { Expr::Call(f, a) => (f, a), Expr::Bin(_, a, b) => { if let Some(s) = self.look(a)? { return Ok(Some(s)) } return self.look(b) } _ => return Ok(None) };
        for x in a { if let Some(s) = self.look(x)? { return Ok(Some(s)) } }
        let Some(t) = self.tools.iter().find(|t| t.name == *f && !BUILTIN.contains(&f.as_str())).cloned() else { return Ok(None) };
        if !t.looks() { return Err(format!("KERNEL: `{f}` changes things, so it cannot be part of a check")) }
        let (key, args, deps) = self.call(&t, a)?;
        self.may_tell(&deps)?;
        if !self.looked.contains_key(&key) { let d = self.world.act(&t, &args, false)?; self.log.push(d.event); self.looked.insert(key.clone(), (d.ok, d.output)); }
        let (ok, said) = &self.looked[&key];
        Ok(if *ok { None } else { Some(said.clone()) })
    }
    fn call(&self, t: &Tool, a: &[Expr]) -> Result<(String, BTreeMap<String, String>, Deps), String> {
        if a.len() != t.params.len() { return Err(format!("`{}` takes {} argument(s), got {}", t.name, t.params.len(), a.len())) }
        let (mut args, mut deps) = (BTreeMap::new(), Deps::new());
        for ((n, _), x) in t.params.iter().zip(a) { let (v, d) = self.eval(x)?; args.insert(n.clone(), v.to_string()); deps.extend(d) }
        Ok((hash(&if self.world.words.is_empty() { json!([t.name, args, self.world.now]) } else { json!([t.name, args, self.world.now, self.world.vocabulary()]) }), args, deps))
    }
    /// Is this what one of these tools printed? `"word"` stands for any tool with two versions that agree.
    fn came_from(&self, cell: &str, by: &[String]) -> bool {
        let Some((tool, _)) = cell.split_once('#') else { return false };
        by.iter().any(|b| b == tool || b == "word" && self.tools.iter().any(|t| t.twin.is_some() && t.name == tool))
    }
    /// Does this text give that value? From kernel 15 it is what the answer says that counts, and not how it is laid out:
    /// of 56 failed runs in the first trials, 15 had given the right answer and were refused for its layout.
    fn shows(&self, t: &str, want: &str) -> bool { says(t, want) || self.kernel >= 14 && holds(t, want) || self.kernel >= 15 && tells(t, want) }
    /// Would this have counted if the driver had not put the value there itself?
    fn echoed(&self, e: &Expr) -> Result<bool, String> {
        let Expr::Call(f, a) = e else { return Ok(false) };
        if f != "printed" || self.kernel < 3 { return Ok(false) }
        let v: Vec<String> = a.iter().map(|x| Ok(self.eval(x)?.0.to_string())).collect::<Result<_, String>>()?;
        let Some((want, by)) = v.split_last() else { return Ok(false) };
        Ok(self.cells.iter().any(|c| self.came_from(&c.name, by) && !(self.kernel >= 4 && self.flops.contains(&c.name)) && self.shows(&c.val.to_string(), want)))
    }
    /// The only thing that decides whether an answer is accepted or a waypoint reached.
    pub fn verdict(&mut self, name: &str, checks: &[Check], told: bool) -> Result<Verdict, String> {
        let mut stale = vec![];
        self.stale(name, &mut stale);
        Ok(Verdict { failed: self.failing(checks, told)?, stale, on: self.refused_basis(name, checks) })
    }
    pub fn declare(&mut self, c: Cell) {
        self.tainted.remove(&c.name);
        // Programs with waypoints also record what a value really became, how each thing it rests on was seen, and what caused it.
        let now = if self.traced { self.get(&c.name).map_or(c.version, |x| x.version + 1) } else { c.version };
        self.log.push(json!({"event": "value", "name": c.name, "version": now, "from": c.deps.iter().map(|(k, v)| format!("{k}@{}", v.0)).collect::<Vec<_>>(),
            "value": if c.label == Label::Secret { "<secret>".into() } else { clip(&c.val.to_string(), 300) }}));
        if self.traced { let m = |d: &Deps| d.iter().map(|(k, (v, how))| (format!("{k}@{v}"), json!(how))).collect::<serde_json::Map<_, _>>(); let e = self.log.last_mut().unwrap(); e["seen"] = Value::Object(m(&c.deps)); if !c.cause.is_empty() { e["cause"] = Value::Object(m(&c.cause)) } }
        match self.cells.iter_mut().find(|x| x.name == c.name) { Some(x) => { let v = x.version + 1; *x = Cell { version: v, ..c } } None => self.cells.push(c) }
    }
    pub fn set(&mut self, n: &str, e: &Expr) -> Result<(), String> {
        let (val, mut deps) = self.eval(e)?;
        for d in &self.control { deps.extend(d.clone()) }
        let c = self.get(n).ok_or(format!("no such value `{n}`"))?;
        if let (Some(s), true) = (self.secret_among(&deps), c.label != Label::Secret) { return Err(format!("KERNEL: `{s}` is secret, and `{n}` is not")) }
        // A value built from its own previous version rests on whatever that version rested on.
        if deps.remove(n).is_some() { for (d, v) in &c.deps { deps.entry(d.clone()).or_insert(v.clone()); } }
        let c = Cell { name: n.into(), val, ty: c.ty.clone(), label: c.label, version: c.version, deps, cause: Deps::new(), origin: "assignment".into() };
        self.declare(c);
        Ok(())
    }
    pub fn text(&self, p: &[Part]) -> Result<(String, Deps), String> {
        let (mut s, mut d) = (String::new(), Deps::new());
        for x in p { match x {
            Part::Lit(l) => s += l,
            Part::Ref(r) => { let c = self.get(r).ok_or(format!("no value `{r}`"))?; s += &c.val.to_string(); d.insert(r.clone(), (c.version, "quoted".into())); }
        } }
        Ok((s, d))
    }
    pub fn eval(&self, e: &Expr) -> Result<(Val, Deps), String> {
        Ok(match e {
            Expr::Int(i) => (Val::I(*i), Deps::new()), Expr::Bool(b) => (Val::B(*b), Deps::new()),
            Expr::Str(p) => { let (s, d) = self.text(p)?; (Val::S(s), d) }
            Expr::Ref(r) => { let c = self.get(r).ok_or(format!("no value `{r}`"))?; (c.val.clone(), Deps::from([(r.clone(), (c.version, "used".into()))])) }
            Expr::Bin(op, a, b) => {
                let ((x, mut d), (y, e)) = (self.eval(a)?, self.eval(b)?);
                d.extend(e);
                let o = match (&x, &y) { (Val::I(a), Val::I(b)) => a.cmp(b), _ => x.to_string().cmp(&y.to_string()) };
                (Val::B(match op.as_str() { "==" => o.is_eq(), "!=" => o.is_ne(), "<" => o.is_lt(), ">" => o.is_gt(), "<=" => o.is_le(), _ => o.is_ge() }), d)
            }
            Expr::Call(f, a) if !BUILTIN.contains(&f.as_str()) && self.tools.iter().any(|t| t.name == *f) => {
                let t = self.tools.iter().find(|t| t.name == *f).unwrap();
                let (key, _, deps) = self.call(t, a)?;
                (Val::S(self.looked.get(&key).ok_or(format!("KERNEL: `{f}` was used before it was run"))?.1.clone()), deps)
            }
            Expr::Call(f, a) if f == "asked" && a.is_empty() => (Val::I(self.asks as i64), Deps::new()),
            // What became of a goal: "open" until a run has set out for it and stopped.
            Expr::Call(f, a) if f == "state" => { let Some(Expr::Ref(n)) = a.first() else { return Err("`state` takes a goal name".into()) }; (Val::S(self.states.get(n).cloned().unwrap_or("open".into())), Deps::new()) }
            Expr::Call(f, a) if ["committed", "attempts", "settled", "commits"].contains(&f.as_str()) => {
                let Some(Expr::Ref(n)) = a.first() else { return Err(format!("`{f}` takes a belief name")) };
                let o = self.outcomes.iter().rev().find(|o| o.name == *n);
                (match f.as_str() {
                    "committed" => Val::B(o.is_some_and(|o| o.committed)), "settled" => Val::B(o.is_some_and(|o| o.settled)),
                    "commits" => Val::I(self.outcomes.iter().filter(|o| o.name == *n && o.committed).count() as i64),
                    _ => Val::I(o.map_or(0, |o| o.attempts as i64)),
                }, Deps::new())
            }
            Expr::Call(f, a) => {
                let (mut v, mut d) = (vec![], Deps::new());
                for x in a { let (y, e) = self.eval(x)?; v.push(y.to_string()); d.extend(e) }
                (match f.as_str() {
                    "file" => {
                        if v[0].contains("..") || v[0].starts_with('/') { return Err(format!("file({:?}): must stay inside the data directory", v[0])) }
                        Val::S(std::fs::read_to_string(self.world.dir.join(&v[0])).map_err(|e| format!("file({:?}): {e}", v[0]))?)
                    }
                    "grep" => Val::S(grep(&v[0], &v[1]).join("\n")),
                    "contains" => Val::B(!v[1].trim().is_empty() && v[0].to_lowercase().contains(&v[1].to_lowercase())),
                    // Whole names only: "api" is not mentioned by "cart-api".
                    "mentions" => Val::B(!v[1].is_empty() && v[0].split(|c: char| !(c.is_alphanumeric() || c == '-' || c == '_')).any(|w| w == v[1])),
                    "like" => Val::B(like(&v[0], &v[1])),
                    // Did that tool, in this run, really print this?
                    "printed" => { let (want, by) = v.split_last().ok_or("printed needs a value")?; let want = want.trim(); Val::B(!want.is_empty() && self.cells.iter().any(|c| self.came_from(&c.name, by) && !(self.kernel >= 4 && self.flops.contains(&c.name)) && self.shows(&c.val.to_string(), want) && !(self.kernel >= 3 && self.given.get(&c.name).is_some_and(|g| says(g, want) || self.kernel >= 15 && tells(g, want))))) }
                    "words" => Val::L(words(&v[0])),
                    "rows" => Val::L(v[0].lines().filter(|l| !l.trim().is_empty()).map(String::from).collect()),
                    "first" => Val::S(v[0].lines().next().unwrap_or("").into()),
                    "last" => Val::S(v[0].lines().last().unwrap_or("").into()),
                    "lines" => Val::I(v[0].lines().count() as i64),
                    _ => return Err(format!("no function `{f}`")),
                }, d)
            }
            Expr::Ask(_) | Expr::Settle(..) => return Err("`ask` and `settle` must be the whole right-hand side of a `let`".into()),
        })
    }

    /// Tell the model what is new since it last looked. Append-only, so the prompt cache survives.
    pub fn publish(&mut self) -> String {
        let mut out = vec![];
        if self.policy == Policy::None { return String::new() }
        for c in &self.cells {
            if c.label != Label::Public || self.now.told.get(&c.name) == Some(&c.version) { continue }
            let s = c.val.to_string();
            let changed = if self.now.told.contains_key(&c.name) { " CHANGED, earlier contents are out of date" } else { "" };
            if self.policy == Policy::Eager || s.len() <= SMALL {
                let from = match self.watched.iter().find(|w| self.kernel >= 13 && w.0 == c.name) { Some((_, Expr::Call(f, a))) if f == "file" => format!(" (the file {})", show_expr(&a[0])), _ => String::new() };
                out.push(format!("{}{from}: {} = {}{changed}", c.name, c.ty, if s.contains('\n') { format!("\n<<<\n{s}\n>>>") } else if c.ty.nested() { s } else { format!("{s:?}") }));
                self.now.seen.insert(c.name.clone(), (c.version, "shown".into()));
            } else {
                let from = match self.watched.iter().find(|w| w.0 == c.name) { Some((_, Expr::Call(f, a))) if f == "file" => format!(" (the file {})", show_expr(&a[0])), Some((_, e)) => format!(" (what {} prints)", show_expr(e)), _ => String::new() };
                out.push(format!("{}{from}: {}, {} lines, NOT SHOWN, read it with search or open{changed}. Begins: {:?}", c.name, c.ty, s.lines().count(), clip(s.lines().next().unwrap_or(""), 90)));
            }
            self.now.told.insert(c.name.clone(), c.version);
        }
        if out.is_empty() { String::new() } else { format!("Values in scope:\n{}\n\n", out.join("\n")) }
    }
    pub fn read(&mut self, tool: &str, a: &Value, ask: &str, hoisted: bool) -> String {
        let n = a["name"].as_str().unwrap_or("");
        let Some(c) = self.get(n).filter(|c| c.label == Label::Public) else {
            if let Some(Tool { body: Body::Python(code), .. }) = self.tools.iter().find(|t| self.kernel >= 6 && t.twin.is_some() && t.name == n) {
                // One agent asked for the same short word line by line, got all of it every time, and ran out of steps.
                if self.kernel < 13 { return format!("The code of the word `{n}`:\n{code}") }
                let whole = format!("The code of the word `{n}`, all of it:\n{code}");
                return if self.msgs.iter().any(|m| m["content"].as_str().is_some_and(|s| s.contains(&whole))) { format!("You have already been shown all the code of `{n}`, further up. There is no more of it.") } else { whole };
            }
            return format!("No value named {n:?}. Available: {}", self.cells.iter().filter(|c| c.label == Label::Public).map(|c| c.name.as_str()).collect::<Vec<_>>().join(", "));
        };
        let (s, v) = (c.val.to_string(), c.version);
        let (out, how, key) = if tool == "search" {
            let p = a["pattern"].as_str().unwrap_or("");
            // Lift run-specific text back to the variable it came from, so the compiler can reuse the pattern.
            let mut key = p.to_lowercase();
            for b in self.cells.iter().filter(|b| b.label == Label::Public && b.name != n) { let t = b.val.to_string().to_lowercase(); if t.len() >= 4 && t.len() < 60 { key = key.replace(&t, &format!("{{{}}}", b.name)) } }
            let h = grep(&s, p);
            let more = h.len().saturating_sub(HITS);
            (if h.is_empty() { "no matching lines".into() } else { h[..h.len() - more].join("\n") + &if more > 0 { format!("\n... {more} more matches; narrow the pattern") } else { String::new() } }, format!("searched {p:?}"), key)
        } else {
            let from = a["line"].as_u64().unwrap_or(1).max(1) as usize - 1;
            let total = s.lines().count();
            let body: Vec<_> = s.lines().enumerate().skip(from).take(PAGE).map(|(i, l)| format!("{}: {l}", i + 1)).collect();
            (format!("{}\n(lines {}-{} of {total})", body.join("\n"), from + 1, (from + PAGE).min(total)), format!("opened from line {}", from + 1), (from + 1).to_string())
        };
        let how = match self.now.seen.get(n) { Some((ov, h)) if *ov == v && !h.contains(&how) => format!("{h}, {how}"), _ => how };
        let name = n.to_string();
        self.log.push(json!({"event": "read", "ask": ask, "name": name, "version": v, "tool": tool, "key": key, "hoisted": hoisted}));
        self.now.seen.insert(name, (v, how));
        self.cost.reads += 1;
        out
    }
    /// The model has given an answer. A test may now move the world.
    pub fn answered(&mut self) -> Result<(), String> {
        self.asks += 1;
        let due: Vec<_> = self.after.iter().filter(|a| a.0 == self.asks).cloned().collect();
        for (_, c, e) in due { self.log.push(json!({"event": "outside change", "name": c})); self.set(&c, &e)? }
        Ok(())
    }
    /// One model turn, recorded before anything is done about it.
    pub fn turn(&mut self, tools: &Value, site: &str, max: u32) -> Result<Reply, String> {
        self.keep()?;
        #[cfg(test)] self.shown.extend(self.msgs.iter().cloned());
        // Everything that could sway the choice: what was said, what was on offer, and how much it could say.
        let req = if self.kernel >= 2 { hash(&json!([self.msgs, tools, max])) } else { hash(&json!(self.msgs)) };
        let r = match self.model.turn(&self.msgs, tools, site, max, &req) {
            Ok(r) => r,
            // A refusal by the model server is part of what happened, so it is recorded too.
            Err(e) => { if e.starts_with("model error") { self.log.push(json!({"event": "turn", "ask": site, "request": req, "tool": "!error", "args": {"error": e}})) } return Err(e) }
        };
        self.cost.turns += 1; self.cost.ms += r.ms; self.cost.prompt += r.prompt; self.cost.cached += r.cached; self.cost.output += r.output; self.cost.peak = self.cost.peak.max(r.prompt);
        self.log.push(json!({"event": "turn", "ask": site, "request": req, "tool": r.tool, "args": r.args, "prompt": r.prompt, "cached": r.cached, "output": r.output}));
        if self.traced { let e = self.log.last_mut().unwrap(); if !r.forks.is_null() { e["forks"] = r.forks.clone() } if r.ms > 0 { e["ms"] = json!(r.ms) } if r.forced { e["forced"] = json!(true) } }
        // Written down the moment it arrives: a run killed while acting on this answer does not ask for it again.
        self.keep()?;
        let id = format!("c{}", self.msgs.len());
        self.msgs.push(json!({"role": "assistant", "content": "", "tool_calls": [{"id": id, "type": "function", "function": {"name": r.tool, "arguments": r.args.to_string()}}]}));
        Ok(r)
    }
    /// Put the recording on disk as it happens, so a run that is cut short can carry on.
    /// Nothing is written while catching up, or a second crash would lose what the first one left.
    pub fn keep(&mut self) -> Result<(), String> {
        let Some((path, n)) = &mut self.sink else { return Ok(()) };
        if self.model.catching_up() || self.world.catching_up() { return Ok(()) }
        let text = if *n == 0 { self.head.iter().map(|h| h.to_string() + "\n").collect::<String>() + &lines(&self.log) } else { lines(&self.log[*n - 1..]) };
        let e = |e: std::io::Error| format!("{}: {e}", path.display());
        // On the disk before the run goes on, so that a loss of power keeps what a kill keeps.
        use std::io::Write;
        if *n == 0 {
            let t = path.with_extension("tmp");
            std::fs::File::create(&t).and_then(|mut f| { f.write_all(text.as_bytes())?; f.sync_all() }).and_then(|_| std::fs::rename(&t, &*path)).map_err(e)?;
            let dir = path.parent().filter(|d| !d.as_os_str().is_empty()).unwrap_or(std::path::Path::new("."));
            std::fs::File::open(dir).and_then(|d| d.sync_all()).map_err(e)?;
        }
        else { std::fs::OpenOptions::new().append(true).open(&*path).and_then(|mut f| { f.write_all(text.as_bytes())?; f.sync_data() }).map_err(e)? }
        *n = self.log.len() + 1;
        Ok(())
    }
    fn ask(&mut self, site: &str, parts: &[Part], ty: &Ty, feedback: &str) -> Result<(Val, Deps), String> {
        let news = self.publish();
        let (q, quoted) = self.text(parts)?;
        self.may_tell(&quoted)?;
        self.now.seen.extend(quoted);
        let mut pre = String::new();
        for h in self.plan[format!("{}/{site}", self.agent.name)].as_array().cloned().unwrap_or_default() {
            let mut a = h.clone();
            let mut pat = h["pattern"].as_str().unwrap_or("").to_string();
            for c in self.cells.iter().filter(|c| c.label == Label::Public) { let k = format!("{{{}}}", c.name); if pat.contains(&k) { pat = pat.replace(&k, &c.val.to_string()); self.now.seen.insert(c.name.clone(), (c.version, "used by the plan".into())); } }
            if pat.contains('{') { continue }
            a["pattern"] = json!(pat);
            let tool = h["tool"].as_str().unwrap_or("search").to_string();
            let r = self.read(&tool, &a, site, true);
            pre += &format!("Already read for you, {tool} {} {pat:?}:\n{r}\n\n", h["name"].as_str().unwrap_or(""));
        }
        self.msgs.push(json!({"role": "user", "content": format!("{news}{pre}{feedback}Question: {q}\nAnswer type: {ty}")}));
        let schema = shape(ty);
        let f = |n: &str, d: &str, p: Value, r: Value| json!({"type": "function", "function": {"name": n, "description": d, "parameters": {"type": "object", "properties": p, "required": r}}});
        let mut tools = vec![f("answer", "Give the final answer.", json!({"value": schema}), json!(["value"]))];
        if self.policy == Policy::Cards {
            tools.push(f("search", "Find lines of a named value containing some text. Separate alternatives with |.", json!({"name": {"type": "string"}, "pattern": {"type": "string"}}), json!(["name", "pattern"])));
            tools.push(f("open", "Show 80 lines of a named value.", json!({"name": {"type": "string"}, "line": {"type": "integer", "description": "first line to show"}}), json!(["name"])));
        }
        let tools = json!(tools);
        for k in 0..12 {
            let r = self.turn(&tools, site, 200)?;
            let id = self.msgs.last().unwrap()["tool_calls"][0]["id"].clone();
            let mut done = None;
            let out = match r.tool.as_str() {
                "answer" => match typed(&r.args["value"], ty) { Ok(v) => { done = Some(v); "recorded".into() } Err(e) => e },
                "search" | "open" if self.policy == Policy::Cards => self.read(&r.tool, &r.args, site, false),
                t => format!("no tool {t:?}; call answer"),
            } + if k == 9 { "\nYou have read enough. Call answer now." } else { "" };
            self.msgs.push(json!({"role": "tool", "tool_call_id": id, "content": out}));
            if let Some(v) = done {
                // The belief is formed from what was seen *before* any outside change lands.
                let seen = self.now.seen.clone();
                self.answered()?;
                return Ok((v, seen));
            }
        }
        Err(format!("ask `{site}`: no answer after 12 turns"))
    }
    pub fn exec_let(&mut self, s: &Stmt, feedback: &str) -> Result<(), String> {
        let Kind::Let { name, ty, expr, src } = &s.kind else { return Ok(()) };
        let mut hint = feedback.to_string();
        let mut code = None;
        if let Expr::Settle(body, _) = expr {
            // Code gets the first try. Once its answer has been refused, only the model may answer.
            if feedback.is_empty() {
                let (mut found, mut d) = (vec![], Deps::new());
                let mut locals = vec![];
                self.compute(body, &mut found, &mut d, &mut locals)?;
                let mut one: Vec<String> = vec![];
                for x in found { if !one.contains(&x) { one.push(x) } }
                d.retain(|k, _| !locals.contains(k));
                let want = ty.clone().unwrap_or(Ty::Text);
                let v = if one.len() == 1 { typed(&json!(one[0]), &want).ok() } else { None };
                self.log.push(json!({"event": "settle", "ask": name, "found": one.iter().take(8).collect::<Vec<_>>(), "count": one.len(), "settled": v.is_some()}));
                if v.is_none() && (2..=8).contains(&one.len()) { hint = format!("Code has narrowed the answer to one of: {}.\n\n", one.join(", ")) }
                code = v.map(|v| (v, d));
            }
        }
        let by_code = code.is_some();
        let (val, deps, ty) = if let Some((v, d)) = code { (v, d, ty.clone().unwrap_or(Ty::Text)) }
        else if let Expr::Ask(p) | Expr::Settle(_, p) = expr {
            if feedback.is_empty() { let mut m = self.now.clone(); m.msgs = self.msgs.len(); self.marks.insert(name.clone(), m); }
            let t = ty.clone().unwrap_or(Ty::Text);
            let (v, mut d) = self.ask(name, p, &t, &hint)?;
            d.remove(name); // an earlier attempt at this belief is not evidence for it
            (v, d, t)
        } else {
            let (v, d) = self.eval(expr)?;
            let t = ty.clone().unwrap_or(match v { Val::S(_) => Ty::Text, Val::I(_) => Ty::Int, Val::B(_) => Ty::Bool, Val::L(_) => Ty::List });
            (v, d, t)
        };
        let mut deps = deps;
        for d in &self.control { for (k, v) in d { deps.entry(k.clone()).or_insert(v.clone()); } }
        let label = if deps.keys().any(|k| self.get(k).is_some_and(|c| c.label == Label::Secret)) { Label::Secret } else { Label::Public };
        self.declare(Cell { name: name.clone(), val, ty, label, version: 1, deps, cause: Deps::new(), origin: if by_code { "code".into() } else { src.clone() } });
        if matches!(expr, Expr::Ask(_) | Expr::Settle(..)) && !by_code { let v = self.get(name).unwrap().version; self.now.told.insert(name.clone(), v); self.now.seen.insert(name.clone(), (v, "its own answer".into())); }
        Ok(())
    }
    /// Walk the basis of a belief and report the beliefs formed from values that have since moved.
    /// A change that a belief itself caused does not count against that belief.
    pub fn stale(&self, n: &str, out: &mut Vec<(String, String)>) { self.stale_from(n, out, &mut vec![]) }
    fn stale_from(&self, n: &str, out: &mut Vec<(String, String)>, seen: &mut Vec<String>) {
        if seen.iter().any(|x| x == n) { return }
        seen.push(n.into());
        let Some(c) = self.get(n) else { return };
        for (d, (v, _)) in &c.deps {
            let cur = self.get(d).map_or(0, |x| x.version);
            let own = || { let mut r = vec![]; self.led_to(d, &mut r); r.iter().any(|x| x == n) };
            if cur != *v && !own() { out.push((n.to_string(), format!("`{n}` was formed from {d} v{v}, which is now v{cur}"))) }
            self.stale_from(d, out, seen);
        }
    }
    /// Everything a belief rests on, directly or through values computed from other values.
    fn led_to(&self, n: &str, out: &mut Vec<String>) {
        if out.iter().any(|x| x == n) { return }
        out.push(n.into());
        if let Some(c) = self.get(n) { for d in c.deps.keys().chain(c.cause.keys()) { self.led_to(d, out) } }
    }
    pub fn refused_basis(&self, name: &str, checks: &[Check]) -> Option<String> {
        let mut todo: Vec<String> = vec![name.into()];
        for c in checks { crate::check::refs(&c.expr, &mut todo) }
        let mut done: Vec<String> = vec![];
        while let Some(n) = todo.pop() {
            if done.contains(&n) { continue }
            if n != name && self.outcomes.iter().rev().find(|o| o.live && o.name == n).is_some_and(|o| !o.committed) { return Some(n) }
            if let Some(b) = self.tainted.get(&n) { return Some(b.clone()) }
            // Merely sharing a conversation with an earlier answer is not resting on it.
            if let Some(c) = self.get(&n) { todo.extend(c.deps.iter().filter(|(_, (_, how))| how != "its own answer").map(|(d, _)| d.clone())) }
            done.push(n);
        }
        None
    }
    /// Run a `settle` block: plain code over values, no model, nothing written outside it.
    fn compute(&mut self, b: &[Stmt], found: &mut Vec<String>, d: &mut Deps, locals: &mut Vec<String>) -> Result<bool, String> {
        let base = self.cells.len();
        let mut stopped = false;
        for s in b {
            match &s.kind {
                Kind::Let { name, expr, .. } => {
                    let (val, e) = self.eval(expr)?;
                    d.extend(e);
                    locals.push(name.clone());
                    self.cells.push(Cell { name: name.clone(), val, ty: Ty::Text, label: Label::Local, version: 1, deps: Deps::new(), cause: Deps::new(), origin: String::new() });
                }
                Kind::For { var, over, body } => {
                    let (v, e) = self.eval(over)?;
                    d.extend(e);
                    locals.push(var.clone());
                    for x in items(v) {
                        self.cells.push(Cell { name: var.clone(), val: Val::S(x), ty: Ty::Text, label: Label::Local, version: 1, deps: Deps::new(), cause: Deps::new(), origin: String::new() });
                        let r = self.compute(body, found, d, locals);
                        self.cells.pop();
                        if r? { break }
                    }
                }
                Kind::If { cond, then, other } => {
                    let (v, e) = self.eval(cond)?;
                    d.extend(e);
                    stopped = self.compute(if v == Val::B(true) { then } else { other }, found, d, locals)?;
                }
                Kind::Yield(e) => { let (v, e) = self.eval(e)?; d.extend(e); found.push(v.to_string()) }
                Kind::Stop => stopped = true,
                _ => return Err("a `settle` block only computes".into()),
            }
            if stopped { break }
        }
        self.cells.truncate(base);
        Ok(stopped)
    }
    /// A block is a scope for names *and* for the conversation. What the model read inside does not follow it out,
    /// so two passes of a loop cannot influence each other except through values the program assigns.
    fn scoped(&mut self, item: Option<Cell>, b: &'a [Stmt]) -> Result<bool, String> {
        let (cells, msgs, now, done) = (self.cells.len(), self.msgs.len(), self.now.clone(), self.outcomes.len());
        if let Some(c) = item { self.declare(c) }
        let stopped = self.block(b)?;
        self.msgs.truncate(msgs);
        self.now = now;
        let gone = self.cells.split_off(cells);
        // An outer value assigned from something inside now rests on whatever that rested on.
        let mut tainted = vec![];
        for c in &mut self.cells {
            let mut seen: Vec<String> = vec![];
            while let Some(k) = c.deps.keys().find(|k| gone.iter().any(|g| g.name == **k)).cloned() {
                c.deps.remove(&k);
                if seen.contains(&k) { continue }
                if self.outcomes.iter().rev().find(|o| o.live && o.name == k).is_some_and(|o| !o.committed) { tainted.push((c.name.clone(), k.clone())) }
                let g = gone.iter().find(|g| g.name == k).unwrap();
                for (d, v) in &g.deps { if *d != c.name && !seen.contains(d) { c.deps.entry(d.clone()).or_insert(v.clone()); } }
                seen.push(k);
            }
        }
        self.tainted.extend(tainted);
        for g in &gone { self.marks.remove(&g.name); }
        for o in &mut self.outcomes[done..] { o.live = false }
        Ok(stopped)
    }
    /// Whatever a branch or loop could have assigned rests on what decided it, even if it was not assigned.
    fn decided(&mut self, by: &Deps, blocks: &[&[Stmt]]) -> Result<(), String> {
        let mut names = vec![];
        for b in blocks { assigned(b, &mut names) }
        // Not setting a value the model can see would tell it what was decided.
        if let (Some(s), Some(c)) = (self.secret_among(by), self.cells.iter().find(|c| names.contains(&c.name) && c.label != Label::Secret)) { return Err(format!("KERNEL: `{s}` is secret, and `{}` would reveal it", c.name)) }
        for c in self.cells.iter_mut().filter(|c| names.contains(&c.name)) { for (k, v) in deciding(by) { if k != c.name { c.deps.entry(k).or_insert(v); } } }
        Ok(())
    }
    pub fn exec(&mut self) -> Result<(), String> {
        let r = self.block(&self.agent.body).map(|_| ());
        self.log.push(json!({"event": "end", "error": r.as_ref().err()}));
        r
    }
    fn block(&mut self, body: &'a [Stmt]) -> Result<bool, String> {
        for (i, s) in body.iter().enumerate() {
            match &s.kind {
                Kind::Let { .. } => self.exec_let(s, "")?,
                Kind::Set { cell, expr } => self.set(cell, expr)?,
                Kind::Commit { name, checks, revise } => self.commit(body, i, name, checks, *revise)?,
                Kind::For { var, over, body } => {
                    let (v, deps) = self.eval(over)?;
                    let label = if deps.keys().any(|k| self.get(k).is_some_and(|c| c.label == Label::Secret)) { Label::Secret } else { Label::Public };
                    self.control.push(deciding(&deps));
                    for x in items(v) {
                        let c = Cell { name: var.clone(), val: Val::S(x), ty: Ty::Text, label, version: 1, deps: deps.clone(), cause: Deps::new(), origin: show_expr(over) };
                        if self.scoped(Some(c), body)? { break }
                    }
                    self.control.pop();
                    self.decided(&deps, &[body])?;
                }
                Kind::If { cond, then, other } => {
                    let (v, deps) = self.eval(cond)?;
                    self.control.push(deciding(&deps));
                    let stopped = self.scoped(None, if v == Val::B(true) { then } else { other })?;
                    self.control.pop();
                    self.decided(&deps, &[then, other])?;
                    if stopped { return Ok(true) }
                }
                Kind::Reach { goal, within, grafts, coins, using, points } => match self.aims.iter().find(|a| a.name == *goal).cloned() {
                    Some(a) => self.reach_goal(&a, *grafts, *coins, using, points)?,
                    None => self.reach(goal, *within, *grafts, *coins, points, None)?,
                },
                Kind::Stop => return Ok(true),
                Kind::Yield(_) => return Err("`yield` outside `settle`".into()),
            }
        }
        Ok(false)
    }
    fn commit(&mut self, body: &'a [Stmt], at: usize, name: &str, checks: &[Check], revise: u32) -> Result<(), String> {
        let idx = |n: &str| body.iter().position(|s| matches!(&s.kind, Kind::Let { name, .. } if name == n));
        let mut notes = vec![];
        for attempt in 1.. {
            // Nothing may be built on an answer that was refused, however good it looks by itself.
            let v = self.verdict(name, checks, revise > 0)?;
            let ok = v.ok();
            let Verdict { failed, stale: st, on } = v;
            let mut left = failed.clone();
            let res: Vec<(String, bool)> = checks.iter().map(|c| (c.src.clone(), match left.iter().position(|f| *f == c.src) { Some(i) => { left.remove(i); false } None => true })).collect();
            if let Some(b) = &on { notes.push(format!("attempt {attempt}: rests on `{b}`, which was refused")) }
            let value = self.get(name).unwrap().val.to_string();
            self.log.push(json!({"event": "commit", "name": name, "ok": ok, "attempt": attempt, "value": clip(&value, 200), "failed": failed, "rests_on_refused": on, "stale": st.iter().map(|x| &x.1).collect::<Vec<_>>()}));
            for s in &st { notes.push(format!("attempt {attempt}: stale, {}", s.1)) }
            for f in &failed { notes.push(format!("attempt {attempt}: {:?} failed {f}", clip(&value, 60))) }
            let first = st.iter().filter_map(|s| idx(&s.0)).min();
            // Outdated because of something outside this block: it cannot be redone from here.
            let stuck = !st.is_empty() && first.is_none();
            if ok || attempt > revise || on.is_some() || stuck {
                let basis = self.get(name).unwrap().deps.clone();
                let mut reach = vec![];
                self.led_to(name, &mut reach);
                let unopened = self.cells.iter().filter(|c| c.label == Label::Public && !reach.contains(&c.name) && self.now.told.contains_key(&c.name)).map(|c| c.name.clone()).collect();
                let settled = self.get(name).unwrap().origin == "code";
                self.outcomes.push(Outcome { name: name.into(), committed: ok, attempts: attempt, value, checks: res, basis, unopened, notes, live: true, settled });
                return Ok(());
            }
            let Some(first) = first else {
                self.exec_let(&body[idx(name).unwrap()], &format!("Your previous answer {:?} was rejected because this was false: {}. Look again.\n\n", clip(&value, 120), failed.join("; ")))?;
                continue;
            };
            // Stale: rewind the conversation to before the first outdated belief, so old contents cannot leak into the new one.
            if let Some(m) = (first..at).filter_map(|i| if let Kind::Let { name, .. } = &body[i].kind { self.marks.get(name) } else { None }).next().cloned() { self.msgs.truncate(m.msgs); self.now = m; }
            // Everything about to be recomputed is hidden until it is, for the same reason.
            for s in &body[first..at] { if let Kind::Let { name, .. } = &s.kind { if let Some(c) = self.cells.iter_mut().find(|c| c.name == *name && c.label == Label::Public) { c.label = Label::Local } } }
            for i in first..at { self.exec_let(&body[i], "")? }
        }
        Ok(())
    }
}
/// The same words that `mentions` can match, once each, in order.
pub fn words(t: &str) -> Vec<String> {
    let mut seen = std::collections::HashSet::new();
    t.split(|c: char| !(c.is_alphanumeric() || c == '-' || c == '_')).filter(|w| !w.is_empty() && seen.insert(*w)).map(String::from).collect()
}
/// Shape of a word: `#` is a run of digits, `*` is a run of letters, `-` and `_`; anything else is itself.
/// Is this, by itself, a word or a line of the text?
fn says(t: &str, want: &str) -> bool {
    let want = want.trim();
    t.lines().any(|l| l.trim() == want) || t.split(|c: char| c.is_whitespace() || "()[]{},;:=\"'|".contains(c)).any(|w| w.trim_end_matches('.') == want)
}
/// Several values in one: it is the values that count, not the spacing or the order of the keys.
fn holds(t: &str, want: &str) -> bool { want.trim().starts_with(['[', '{']) && serde_json::from_str::<Value>(want.trim()).is_ok_and(|w| t.lines().any(|l| serde_json::from_str::<Value>(l.trim()).is_ok_and(|x| alike(&x, &w)))) }
/// An answer of names with their amounts, "Ash & Co 12.00; Birch Ltd 3.50": does the text give every name its own amount?
/// The name and then the amount, on one line, before any other of the names. Spacing, order, and what stands between do not matter.
fn tells(t: &str, want: &str) -> bool {
    #[derive(PartialEq, Clone, Debug)]
    enum W { Name(String), Num(f64) }
    fn read(s: &str) -> Vec<W> {
        let c: Vec<char> = s.chars().collect(); let (mut v, mut i) = (vec![], 0);
        while i < c.len() {
            if !c[i].is_alphanumeric() { i += 1; continue }
            let from = i;
            while i < c.len() && (c[i].is_alphanumeric() || matches!(c[i], '.' | ',') && c.get(i + 1).is_some_and(char::is_ascii_digit) && c[i - 1].is_ascii_digit()) { i += 1 }
            let w: String = c[from..i].iter().collect();
            // A minus, or brackets as bookkeepers write them, with perhaps a pound sign between.
            let mut b = from; while b > 0 && matches!(c[b - 1], '£' | '$' | '€') { b -= 1 }
            let less = b > 0 && (c[b - 1] == '-' && !(b > 1 && c[b - 2].is_alphanumeric()) || c[b - 1] == '(' && c.get(i) == Some(&')') && !(b > 1 && c[b - 2].is_alphanumeric()));
            v.push(match w.replace(',', "").parse::<f64>() { Ok(n) if w.starts_with(|c: char| c.is_ascii_digit()) => W::Num(if less { -n } else { n }), _ => W::Name(w.to_lowercase()) });
        }
        v
    }
    let parts: Vec<Vec<W>> = match serde_json::from_str::<Value>(want.trim()) {
        Ok(Value::Object(m)) => m.iter().map(|(k, x)| read(&format!("{k} {}", x.as_str().map_or_else(|| x.to_string(), String::from)))).collect(),
        Ok(_) => return false,
        Err(_) => want.split([';', '\n']).filter(|p| !p.trim().is_empty()).map(read).collect(),
    };
    // Each part is a name and one amount at its end. Anything else is for the exact rule.
    let Some(parts) = parts.into_iter().map(|mut p| match p.pop() { Some(W::Num(n)) if p.iter().any(|w| matches!(w, W::Name(_))) => Some((p, n)), _ => None }).collect::<Option<Vec<_>>>().filter(|p| !p.is_empty()) else { return false };
    let lines: Vec<Vec<W>> = t.lines().map(read).collect();
    let at = |l: &[W], name: &[W]| (0..l.len()).filter(|i| l[*i..].starts_with(name)).collect::<Vec<_>>();
    parts.iter().all(|(name, n)| lines.iter().any(|l| at(l, name).into_iter().any(|i| {
        let from = i + name.len();
        let to = parts.iter().filter(|(o, _)| o != name).flat_map(|(o, _)| at(l, o)).filter(|j| *j >= from).min().unwrap_or(l.len());
        l[from..to].contains(&W::Num(*n))
    })))
}
fn alike(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Array(x), Value::Array(y)) => x.len() == y.len() && x.iter().zip(y).all(|(p, q)| alike(p, q)),
        (Value::Object(x), Value::Object(y)) => x.len() == y.len() && x.iter().all(|(k, p)| y.get(k).is_some_and(|q| alike(p, q))),
        (Value::Array(_) | Value::Object(_), _) | (_, Value::Array(_) | Value::Object(_)) => false,
        _ => { let s = |v: &Value| v.as_str().map_or_else(|| v.to_string(), String::from); s(a) == s(b) || crate::world::same_number(&s(a), &s(b)) }
    }
}
pub fn like(s: &str, shape: &str) -> bool {
    fn go(s: &[char], p: &[char]) -> bool {
        match p.first() {
            None => s.is_empty(),
            Some(k @ ('#' | '*')) => {
                let ok = |c: &char| if *k == '#' { c.is_ascii_digit() } else { c.is_alphabetic() || *c == '-' || *c == '_' };
                let n = s.iter().take_while(|c| ok(c)).count();
                (1..=n).rev().any(|i| go(&s[i..], &p[1..]))
            }
            Some(c) => s.first() == Some(c) && go(&s[1..], &p[1..]),
        }
    }
    go(&s.chars().collect::<Vec<_>>(), &shape.chars().collect::<Vec<_>>())
}
/// What a run may be given beyond its program and data.
#[derive(Default)]
pub struct Extra { /** what an earlier recording says happened outside the model */ pub past: Vec<Value>, /** repeat only, never act */ pub replay: bool, pub planning: bool, /** which model, seed and program this was */ pub by: Value, /** 0 for a new run */ pub kernel: u64, /** the recording this one left, and where */ pub fork: Value, pub work: Option<PathBuf>, pub approved: Vec<String>, pub sink: Option<PathBuf> }
/// Run an agent and return its full recording: a header, then every event in order.
pub fn record<'a>(file: &str, p: &'a Program, model: Model, policy: Policy, plan: Value, data: PathBuf, x: Extra) -> Result<(Vec<Value>, Rt<'a>, Result<(), String>), String> {
    let ag = p.agents.first().ok_or("no agent")?;
    let mut head = json!({"event": "run", "program": file, "policy": format!("{policy:?}").to_lowercase(), "data": data, "plan": plan});
    if !p.tools.is_empty() { head["approved"] = json!(x.approved) }
    if !x.by.is_null() { head["by"] = x.by }
    if !x.fork.is_null() { head["fork"] = x.fork }
    if x.planning { head["planning"] = json!(true) }
    let world = if p.tools.is_empty() { World::plain(data) } else { World::open(&data, x.work, x.past, !x.replay)? };
    let mut world = world;
    let kernel = if x.kernel > 0 { x.kernel } else if reach::has_reach(&ag.body) { KERNEL } else { 1 };
    if kernel >= 2 { head["kernel"] = json!(kernel) }
    world.kernel = kernel;
    if kernel >= 5 { world.words = p.tools.iter().filter(|t| t.twin.is_some()).cloned().collect() }
    let mut r = Rt::new(p, ag, model, policy, plan, world, &[], vec![])?;
    r.kernel = kernel;
    r.approved = x.approved;
    r.planning = x.planning;
    r.head = Some(head.clone());
    r.sink = x.sink.map(|s| (s, 0));
    let res = r.exec();
    r.keep()?;
    Ok((std::iter::once(head).chain(r.log.iter().cloned()).collect(), r, res))
}
pub fn lines(v: &[Value]) -> String { v.iter().map(|v| v.to_string() + "\n").collect() }
pub fn read_log(f: &str) -> Result<Vec<Value>, String> { Ok(std::fs::read_to_string(f).map_err(|e| format!("{f}: {e}"))?.lines().filter_map(|l| serde_json::from_str(l).ok()).collect()) }
fn deciding(d: &Deps) -> Deps { d.iter().map(|(k, v)| (k.clone(), (v.0, "decided whether this ran".into()))).collect() }
fn assigned(b: &[Stmt], out: &mut Vec<String>) { for s in b { match &s.kind { Kind::Set { cell, .. } => out.push(cell.clone()), Kind::For { body, .. } => assigned(body, out), Kind::If { then, other, .. } => { assigned(then, out); assigned(other, out) } _ => {} } } }
fn items(v: Val) -> Vec<String> { match v { Val::L(v) => v, v => v.to_string().lines().filter(|l| !l.trim().is_empty()).map(String::from).collect() } }
pub fn clip(s: &str, n: usize) -> String { if s.chars().count() <= n { s.into() } else { s.chars().take(n).collect::<String>() + "…" } }
/// Every value has one written form, so that what a word prints and what a driver claims can be compared. `words14.py` writes the same.
fn written(v: &Value, ty: &Ty) -> Result<Value, String> {
    let s = v.as_str().map(|x| x.trim().to_string()).unwrap_or_else(|| v.to_string());
    // A driver may give a list as text that holds one.
    if let (true, Some(x)) = (ty.nested(), v.as_str()) { return written(&serde_json::from_str(x).ok().filter(|x: &Value| !x.is_string()).ok_or(format!("{s:?} is not {ty}"))?, ty) }
    let digits = |x: &str, n: usize| x.len() == n && x.bytes().all(|b| b.is_ascii_digit());
    Ok(match ty {
        Ty::Money => {
            let (sign, n) = s.strip_prefix('-').map_or(("", s.as_str()), |n| ("-", n)); let (whole, part) = n.split_once('.').unwrap_or((n, ""));
            if whole.is_empty() || !whole.bytes().chain(part.bytes()).all(|b| b.is_ascii_digit()) || n.ends_with('.') || part.trim_end_matches('0').len() > 2 { return Err(format!("{s:?} is not Money: write a plain number with whole pennies, like 1234.50")) }
            let whole = whole.trim_start_matches('0'); let n = format!("{}.{:0<2}", if whole.is_empty() { "0" } else { whole }, &part[..part.len().min(2)]);
            json!(if n == "0.00" { n } else { format!("{sign}{n}") })
        }
        Ty::Date => { let p: Vec<&str> = s.split('-').collect(); let ok = p.len() == 3 && digits(p[0], 4) && digits(p[1], 2) && digits(p[2], 2) && { let (y, m, d): (u32, u32, u32) = (p[0].parse().unwrap(), p[1].parse().unwrap(), p[2].parse().unwrap()); (1..=12).contains(&m) && d >= 1 && d <= [31, if y % 4 == 0 && (y % 100 != 0 || y % 400 == 0) { 29 } else { 28 }, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31][m as usize - 1] }; if !ok { return Err(format!("{s:?} is not a Date: write it like 2026-02-28")) } json!(s) }
        Ty::Many(t) => Value::Array(v.as_array().ok_or(format!("{s:?} is not {ty}"))?.iter().map(|x| written(x, t)).collect::<Result<_, _>>()?),
        Ty::Map(t) => { let mut m: Vec<(&String, &Value)> = v.as_object().ok_or(format!("{s:?} is not {ty}"))?.iter().collect(); m.sort_by_key(|x| x.0); Value::Object(m.into_iter().map(|(k, x)| Ok((k.clone(), written(x, t)?))).collect::<Result<_, String>>()?) }
        Ty::Table => Value::Array(v.as_array().ok_or(format!("{s:?} is not {ty}"))?.iter().map(|x| written(x, &Ty::Map(Box::new(Ty::Text)))).collect::<Result<_, _>>()?),
        Ty::Text | Ty::Col(_) if !v.is_null() && !v.is_array() && !v.is_object() => json!(v.as_str().map_or(s, String::from)),
        Ty::Count => json!(s.parse::<i64>().ok().filter(|n| *n >= 1).ok_or(format!("{s:?} is not a Count: it must be 1 or more"))?),
        Ty::Int => json!(s.parse::<i64>().map_err(|_| format!("{s:?} is not an Int"))?), Ty::Bool => json!(s.parse::<bool>().map_err(|_| format!("{s:?} is not true or false"))?),
        Ty::OneOf(o) if o.contains(&s) => json!(s),
        _ => return Err(format!("{s:?} is not {ty}")),
    })
}
/// The shape of a value, for a model that has to give one.
pub fn shape(ty: &Ty) -> Value {
    match ty {
        Ty::Int => json!({"type": "integer"}), Ty::Count => json!({"type": "integer", "minimum": 1}), Ty::Bool => json!({"type": "boolean"}), Ty::Text => json!({"type": "string"}), Ty::List => json!({"type": "array", "items": {"type": "string"}}), Ty::OneOf(v) => json!({"type": "string", "enum": v}),
        Ty::Money => json!({"type": "string", "description": "an amount with whole pennies, like 1234.50"}), Ty::Date => json!({"type": "string", "description": "a date like 2026-02-28"}),
        Ty::Col(c) => { let (f, k) = c.split_once('.').unwrap_or((c, "")); json!({"type": "string", "description": format!("as in the column {k} of {f}.csv")}) }
        Ty::Many(t) => json!({"type": "array", "items": shape(t)}), Ty::Map(t) => json!({"type": "object", "additionalProperties": shape(t)}), Ty::Table => json!({"type": "array", "items": {"type": "object", "additionalProperties": {"type": "string"}}}),
    }
}
pub fn typed(v: &Value, ty: &Ty) -> Result<Val, String> {
    let s = v.as_str().map(|x| x.trim().to_string()).unwrap_or_else(|| v.to_string());
    match ty {
        Ty::List => v.as_array().map(|a| Val::L(a.iter().map(|x| x.as_str().map_or(x.to_string(), String::from)).collect())).ok_or(format!("{s:?} is not a list")),
        Ty::Text if !v.is_null() => Ok(Val::S(s)), Ty::Int => s.parse().map(Val::I).map_err(|_| format!("{s:?} is not an Int")),
        Ty::Count => s.parse().ok().filter(|n| *n >= 1).map(Val::I).ok_or(format!("{s:?} is not a Count: it must be 1 or more")),
        Ty::Bool => s.parse().map(Val::B).map_err(|_| format!("{s:?} is not true or false")),
        Ty::OneOf(o) if o.contains(&s) => Ok(Val::S(s)),
        Ty::Money | Ty::Date | Ty::Table | Ty::Col(_) | Ty::Many(_) | Ty::Map(_) => written(v, ty).map(|w| Val::S(w.as_str().map_or_else(|| w.to_string(), String::from))),
        _ => Err(format!("{s:?} is not {ty}")),
    }
}
#[cfg(test)]
mod layout {
    use super::tells;
    #[test]
    fn what_counts_is_what_it_says() {
        let want = "Ash & Co 1,250.00; Birch Ltd -3.50; Fox & Finch Ltd 0.00";
        for t in ["Ash & Co 1250.00\nBirch Ltd -3.50\nFox & Finch Ltd 0.00", "{'Ash & Co': Decimal('1250.00'), 'Birch Ltd': Decimal('-3.50'), 'Fox & Finch Ltd': Decimal('0.00')}",
            "Fox & Finch Ltd: £0.00 | Ash & Co: £1,250.00 | Birch Ltd: -£3.50", "Ash & Co 2000.00 0 750.00 => 1250.00\nBirch Ltd (3.50)\nFox & Finch Ltd 10 10 => 0"] { assert!(tells(t, want), "{t}") }
        for t in ["Ash & Co 1250.00\nBirch Ltd 3.50\nFox & Finch Ltd 0.00", "Ash & Co 1250.00\nBirch Ltd -3.50", "Ash & Co -3.50; Birch Ltd 1250.00; Fox & Finch Ltd 0.00", "1250.00 -3.50 0.00", "Ash & Co 1250.01\nBirch Ltd -3.50\nFox & Finch Ltd 0.00",
            "Ash & Co\n1250.00\nBirch Ltd -3.50\nFox & Finch Ltd 0.00"] { assert!(!tells(t, want), "{t}") }
        assert!(tells("Ash & Co 12.00", r#"{"Ash & Co": "12.00"}"#) && !tells("12", "12") && !tells("a b", "a") && !tells("x", "") && !tells("a 1", "[1]"));
    }
    #[test]
    fn real_answers() {
        let Ok(f) = std::env::var("TELLS") else { return };
        let v: Vec<(String, String)> = serde_json::from_str(&std::fs::read_to_string(&f).unwrap()).unwrap();
        std::fs::write(format!("{f}.out"), serde_json::to_string(&v.iter().map(|(t, w)| tells(t, w)).collect::<Vec<_>>()).unwrap()).unwrap();
    }
}
