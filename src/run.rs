//! The runtime: a versioned store, the transcript, and commit.
//! Every value has a version. Every belief remembers which versions it was formed from.
use crate::{model::*, syntax::*};
use serde_json::{json, Value};
use std::{collections::BTreeMap, path::PathBuf};

#[derive(Clone, Debug, PartialEq)]
pub enum Val { S(String), I(i64), B(bool) }
impl std::fmt::Display for Val { fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result { match self { Val::S(s) => write!(f, "{s}"), Val::I(i) => write!(f, "{i}"), Val::B(b) => write!(f, "{b}") } } }

/// How a belief came to depend on a value.
pub type Deps = BTreeMap<String, (u32, String)>;
pub struct Cell { pub name: String, pub val: Val, pub ty: Ty, pub label: Label, pub version: u32, pub deps: Deps, pub origin: String }
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Policy { None, Eager, Cards }

#[derive(Clone, Default)]
struct Mark { msgs: usize, told: BTreeMap<String, u32>, seen: Deps }
pub struct Outcome { pub name: String, pub committed: bool, pub attempts: u32, pub value: String, pub checks: Vec<(String, bool)>, pub basis: Deps, pub unopened: Vec<String>, pub notes: Vec<String> }
#[derive(Default)]
pub struct Cost { pub turns: u64, pub prompt: u64, pub cached: u64, pub output: u64, pub reads: u64, pub peak: u64 }

pub struct Rt<'a> {
    pub cells: Vec<Cell>, pub outcomes: Vec<Outcome>, pub cost: Cost, pub log: Vec<Value>,
    agent: &'a Agent, model: Model, policy: Policy, plan: Value, data: PathBuf,
    msgs: Vec<Value>, now: Mark, marks: BTreeMap<String, Mark>, asks: usize, after: Vec<(usize, String, Expr)>,
}
const SMALL: usize = 200;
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
    pub fn new(p: &Program, agent: &'a Agent, model: Model, policy: Policy, plan: Value, data: PathBuf, with: &[(String, Expr)], after: Vec<(usize, String, Expr)>) -> Result<Self, String> {
        let mut r = Rt { cells: vec![], outcomes: vec![], cost: Cost::default(), log: vec![], agent, model, policy, plan, data, msgs: vec![json!({"role": "system", "content": SYSTEM})],
            now: Mark::default(), marks: BTreeMap::new(), asks: 0, after };
        for f in &p.contexts.iter().find(|c| c.name == agent.ctx).ok_or("no such context")?.fields {
            let name = format!("{}.{}", agent.param, f.name);
            let over = with.iter().find(|(n, _)| *n == name);
            let (val, _) = r.eval(over.map_or(&f.init, |x| &x.1))?;
            r.declare(Cell { name, val, ty: f.ty.clone(), label: f.label, version: 1, deps: Deps::new(), origin: f.src.clone() });
        }
        if let Some((n, _)) = with.iter().find(|(n, _)| r.get(n).is_none()) { return Err(format!("`with {n}`: no such field")) }
        Ok(r)
    }
    pub fn get(&self, n: &str) -> Option<&Cell> { self.cells.iter().find(|c| c.name == n) }
    pub fn declare(&mut self, c: Cell) {
        self.log.push(json!({"event": "value", "name": c.name, "version": c.version, "from": c.deps.iter().map(|(k, v)| format!("{k}@{}", v.0)).collect::<Vec<_>>(),
            "value": if c.label == Label::Secret { "<secret>".into() } else { clip(&c.val.to_string(), 300) }}));
        match self.cells.iter_mut().find(|x| x.name == c.name) { Some(x) => { let v = x.version + 1; *x = Cell { version: v, ..c } } None => self.cells.push(c) }
    }
    pub fn set(&mut self, n: &str, e: &Expr) -> Result<(), String> {
        let (val, deps) = self.eval(e)?;
        let c = self.get(n).ok_or(format!("no such value `{n}`"))?;
        let c = Cell { name: n.into(), val, ty: c.ty.clone(), label: c.label, version: c.version, deps, origin: "assignment".into() };
        self.declare(c);
        Ok(())
    }
    fn text(&self, p: &[Part]) -> Result<(String, Deps), String> {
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
            Expr::Call(f, a) if f == "committed" || f == "attempts" => {
                let Some(Expr::Ref(n)) = a.first() else { return Err(format!("`{f}` takes a belief name")) };
                let o = self.outcomes.iter().rev().find(|o| o.name == *n);
                (if f == "committed" { Val::B(o.is_some_and(|o| o.committed)) } else { Val::I(o.map_or(0, |o| o.attempts as i64)) }, Deps::new())
            }
            Expr::Call(f, a) => {
                let (mut v, mut d) = (vec![], Deps::new());
                for x in a { let (y, e) = self.eval(x)?; v.push(y.to_string()); d.extend(e) }
                (match f.as_str() {
                    "file" => {
                        if v[0].contains("..") || v[0].starts_with('/') { return Err(format!("file({:?}): must stay inside the data directory", v[0])) }
                        Val::S(std::fs::read_to_string(self.data.join(&v[0])).map_err(|e| format!("file({:?}): {e}", v[0]))?)
                    }
                    "grep" => Val::S(grep(&v[0], &v[1]).join("\n")),
                    "contains" => Val::B(!v[1].trim().is_empty() && v[0].to_lowercase().contains(&v[1].to_lowercase())),
                    // Whole names only: "api" is not mentioned by "cart-api".
                    "mentions" => Val::B(!v[1].is_empty() && v[0].split(|c: char| !(c.is_alphanumeric() || c == '-' || c == '_')).any(|w| w == v[1])),
                    "first" => Val::S(v[0].lines().next().unwrap_or("").into()),
                    "last" => Val::S(v[0].lines().last().unwrap_or("").into()),
                    "lines" => Val::I(v[0].lines().count() as i64),
                    _ => return Err(format!("no function `{f}`")),
                }, d)
            }
            Expr::Ask(_) => return Err("`ask` must be the whole right-hand side of a `let`".into()),
        })
    }

    /// Tell the model what is new since it last looked. Append-only, so the prompt cache survives.
    fn publish(&mut self) -> String {
        let mut out = vec![];
        if self.policy == Policy::None { return String::new() }
        for c in &self.cells {
            if c.label != Label::Public || self.now.told.get(&c.name) == Some(&c.version) { continue }
            let s = c.val.to_string();
            let changed = if self.now.told.contains_key(&c.name) { " CHANGED, earlier contents are out of date" } else { "" };
            if self.policy == Policy::Eager || s.len() <= SMALL {
                out.push(format!("{}: {} = {}{changed}", c.name, c.ty, if s.contains('\n') { format!("\n<<<\n{s}\n>>>") } else { format!("{s:?}") }));
                self.now.seen.insert(c.name.clone(), (c.version, "shown".into()));
            } else {
                out.push(format!("{}: {}, {} lines, NOT SHOWN, read it with search or open{changed}. Begins: {:?}", c.name, c.ty, s.lines().count(), clip(s.lines().next().unwrap_or(""), 90)));
            }
            self.now.told.insert(c.name.clone(), c.version);
        }
        if out.is_empty() { String::new() } else { format!("Values in scope:\n{}\n\n", out.join("\n")) }
    }
    fn read(&mut self, tool: &str, a: &Value, ask: &str, hoisted: bool) -> String {
        let n = a["name"].as_str().unwrap_or("");
        let Some(c) = self.get(n).filter(|c| c.label == Label::Public) else {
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
    fn ask(&mut self, site: &str, parts: &[Part], ty: &Ty, feedback: &str) -> Result<(Val, Deps), String> {
        let news = self.publish();
        let (q, quoted) = self.text(parts)?;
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
        let schema = match ty { Ty::Int => json!({"type": "integer"}), Ty::Bool => json!({"type": "boolean"}), Ty::Text => json!({"type": "string"}), Ty::OneOf(v) => json!({"type": "string", "enum": v}) };
        let f = |n: &str, d: &str, p: Value, r: Value| json!({"type": "function", "function": {"name": n, "description": d, "parameters": {"type": "object", "properties": p, "required": r}}});
        let mut tools = vec![f("answer", "Give the final answer.", json!({"value": schema}), json!(["value"]))];
        if self.policy == Policy::Cards {
            tools.push(f("search", "Find lines of a named value containing some text. Separate alternatives with |.", json!({"name": {"type": "string"}, "pattern": {"type": "string"}}), json!(["name", "pattern"])));
            tools.push(f("open", "Show 80 lines of a named value.", json!({"name": {"type": "string"}, "line": {"type": "integer", "description": "first line to show"}}), json!(["name"])));
        }
        let tools = json!(tools);
        for k in 0..12 {
            let req = hash(&json!(self.msgs));
            let r = self.model.turn(&self.msgs, &tools, site)?;
            self.cost.turns += 1; self.cost.prompt += r.prompt; self.cost.cached += r.cached; self.cost.output += r.output; self.cost.peak = self.cost.peak.max(r.prompt);
            self.log.push(json!({"event": "turn", "ask": site, "request": req, "tool": r.tool, "args": r.args, "prompt": r.prompt, "cached": r.cached, "output": r.output}));
            let id = format!("c{}", self.msgs.len());
            self.msgs.push(json!({"role": "assistant", "content": "", "tool_calls": [{"id": id, "type": "function", "function": {"name": r.tool, "arguments": r.args.to_string()}}]}));
            let mut done = None;
            let out = match r.tool.as_str() {
                "answer" => match typed(&r.args["value"], ty) { Ok(v) => { done = Some(v); "recorded".into() } Err(e) => e },
                "search" | "open" if self.policy == Policy::Cards => self.read(&r.tool, &r.args, site, false),
                t => format!("no tool {t:?}; call answer"),
            } + if k == 9 { "\nYou have read enough. Call answer now." } else { "" };
            self.msgs.push(json!({"role": "tool", "tool_call_id": id, "content": out}));
            if let Some(v) = done {
                self.asks += 1;
                let due: Vec<_> = self.after.iter().filter(|a| a.0 == self.asks).cloned().collect();
                // The belief is formed from what was seen *before* any outside change lands.
                let seen = self.now.seen.clone();
                for (_, c, e) in due { self.log.push(json!({"event": "outside change", "name": c})); self.set(&c, &e)? }
                return Ok((v, seen));
            }
        }
        Err(format!("ask `{site}`: no answer after 12 turns"))
    }
    pub fn exec_let(&mut self, s: &Stmt, feedback: &str) -> Result<(), String> {
        let Kind::Let { name, ty, expr, src } = &s.kind else { return Ok(()) };
        let (val, deps, ty) = if let Expr::Ask(p) = expr {
            if feedback.is_empty() { let mut m = self.now.clone(); m.msgs = self.msgs.len(); self.marks.insert(name.clone(), m); }
            let t = ty.clone().unwrap_or(Ty::Text);
            let (v, mut d) = self.ask(name, p, &t, feedback)?;
            d.remove(name); // an earlier attempt at this belief is not evidence for it
            (v, d, t)
        } else {
            let (v, d) = self.eval(expr)?;
            let t = ty.clone().unwrap_or(match v { Val::S(_) => Ty::Text, Val::I(_) => Ty::Int, Val::B(_) => Ty::Bool });
            (v, d, t)
        };
        let label = if deps.keys().any(|k| self.get(k).is_some_and(|c| c.label == Label::Secret)) { Label::Secret } else { Label::Public };
        self.declare(Cell { name: name.clone(), val, ty, label, version: 1, deps, origin: src.clone() });
        if matches!(expr, Expr::Ask(_)) { let v = self.get(name).unwrap().version; self.now.told.insert(name.clone(), v); self.now.seen.insert(name.clone(), (v, "its own answer".into())); }
        Ok(())
    }
    /// Walk the basis of a belief and report the beliefs formed from values that have since moved.
    fn stale(&self, n: &str, out: &mut Vec<(String, String)>) {
        let Some(c) = self.get(n) else { return };
        for (d, (v, _)) in &c.deps {
            let cur = self.get(d).map_or(0, |x| x.version);
            let hit = (n.to_string(), format!("`{n}` was formed from {d} v{v}, which is now v{cur}"));
            if cur != *v && !out.contains(&hit) { out.push(hit) }
            if d != n { self.stale(d, out) }
        }
    }
    /// Everything a belief rests on, directly or through values computed from other values.
    fn reach(&self, n: &str, out: &mut Vec<String>) {
        if out.iter().any(|x| x == n) { return }
        out.push(n.into());
        if let Some(c) = self.get(n) { for d in c.deps.keys() { self.reach(d, out) } }
    }
    fn refused_basis(&self, name: &str, checks: &[Check]) -> Option<String> {
        let mut todo: Vec<String> = vec![name.into()];
        for c in checks { crate::check::refs(&c.expr, &mut todo) }
        let mut done: Vec<String> = vec![];
        while let Some(n) = todo.pop() {
            if done.contains(&n) { continue }
            if n != name && self.outcomes.iter().rev().find(|o| o.name == n).is_some_and(|o| !o.committed) { return Some(n) }
            // Merely sharing a conversation with an earlier answer is not resting on it.
            if let Some(c) = self.get(&n) { todo.extend(c.deps.iter().filter(|(_, (_, how))| how != "its own answer").map(|(d, _)| d.clone())) }
            done.push(n);
        }
        None
    }
    pub fn exec(&mut self) -> Result<(), String> {
        let body = &self.agent.body;
        for (i, s) in body.iter().enumerate() {
            match &s.kind {
                Kind::Let { .. } => self.exec_let(s, "")?,
                Kind::Set { cell, expr } => self.set(cell, expr)?,
                Kind::Commit { name, checks, revise } => self.commit(i, name, checks, *revise)?,
            }
        }
        Ok(())
    }
    fn commit(&mut self, at: usize, name: &str, checks: &[Check], revise: u32) -> Result<(), String> {
        let body = &self.agent.body;
        let idx = |n: &str| body.iter().position(|s| matches!(&s.kind, Kind::Let { name, .. } if name == n));
        let mut notes = vec![];
        for attempt in 1.. {
            let mut st = vec![];
            self.stale(name, &mut st);
            let mut res = vec![];
            for c in checks { res.push((c.src.clone(), self.eval(&c.expr)?.0 == Val::B(true))) }
            let failed: Vec<_> = res.iter().filter(|r| !r.1).map(|r| r.0.clone()).collect();
            // Nothing may be built on an answer that was refused, however good it looks by itself.
            let on = self.refused_basis(name, checks);
            if let Some(b) = &on { notes.push(format!("attempt {attempt}: rests on `{b}`, which was refused")) }
            let ok = st.is_empty() && failed.is_empty() && on.is_none();
            let value = self.get(name).unwrap().val.to_string();
            self.log.push(json!({"event": "commit", "name": name, "ok": ok, "attempt": attempt, "value": clip(&value, 200), "failed": failed, "rests_on_refused": on, "stale": st.iter().map(|x| &x.1).collect::<Vec<_>>()}));
            for s in &st { notes.push(format!("attempt {attempt}: stale, {}", s.1)) }
            for f in &failed { notes.push(format!("attempt {attempt}: {:?} failed {f}", clip(&value, 60))) }
            if ok || attempt > revise || on.is_some() {
                let basis = self.get(name).unwrap().deps.clone();
                let mut reach = vec![];
                self.reach(name, &mut reach);
                let unopened = self.cells.iter().filter(|c| c.label == Label::Public && !reach.contains(&c.name) && self.now.told.contains_key(&c.name)).map(|c| c.name.clone()).collect();
                self.outcomes.push(Outcome { name: name.into(), committed: ok, attempts: attempt, value, checks: res, basis, unopened, notes });
                return Ok(());
            }
            let Some(first) = st.iter().filter_map(|s| idx(&s.0)).min() else {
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
pub fn clip(s: &str, n: usize) -> String { if s.chars().count() <= n { s.into() } else { s.chars().take(n).collect::<String>() + "…" } }
fn typed(v: &Value, ty: &Ty) -> Result<Val, String> {
    let s = v.as_str().map(|x| x.trim().to_string()).unwrap_or_else(|| v.to_string());
    match ty {
        Ty::Text if !v.is_null() => Ok(Val::S(s)), Ty::Int => s.parse().map(Val::I).map_err(|_| format!("{s:?} is not an Int")),
        Ty::Bool => s.parse().map(Val::B).map_err(|_| format!("{s:?} is not true or false")),
        Ty::OneOf(o) if o.contains(&s) => Ok(Val::S(s)), _ => Err(format!("{s:?} is not {ty}")),
    }
}
