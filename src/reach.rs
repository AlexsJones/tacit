//! Free movement between waypoints. Inference picks the way; this decides arrival.
use crate::{check::check_reach, run::*, syntax::*};
use serde_json::{json, Value};
use std::collections::BTreeMap;

pub const SYSTEM: &str = "You work inside a program that has laid out waypoints. A waypoint is something that must verifiably be reached. You choose the way: \
read values, use tools, and call `arrive_NAME` when you know the answer a waypoint asks for. The program checks every arrival and says so if it is refused. \
A waypoint that is reached by itself needs no call: use tools until it is true. Short values are shown. Long values are only listed: read them with `search` or `open` \
before relying on them, and never guess what an unread value contains. If you are asked a plain question, call `answer`. Always call exactly one tool.";
const SHOWN: usize = 1500;
const LAY: &str = "Add a waypoint on the way to another, to break a hard step into smaller verified ones. Write it on one line:\n\
waypoint NAME: TYPE \"QUESTION\" using TOOL within STEPS requires CHECK, CHECK\n\
TYPE is Text, Int, Bool or \"a\" | \"b\". Leave out `: TYPE` for a state of the world, which is reached by itself once its checks become true. `using` and `within` are optional.\n\
CHECK is one of: contains(VALUE, NAME); mentions(VALUE, NAME) for a whole word; mentions(grep(VALUE, \"word\"), NAME); like(NAME, \"d-#\") where # is digits and * is letters; \
printed(\"TOOL\", NAME) when that tool must really have printed it; A == B; A < B.\n\
VALUE is a value in scope or an earlier waypoint. {NAME} inside quotes inserts an earlier answer. A wrong answer must be able to fail the check.\n\
Example: waypoint culprit: Text \"Which function is wrong?\" requires contains(r.source, \"def {culprit}(\")";

#[derive(Default)]
struct Trip { held: Vec<String>, tries: BTreeMap<String, u32>, notes: BTreeMap<String, Vec<String>>, news: String,
    /** altered files as they were on arriving at each waypoint, and when each one opened */ at: BTreeMap<String, BTreeMap<String, String>>,
    /** steps spent since a waypoint opened */ spent: BTreeMap<String, u32>,
    /** answers that led nowhere */ dead: BTreeMap<String, Vec<String>>,
    /** what was done on the current leg */ did: Vec<String> }
impl Trip { fn note(&mut self, n: &str, s: String) { self.notes.entry(n.into()).or_default().push(s) } }

pub fn has_reach(b: &[Stmt]) -> bool { b.iter().any(|s| match &s.kind { Kind::Reach { .. } => true, Kind::For { body, .. } => has_reach(body), Kind::If { then, other, .. } => has_reach(then) || has_reach(other), _ => false }) }

impl<'a> Rt<'a> {
    /// A field filled from a file or a sensor, read now.
    pub fn load(&mut self, init: &Expr) -> Result<Option<Val>, String> {
        let Expr::Call(f, a) = init else { return Ok(None) };
        if self.tools.is_empty() { return Ok(None) }
        if f == "file" {
            let name = self.eval(&a[0])?.0.to_string();
            let (s, e) = self.world.file(&name, true)?;
            self.log.extend(e);
            return Ok(Some(Val::S(s)));
        }
        let Some(t) = self.tools.iter().find(|t| t.name == *f).cloned() else { return Ok(None) };
        let mut args = BTreeMap::new();
        for ((n, _), x) in t.params.iter().zip(a) { args.insert(n.clone(), self.eval(x)?.0.to_string()); }
        let d = self.world.act(&t, &args, false)?;
        self.log.push(d.event);
        Ok(Some(Val::S(d.output)))
    }
    /// After something changed the world, look again. What is measured is a fact: it has a cause, but it rests on nothing.
    fn refresh(&mut self, cause: &Deps) -> Result<(), String> {
        for (name, init) in self.watched.clone() {
            let Some(val) = self.load(&init)? else { continue };
            let c = self.get(&name).unwrap().clone();
            if c.val == val { continue }
            let mut cause = cause.clone();
            if cause.remove(&name).is_some() { for (k, v) in &c.cause { cause.entry(k.clone()).or_insert(v.clone()); } }
            self.declare(Cell { val, cause, deps: Deps::new(), origin: "measured".into(), ..c });
        }
        Ok(())
    }
    fn hide(&mut self, n: &str) { if let Some(c) = self.cells.iter_mut().find(|c| c.name == n) { c.label = Label::Local } }

    pub fn reach(&mut self, goal: &str, within: u32, grafts: u32, points: &[Point]) -> Result<(), String> {
        self.may_tell(&Deps::new())?;
        let (mut points, mut grafts) = (points.to_vec(), grafts);
        let (msgs, now) = (self.msgs.len(), self.now.clone());
        let mut t = Trip::default();
        let (mut setting_out, mut before): (bool, Vec<(String, String)>) = (true, vec![]);
        for step in 0..=within {
            if !self.planning && self.measure(&points, &mut t)? { setting_out = true }
            if t.held.iter().any(|h| h == goal) || step == within { break }
            for p in points.iter().filter(|p| !t.held.contains(&p.name)) {
                if !p.after.iter().all(|a| t.held.contains(a)) { t.spent.remove(&p.name); t.at.remove(&p.name); continue }
                if !t.spent.contains_key(&p.name) { t.spent.insert(p.name.clone(), 0); t.at.insert(p.name.clone(), self.world.now.clone()); }
            }
            if let Some(p) = points.iter().find(|p| !t.held.contains(&p.name) && t.spent.get(&p.name).is_some_and(|n| *n >= limit(p, &t))) { self.turn_back(p, &mut t)?; self.measure(&points, &mut t)?; setting_out = true }
            for p in points.iter().filter(|p| !t.held.contains(&p.name) && p.after.iter().all(|a| t.held.contains(a))) { *t.spent.entry(p.name.clone()).or_default() += 1; t.at.entry(p.name.clone()).or_insert(self.world.now.clone()); }
            // Each leg starts from the same place. What was verified is kept as values; how it was found is not.
            if setting_out {
                t.did.clear();
                self.msgs.truncate(msgs); self.now = now.clone(); before.clear();
                let news = self.publish();
                let mut m = format!("{news}{}{}Steps left: {}", std::mem::take(&mut t.news), self.signpost(&points, &t, goal)?, within - step);
                if self.planning { m += &format!("\n\nDo not set out yet. First plan the way to {goal}: read what you need, then call `lay` for each waypoint that would break the work into smaller steps that can be checked. You may lay {grafts} more. Call `start` when the plan is ready. Tools that will be available on the way: {}.", self.tools.iter().map(|t| format!("{} ({})", t.name, t.says)).collect::<Vec<_>>().join("; ")) }
                self.msgs.push(json!({"role": "user", "content": m}));
                setting_out = false;
            }
            let open = |p: &&Point| p.after.iter().all(|a| t.held.contains(a));
            let claims: Vec<Point> = points.iter().filter(open).filter(|p| p.ty.is_some() && !self.planning).cloned().collect();
            let mut usable: Vec<String> = vec![];
            for p in points.iter().filter(open).filter(|p| !t.held.contains(&p.name) && !self.planning) { for u in &p.using { if !usable.contains(u) { usable.push(u.clone()) } } }
            let ahead: Vec<String> = points.iter().filter(|p| !t.held.contains(&p.name)).map(|p| p.name.clone()).collect();
            let offered = self.offer(&claims, &usable, &t.held, if grafts > 0 { &ahead } else { &[] });
            let r = self.turn(&offered, goal, 600)?;
            let sign = (format!("{} {}", r.tool, r.args), self.cells.iter().filter(|c| !c.name.contains('#')).map(|c| c.version.to_string()).collect::<Vec<_>>().join(","));
            let again = before.iter().filter(|b| **b == sign).count();
            before.push(sign);
            let reply = if again > 0 {
                if again > 1 { t.news = format!("You kept calling {} with the same arguments, which changes nothing. Try something else.\n\n", r.tool); setting_out = true }
                "You already did exactly this, and nothing has changed since. Do something else.".to_string()
            } else if let Some(p) = claims.iter().find(|p| r.tool == format!("arrive_{}", p.name)) {
                let (ok, say) = self.claim(p, &r.args["value"], &mut t)?;
                // A new answer gives everything after it a fresh start.
                if ok { setting_out = true; t.spent.retain(|k, _| !crate::check::before(&points, k).contains(&p.name)) }
                say
            } else if usable.contains(&r.tool) {
                let out = self.act(&r.tool, &r.args, &t.held)?;
                t.did.push(format!("{} {}\n    gave: {}", r.tool, clip(&r.args.to_string(), 200), clip(out.lines().find(|l| !l.trim().is_empty()).unwrap_or(""), 100)));
                out
            }
            else if r.tool == "lay" && grafts > 0 {
                match self.graft(&points, &ahead, goal, within, &r.args) {
                    Ok(next) => { points = next; grafts -= 1; setting_out = true; "laid".into() }
                    Err(e) => format!("Not laid: {e}"),
                }
            }
            else if r.tool == "start" && self.planning { break }
            else if r.tool == "search" || r.tool == "open" { self.read(&r.tool, &r.args, goal, false) }
            else { format!("There is no tool {:?} here. Use one of: {}", r.tool, offered.as_array().unwrap().iter().filter_map(|x| x["function"]["name"].as_str()).collect::<Vec<_>>().join(", ")) };
            let id = self.msgs.last().unwrap()["tool_calls"][0]["id"].clone();
            self.msgs.push(json!({"role": "tool", "tool_call_id": id, "content": reply}));
        }
        self.msgs.truncate(msgs); self.now = now;
        if self.planning { return Ok(()) }
        for p in &points {
            let held = t.held.contains(&p.name);
            if self.get(&p.name).is_none() { self.declare(Cell { name: p.name.clone(), val: Val::S(String::new()), ty: p.ty.clone().unwrap_or(Ty::Bool), label: Label::Local, version: 1, deps: Deps::new(), cause: Deps::new(), origin: "never reached".into() }) }
            let c = self.get(&p.name).unwrap().clone();
            let mut checks = vec![];
            for k in &p.checks { checks.push((k.src.clone(), held || (!c.val.to_string().is_empty() && self.eval(&k.expr).is_ok_and(|v| v.0 == Val::B(true))))) }
            self.outcomes.push(Outcome { name: p.name.clone(), committed: held, attempts: t.tries.get(&p.name).copied().unwrap_or(0), value: if held || p.ty.is_some() { c.val.to_string() } else { "not reached".into() }, checks, basis: c.deps, unopened: vec![], notes: t.notes.remove(&p.name).unwrap_or_default(), live: true, settled: false });
        }
        Ok(())
    }
    /// The program adds a waypoint to itself. It must compile, be able to fail, and still lie ahead; the goal's own checks are out of reach.
    fn graft(&mut self, points: &[Point], ahead: &[String], goal: &str, within: u32, a: &Value) -> Result<Vec<Point>, String> {
        let before = a["before"].as_str().unwrap_or(goal).to_string();
        if !ahead.contains(&before) { return Err(format!("`before` must be one of: {}", ahead.join(", "))) }
        let src = a["waypoint"].as_str().ok_or("`waypoint` is missing")?.trim().to_string();
        let p = parse_point(&src)?;
        let (name, state, checks) = (p.name.clone(), p.ty.is_none(), p.checks.clone());
        // It may use what the program already uses here, and nothing more.
        if let Some(u) = p.using.iter().find(|u| !points.iter().any(|q| q.using.contains(u))) { return Err(format!("`{u}` is not a tool this route may use")) }
        let mut next = points.to_vec();
        lay(&mut next, &before, p)?;
        let vals = self.cells.iter().filter(|c| !c.name.contains('#') && !points.iter().any(|p| p.name == c.name)).map(|c| (c.name.clone(), c.ty.clone(), c.label == Label::Secret));
        let bad: Vec<String> = check_reach(&self.tools, vals, goal, within, &next).into_iter().filter(|d| d.error || d.code == "W-VACUOUS").map(|d| if d.fix.is_empty() { d.msg } else { format!("{} ({})", d.msg, d.fix) }).collect();
        if !bad.is_empty() { return Err(bad.join("; ")) }
        if state { let mut all = true; for c in &checks { all &= self.eval(&c.expr).is_ok_and(|v| v.0 == Val::B(true)) } if all { return Err("that is already true, so reaching it would prove nothing".into()) } }
        self.log.push(json!({"event": "graft", "goal": goal, "name": name, "before": before, "waypoint": src}));
        Ok(next)
    }
    /// What is reached, what is open, and what would count.
    fn signpost(&mut self, points: &[Point], t: &Trip, goal: &str) -> Result<String, String> {
        let mut s = String::new();
        if !t.held.is_empty() { s += &format!("Reached: {}\n", t.held.join(", ")) }
        s += "Open waypoints:\n";
        for p in points.iter().filter(|p| !t.held.contains(&p.name) && p.after.iter().all(|a| t.held.contains(a))) {
            let (q, quoted) = self.text(&p.says)?;
            self.may_tell(&quoted)?;
            self.now.seen.extend(quoted);
            let needs = p.checks.iter().map(|c| show_expr(&c.expr)).collect::<Vec<_>>().join("; ");
            s += &match &p.ty { Some(ty) => format!("- {}: {q}\n  Call arrive_{} with the answer{}. Accepted only if: {needs}\n", p.name, p.name, match ty { Ty::Text => String::new(), Ty::Int => ", a whole number".into(), Ty::Bool => ", true or false".into(), Ty::List => ", a list".into(), Ty::OneOf(v) => format!(", one of: {}", v.join(", ")) }), None => format!("- {}: {q}\n  Reached by itself once: {needs}\n", p.name) };
            if !p.using.is_empty() { s += &format!("  Tools that help: {}\n", p.using.join(", ")) }
        }
        if !s.contains(&format!("- {goal}:")) { if let Some(p) = points.iter().find(|p| p.name == goal) { let (q, _) = self.text_lenient(&p.says); s += &format!("Final waypoint, not open yet: {q}\n") } }
        Ok(s)
    }
    fn text_lenient(&self, p: &[Part]) -> (String, ()) { (p.iter().map(|x| match x { Part::Lit(l) => l.clone(), Part::Ref(r) => self.get(r).filter(|c| c.label == Label::Public).map_or(format!("({r})"), |c| c.val.to_string()) }).collect(), ()) }
    fn offer(&self, claims: &[Point], usable: &[String], held: &[String], ahead: &[String]) -> Value {
        let schema = |ty: &Ty| match ty { Ty::Int => json!({"type": "integer"}), Ty::Bool => json!({"type": "boolean"}), Ty::Text => json!({"type": "string"}), Ty::List => json!({"type": "array", "items": {"type": "string"}}), Ty::OneOf(v) => json!({"type": "string", "enum": v}) };
        let f = |n: &str, d: &str, p: Value, r: Value| json!({"type": "function", "function": {"name": n, "description": d, "parameters": {"type": "object", "properties": p, "required": r}}});
        let mut v = vec![];
        for p in claims {
            let (q, _) = self.text_lenient(&p.says);
            let d = if held.contains(&p.name) { format!("Already reached. Call only to correct it: {q}") } else { q };
            v.push(f(&format!("arrive_{}", p.name), &d, json!({"value": schema(p.ty.as_ref().unwrap())}), json!(["value"])));
        }
        for t in self.tools.iter().filter(|t| usable.contains(&t.name)) {
            v.push(f(&t.name, &t.says, Value::Object(t.params.iter().map(|(n, ty)| (n.clone(), schema(ty))).collect()), json!(t.params.iter().map(|p| &p.0).collect::<Vec<_>>())));
        }
        v.push(f("search", "Find lines of a named value containing some text. Separate alternatives with |.", json!({"name": {"type": "string"}, "pattern": {"type": "string"}}), json!(["name", "pattern"])));
        v.push(f("open", "Show 80 lines of a named value.", json!({"name": {"type": "string"}, "line": {"type": "integer", "description": "first line to show"}}), json!(["name"])));
        if !ahead.is_empty() { v.push(f("lay", LAY, json!({"before": {"type": "string", "enum": ahead, "description": "the waypoint it has to be reached before"}, "waypoint": {"type": "string"}}), json!(["before", "waypoint"]))) }
        if self.planning { v.push(f("start", "The plan is ready.", json!({}), json!([]))) }
        json!(v)
    }
    /// States are measured again every time. An answer is reopened only if what it rests on was moved by something other than itself.
    fn measure(&mut self, points: &[Point], t: &mut Trip) -> Result<bool, String> {
        let mut moved = false;
        loop {
            let mut again = false;
            for p in points {
                let held = t.held.contains(&p.name);
                let after = p.after.iter().all(|a| t.held.contains(a));
                let mut why = if after { None } else { Some("something it comes after was reopened".to_string()) };
                if p.ty.is_none() && after {
                    if p.checks.is_empty() { why = Some("nothing decides whether it has been reached".into()) }
                    if let Some(f) = self.failing(&p.checks, true)?.first() { why = Some(format!("no longer true: {f}")) }
                    if why.is_none() && !held {
                        let mut deps = Deps::new();
                        for c in &p.checks { deps.extend(self.eval(&c.expr)?.1) }
                        for a in &p.after { if let Some(c) = self.get(a) { deps.insert(a.clone(), (c.version, "on the way here".into())); } }
                        for d in &self.control { deps.extend(d.clone()) }
                        self.declare(Cell { name: p.name.clone(), val: Val::B(true), ty: Ty::Bool, label: Label::Local, version: 1, deps, cause: Deps::new(), origin: "measured".into() });
                        let v = self.verdict(&p.name, &p.checks, true)?;
                        if !v.ok() { if let Some(b) = v.on { t.note(&p.name, format!("rests on `{b}`, which was refused")) } continue }
                        self.log.push(json!({"event": "arrive", "name": p.name, "by": "measured"}));
                        t.held.push(p.name.clone());
                        (again, moved) = (true, true);
                        continue;
                    }
                }
                if held && p.ty.is_some() && why.is_none() { let mut st = vec![]; self.stale(&p.name, &mut st); why = st.first().map(|s| s.1.clone()) }
                if let (true, Some(w)) = (held, why) {
                    self.log.push(json!({"event": "reopen", "name": p.name, "why": w}));
                    t.note(&p.name, format!("reopened: {w}"));
                    t.news += &format!("{} has to be reached again: {w}.\n", p.name);
                    t.held.retain(|h| *h != p.name);
                    self.hide(&p.name);
                    (again, moved) = (true, true);
                }
            }
            if !again { return Ok(moved) }
        }
    }
    fn claim(&mut self, p: &Point, v: &Value, t: &mut Trip) -> Result<(bool, String), String> {
        let ty = p.ty.clone().unwrap();
        let val = match typed(v, &ty) { Ok(v) => v, Err(e) => return Ok((false, e)) };
        let old = self.get(&p.name).cloned();
        if t.held.contains(&p.name) && old.as_ref().is_some_and(|o| o.val == val) { return Ok((false, "That is already the accepted answer. Go on to an open waypoint.".into())) }
        if t.dead.get(&p.name).is_some_and(|d| d.contains(&val.to_string())) { return Ok((false, format!("Refused: {:?} was already tried, and it led nowhere. Choose something else.", clip(&val.to_string(), 120)))) }
        *t.tries.entry(p.name.clone()).or_default() += 1;
        let mut deps = self.now.seen.clone();
        deps.remove(&p.name);
        for a in &p.after { if let Some(c) = self.get(a) { deps.entry(a.clone()).or_insert((c.version, "on the way here".into())); } }
        for d in &self.control { for (k, v) in d { deps.entry(k.clone()).or_insert(v.clone()); } }
        self.declare(Cell { name: p.name.clone(), val: val.clone(), ty, label: Label::Public, version: 1, deps, cause: Deps::new(), origin: "claimed".into() });
        let mut v = self.verdict(&p.name, &p.checks, true)?;
        if p.checks.is_empty() { v.failed.push("nothing decides whether it has been reached".into()) }
        let ok = v.ok();
        let Verdict { failed, stale: st, on } = v;
        let (n, shown) = (t.tries[&p.name], clip(&val.to_string(), 60));
        self.log.push(json!({"event": "commit", "name": p.name, "ok": ok, "attempt": n, "value": clip(&val.to_string(), 200), "failed": failed, "rests_on_refused": on, "stale": st.iter().map(|x| &x.1).collect::<Vec<_>>()}));
        if ok {
            self.log.push(json!({"event": "arrive", "name": p.name, "by": "claimed"}));
            // Changing an earlier answer undoes what was done because of it.
            if t.held.contains(&p.name) { let then = t.at.get(&p.name).cloned().unwrap_or_default(); if self.world.restore(&then)? { self.refresh_all(t)? } }
            t.held.retain(|h| *h != p.name);
            t.held.push(p.name.clone());
        } else {
            for s in &st { t.note(&p.name, format!("attempt {n}: stale, {}", s.1)) }
            for f in &failed { t.note(&p.name, format!("attempt {n}: {shown:?} failed {f}")) }
            if let Some(b) = &on { t.note(&p.name, format!("attempt {n}: rests on `{b}`, which was refused")) }
            match old { Some(o) if t.held.contains(&p.name) => *self.cells.iter_mut().find(|c| c.name == p.name).unwrap() = o, _ => self.hide(&p.name) }
        }
        self.answered()?;
        Ok((ok, if ok { "accepted".into() }
            else if let Some(b) = on { format!("Refused: it rests on {b}, which was itself refused.") }
            else if !failed.is_empty() { format!("Refused: {:?} was not accepted, because this is false: {}. Look again.", clip(&val.to_string(), 120), failed.join("; ")) }
            else { format!("Refused: {}. Read it again first.", st[0].1) }))
    }
    /// Look again after the files were put back.
    fn refresh_all(&mut self, t: &Trip) -> Result<(), String> {
        let cause = t.held.iter().filter_map(|h| self.get(h).map(|c| (h.clone(), (c.version, "undone with it".to_string())))).collect();
        self.refresh(&cause)
    }
    /// Too many steps without arriving. Undo what was done on the way, and doubt the answer it was based on, if the program names one.
    fn turn_back(&mut self, p: &Point, t: &mut Trip) -> Result<(), String> {
        let n = t.spent[&p.name];
        let lost = std::mem::take(&mut t.did);
        let tried = if lost.is_empty() { String::new() } else { format!("What was tried, and then undone:\n{}\n", lost.iter().rev().take(5).rev().map(|d| format!("- {d}\n")).collect::<String>()) };
        let to = p.within.as_ref().and_then(|w| w.1.clone()).filter(|b| t.held.contains(b));
        t.news += &match &to {
            Some(b) => {
                let was = self.get(b).unwrap().val.to_string();
                t.dead.entry(b.clone()).or_default().push(was.clone());
                format!("{} was not reached in {n} steps from {b} = {was:?}, so that answer is now in doubt. Find a different one.\n{tried}\n", p.name)
            }
            None if t.dead.remove(&p.name).is_some() => format!("Nothing else was found for {} in {n} steps, so the earlier answers may be used again.\n\n", p.name),
            None => format!("{} was not reached in {n} steps. Start afresh, and do something different.\n{tried}\n", p.name),
        };
        self.log.push(json!({"event": "back", "from": p.name, "to": to, "steps": n}));
        t.note(&p.name, format!("not reached in {n} steps{}", to.as_ref().map_or(String::new(), |b| format!(", so `{b}` was doubted"))));
        let then = t.at.get(to.as_ref().unwrap_or(&p.name)).cloned().unwrap_or_default();
        let undone = self.world.restore(&then)?;
        if undone { self.refresh_all(t)? }
        if let Some(b) = to { t.held.retain(|h| *h != b); t.note(&b, format!("doubted: `{}` was not reached from it", p.name)); self.hide(&b); t.spent.remove(&b); }
        t.spent.insert(p.name.clone(), 0);
        Ok(())
    }
    fn act(&mut self, name: &str, a: &Value, held: &[String]) -> Result<String, String> {
        let t = self.tools.iter().find(|t| t.name == name).unwrap().clone();
        let mut args = BTreeMap::new();
        for (n, ty) in &t.params {
            if a[n].is_null() { return Ok(format!("`{name}` needs `{n}`.")) }
            // Code keeps its indentation: only an answer is trimmed.
            match (ty, a[n].as_str()) { (Ty::Text, Some(s)) => { args.insert(n.clone(), s.to_string()); } _ => match typed(&a[n], ty) { Ok(v) => { args.insert(n.clone(), v.to_string()); } Err(e) => return Ok(format!("`{n}`: {e}")) } }
        }
        let d = self.world.act(&t, &args, self.approved.iter().any(|a| a == name))?;
        self.log.push(d.event);
        if d.barred { return Ok(d.output) }
        self.cost.acts += 1;
        let mut cause = self.now.seen.clone();
        for h in held { if let Some(c) = self.get(h) { cause.insert(h.clone(), (c.version, "reached before acting".into())); } }
        // What a tool printed is a value like any other, so an answer can rest on it.
        let said = format!("{name}#{}", self.cost.acts);
        self.given.insert(said.clone(), args.values().cloned().collect::<Vec<_>>().join("\n"));
        self.declare(Cell { name: said.clone(), val: Val::S(d.output.clone()), ty: Ty::Text, label: Label::Local, version: 1, deps: Deps::new(), cause: cause.clone(), origin: "printed".into() });
        self.now.seen.insert(said, (1, if d.ok { "ran it" } else { "ran it, and it failed" }.into()));
        if !d.wrote.is_empty() { self.refresh(&cause)? }
        // A value's name is not a file's name, and an error about a missing file does not say so.
        let muddled = if d.ok || self.kernel < 3 { String::new() } else {
            self.watched.iter().filter_map(|(n, e)| match e { Expr::Call(f, a) if f == "file" && args.values().any(|v| v.contains(n.as_str())) => Some(format!("\n`{n}` is the name of a value, not a file. To a tool, its file is called {}.", show_expr(&a[0]))), _ => None }).collect()
        };
        let news = self.publish();
        Ok(format!("{}{}{muddled}{}", if d.ok { "" } else { "It did not succeed.\n" }, if d.output.is_empty() { "(it printed nothing)".into() } else { ends(&d.output, SHOWN) }, if news.is_empty() { String::new() } else { format!("\n\n{}", news.trim_end()) }))
    }
}
/// How long to keep trying for a waypoint. One whose answers have been doubted is not searched for forever.
fn limit(p: &Point, t: &Trip) -> u32 { p.within.as_ref().map_or(if t.dead.contains_key(&p.name) { 8 } else { u32::MAX }, |w| w.0) }
/// The start and the end: an error is usually at the end.
fn ends(s: &str, n: usize) -> String {
    let c: Vec<char> = s.chars().collect();
    if c.len() <= n { return s.into() }
    format!("{}\n... {} characters left out ...\n{}", c[..n / 2].iter().collect::<String>(), c.len() - n, c[c.len() - n / 2..].iter().collect::<String>())
}
/// The program as it was when a run ended, with every waypoint it gave itself.
pub fn grown(p: &Program, log: &[Value]) -> Result<Program, String> {
    let mut p = p.clone();
    fn find<'a>(b: &'a mut [Stmt], g: &str) -> Option<&'a mut Vec<Point>> {
        for s in b { match &mut s.kind {
            Kind::Reach { goal, points, .. } if goal == g => return Some(points),
            Kind::For { body, .. } => if let Some(x) = find(body, g) { return Some(x) },
            Kind::If { then, other, .. } => if let Some(x) = find(then, g).or(find(other, g)) { return Some(x) },
            _ => {}
        } }
        None
    }
    for e in log.iter().filter(|e| e["event"] == "graft") {
        let s = |k: &str| e[k].as_str().unwrap_or("");
        let points = find(&mut p.agents[0].body, s("goal")).ok_or("the recording is of another program")?;
        // Inside a loop the same graft may be made on every pass.
        if !points.iter().any(|q| q.name == s("name")) { lay(points, s("before"), parse_point(s("waypoint"))?)? }
    }
    Ok(p)
}

/// What must hold even if the compiler is wrong, absent, or written by an agent. None of these programs is checked first.
#[cfg(test)]
mod without_the_compiler {
    use crate::{model::Model, run::*, syntax::*, world::World};
    use serde_json::{json, Value};
    fn run(src: &str, replies: &[&str]) -> (Result<(), String>, String, Vec<(String, bool)>, std::path::PathBuf) {
        static N: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let dir = std::env::temp_dir().join(format!("tacit-unchecked-{}-{}", std::process::id(), N.fetch_add(1, std::sync::atomic::Ordering::Relaxed)));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("data")).unwrap();
        std::fs::write(dir.join("data/a.txt"), "hello").unwrap();
        std::fs::write(dir.join("data/pin.txt"), "s3cret").unwrap();
        let p = parse(src).unwrap();
        let script = Model::Script(replies.iter().map(|s| s.to_string()).collect::<Vec<_>>().into());
        let w = World::open(&dir.join("data"), Some(dir.join("work")), vec![], true).unwrap();
        let mut r = match Rt::new(&p, &p.agents[0], script, Policy::Cards, Value::Null, w, &[], vec![]) { Ok(r) => r, Err(e) => return (Err(e), String::new(), vec![], dir) };
        let res = r.exec();
        let told = json!(r.shown).to_string();
        (res, told, r.outcomes.iter().map(|o| (o.name.clone(), o.committed)).collect(), dir)
    }
    const C: &str = "context C { a: Text = file(\"a.txt\") secret key: Text = \"hunter2\" note: Text = \"x\" }\n";
    #[test]
    fn a_secret_never_reaches_a_question() {
        for body in ["let x: Text = ask \"Is it {c.key}?\" commit x requires contains(c.a, x)", "c.note = c.key let x: Text = ask \"What is {c.note}?\" commit x requires contains(c.a, x)",
            "reach w within 3 { waypoint w: Text \"Is it {c.key}?\" requires contains(c.a, w) }", "if contains(c.key, \"h\") { let x: Text = ask \"Hm?\" commit x requires contains(c.a, x) }",
            "for k in words(c.key) { reach w within 3 { waypoint w: Text \"Hm?\" requires contains(c.a, w) } }"] {
            let (r, told, _, _) = run(&format!("tool t() \"look\" = \"true\"\n{C}agent g(c: C) {{ {body} }}"), &["hello", "arrive w: hello", "arrive w: hello"]);
            assert!(r.is_err() && !told.contains("hunter2"), "{body}: {r:?} {told}");
        }
    }
    #[test]
    fn what_is_accepted_cannot_reveal_a_secret() {
        let (r, _, out, _) = run(&format!("tool t() \"look\" = \"true\"\n{C}agent g(c: C) {{ reach w within 3 {{ waypoint w: Text \"Guess\" requires contains(c.key, w) }} }}"), &["arrive w: hunter", "arrive w: h", "arrive w: hu"]);
        assert!(r.is_err() || out.iter().all(|o| !o.1), "{out:?}");
    }
    #[test]
    fn a_secret_file_is_not_left_where_tools_can_read_it() {
        let (r, ..) = run("tool t() \"look\" = \"cat pin.txt\"\ncontext C { secret pin: Text = file(\"pin.txt\") }\nagent g(c: C) { reach w within 2 { waypoint w: Text \"?\" using t requires printed(\"t\", w) } }", &["use t {}", "arrive w: s3cret"]);
        assert!(r.is_err());
    }
    #[test]
    fn a_tool_cannot_write_outside_or_without_saying_so() {
        for (tool, file) in [("write(\"../out.txt\", text)", "out.txt"), ("write(\"a.txt\", text)", "work/a.txt"), ("replace(\"a.txt\", text, text)", "work/a.txt")] {
            for changes in ["", "changes \"../out.txt\" "] {
                let (r, _, _, dir) = run(&format!("tool t(text: Text) \"write\" {changes}= {tool}\n{C}agent g(c: C) {{ reach w within 2 {{ waypoint w: Text \"?\" using t requires printed(\"t\", w) }} }}"), &["use t {\"text\": \"gotcha\"}", "arrive w: x"]);
                assert!(r.is_err() && std::fs::read_to_string(dir.join(file)).unwrap_or_default() != "gotcha", "{tool} {changes}");
            }
        }
    }
    #[test]
    fn a_waypoint_without_a_check_is_never_reached() {
        for w in ["waypoint w \"Be good\"", "waypoint w: Text \"Anything\""] {
            let (_, _, out, _) = run(&format!("tool t() \"look\" = \"true\"\n{C}agent g(c: C) {{ reach w within 2 {{ {w} }} }}"), &["arrive w: yes", "arrive w: yes"]);
            assert!(out.iter().all(|o| !o.1), "{w}: {out:?}");
        }
    }
    #[test]
    fn a_waypoint_it_lays_itself_gets_no_tool_the_program_did_not_already_use() {
        let (_, _, out, dir) = run(&format!("tool wipe() \"Empty it\" changes \"a.txt\" = \"cp /dev/null a.txt\"\n{C}agent g(c: C) {{ reach w within 4 grafts 1 {{ waypoint w: Text \"?\" requires contains(c.a, w) }} }}"),
            &["use lay {\"before\": \"w\", \"waypoint\": \"waypoint v: Text \\\"?\\\" using wipe requires contains(c.a, v)\"}", "use wipe {}", "arrive w: hello", "open c.a"]);
        assert!(std::fs::read_to_string(dir.join("work/a.txt")).unwrap() == "hello" && out == vec![("w".to_string(), true)], "{out:?}");
    }
}

/// A tool written as code: what it is given stays data, and it can only look.
#[cfg(test)]
mod code_tools {
    use crate::{model::Model, run::*, syntax::*, world::World};
    use serde_json::Value;
    fn run(tool: &str, replies: &[&str]) -> (Result<(), String>, Vec<(String, bool)>, std::path::PathBuf) {
        static N: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let dir = std::env::temp_dir().join(format!("tacit-code-{}-{}", std::process::id(), N.fetch_add(1, std::sync::atomic::Ordering::Relaxed)));
        let _ = std::fs::remove_dir_all(&dir); std::fs::create_dir_all(dir.join("data")).unwrap(); std::fs::write(dir.join("data/a.txt"), "hello").unwrap();
        let src = format!("{tool}\ntool other() \"look\" = \"true\"\ncontext C {{ a: Text = file(\"a.txt\") }}\nagent g(c: C) {{ reach w within 3 {{ waypoint w: Text \"?\" using t, other requires printed(\"other\", \"t\", w) }} }}");
        let p = parse(&src).unwrap();
        assert_eq!(show(&parse(&show(&p)).unwrap()), show(&p), "what is printed reads back the same");
        let w = World::open(&dir.join("data"), Some(dir.join("work")), vec![], true).unwrap();
        let mut r = Rt::new(&p, &p.agents[0], Model::Script(replies.iter().map(|s| s.to_string()).collect::<Vec<_>>().into()), Policy::Cards, Value::Null, w, &[], vec![]).unwrap();
        let res = r.exec();
        (res, r.outcomes.iter().map(|o| (o.name.clone(), o.committed)).collect(), dir)
    }
    const T: &str = "tool t(x: Text) \"look\" = python \"import sys\\nprint(len(sys.argv[1]), '{x}')\"";
    #[test]
    fn arguments_are_data_not_code() {
        // Quotes, braces and newlines in an argument do nothing but be counted. Braces in the code are left alone.
        let (r, out, _) = run(T, &["use t {\"x\": \"');import os\\n{x}\"}", "arrive w: 16"]);
        assert!(r.is_ok() && out == vec![("w".to_string(), true)], "{r:?} {out:?}");
    }
    #[test]
    fn code_cannot_change_files() {
        let (_, _, dir) = run("tool t(x: Text) \"look\" = python \"import sys\\nopen('a.txt','w').write(sys.argv[1])\"", &["use t {\"x\": \"gotcha\"}", "arrive w: 1"]);
        assert_eq!(std::fs::read_to_string(dir.join("work/a.txt")).unwrap(), "hello");
        let (r, _, dir) = run("tool t(x: Text) \"look\" changes \"a.txt\" = python \"import sys\\nopen('a.txt','w').write(sys.argv[1])\"", &["use t {\"x\": \"gotcha\"}", "arrive w: 1"]);
        assert!(r.is_err() && std::fs::read_to_string(dir.join("work/a.txt")).unwrap() == "hello");
    }
}

/// Tools called inside checks: the claim is tied to a calculation the driver does not control.
#[cfg(test)]
mod checks_that_look {
    use crate::{check::check, model::Model, run::*, syntax::*};
    use serde_json::{json, Value};
    const OWNER: &str = "tool owner_of(part: Text) \"Who owns it\" = python \"\"\"\nimport sys\nd = dict(l.strip().split(\" = \") for l in open(\"config.txt\"))\nprint(d[sys.argv[1] + \".owner\"])\n\"\"\"\n";
    fn data() -> std::path::PathBuf {
        static N: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let d = std::env::temp_dir().join(format!("tacit-look-{}-{}", std::process::id(), N.fetch_add(1, std::sync::atomic::Ordering::Relaxed)));
        let _ = std::fs::remove_dir_all(&d); std::fs::create_dir_all(&d).unwrap();
        std::fs::write(d.join("logs.txt"), "ERROR api down\nERROR cart slow").unwrap(); std::fs::write(d.join("config.txt"), "api.owner = team-a\ncart.owner = team-b").unwrap(); d
    }
    fn x(past: Vec<Value>, replay: bool) -> Extra { Extra { past, replay, planning: false, by: Value::Null, fork: Value::Null, kernel: 0, work: None, approved: vec![], sink: None } }
    /// Runs it, then replays the recording with no model and no tools. They must agree.
    fn run(src: &str, replies: &[&str]) -> (Result<(), String>, Vec<(String, bool, u32)>, Vec<Value>) {
        let p = parse(src).unwrap(); let d = data();
        let (log, r, res) = record("p", &p, Model::Script(replies.iter().map(|s| s.to_string()).collect::<Vec<_>>().into()), Policy::Cards, Value::Null, d.clone(), x(vec![], false)).unwrap();
        let of = |k: &[&str]| log.iter().filter(|e| k.contains(&e["event"].as_str().unwrap_or(""))).cloned().collect::<Vec<_>>();
        if res.is_ok() {
            std::fs::remove_dir_all(&d).unwrap();
            let (again, _, r2) = record("p", &p, Model::Replay(of(&["turn"]).into()), Policy::Cards, Value::Null, d, x(of(&["file", "act"]), true)).unwrap();
            assert!(r2.is_ok(), "{r2:?}"); assert_eq!(json!(again), json!(log));
        }
        (res, r.outcomes.iter().map(|o| (o.name.clone(), o.committed, o.attempts as u32)).collect(), log)
    }
    fn prog(tools: &str, owner: &str) -> String { format!("{tools}context C {{ logs: Text = file(\"logs.txt\") config: Text = file(\"config.txt\") }}\nagent g(c: C) {{ reach owner within 6 {{ waypoint root: Text \"Which?\" requires mentions(first(c.logs), root) waypoint owner: Text \"Who owns {{root}}?\" after root {owner} }} }}") }
    #[test]
    fn a_check_can_call_a_tool_with_an_earlier_answer() {
        let src = prog(OWNER, "requires owner == owner_of(root)");
        let said = check(&parse(&src).unwrap()); assert!(said.is_empty(), "{:?}", said.iter().map(|d| &d.msg).collect::<Vec<_>>());
        let (r, out, log) = run(&src, &["arrive root: api", "arrive owner: team-b", "arrive owner: team-a"]);
        assert!(r.is_ok(), "{r:?}"); assert_eq!(out, vec![("root".into(), true, 1), ("owner".into(), true, 2)]);
        // The same question about the same files is asked once, and the refusal does not give the answer away.
        assert_eq!(log.iter().filter(|e| e["event"] == "act").count(), 1);
        let refusal = log.iter().find(|e| e["event"] == "commit" && e["ok"] == false).unwrap(); assert_eq!(refusal["failed"], json!(["owner == owner_of(root)"]));
    }
    #[test]
    fn a_tool_that_fails_proves_nothing() {
        // `down` has no owner, so the tool stops with an error, and the error text mentions the very word that was claimed.
        let (_, out, log) = run(&prog(OWNER, "requires contains(owner_of(root), owner)"), &["arrive root: down", "arrive owner: down"]);
        assert!(!out.iter().any(|o| o.0 == "owner" && o.1), "{out:?}"); assert!(json!(log).to_string().contains("it failed: KeyError"));
    }
    #[test]
    fn using_a_values_name_as_a_file_is_explained() {
        let t = "tool size(path: Text) \"How long a file is\" = python \"import sys; print(len(open(sys.argv[1]).read()))\"\n";
        let (r, _, log) = run(&prog(t, "using size requires printed(\"size\", owner)"), &["arrive root: api", "use size {\"path\": \"c.config\"}", "use size {\"path\": \"config.txt\"}", "arrive owner: 38"]);
        assert!(r.is_ok(), "{r:?}"); let _ = log;
        let p = parse(&prog(t, "using size requires printed(\"size\", owner)")).unwrap();
        let w = crate::world::World::open(&data(), None, vec![], true).unwrap();
        let mut r = Rt::new(&p, &p.agents[0], Model::Script(["arrive root: api", "use size {\"path\": \"c.config\"}", "use size {\"path\": \"config.txt\"}", "arrive owner: 38"].map(String::from).to_vec().into()), Policy::Cards, Value::Null, w, &[], vec![]).unwrap();
        let _ = r.exec();
        assert!(json!(r.shown).to_string().contains("its file is called \\\"config.txt\\\""), "the model is told which file it is");
    }
    #[test]
    fn typing_the_answer_into_a_tool_is_not_evidence() {
        let t = "tool echo(x: Text) \"Print it\" = python \"import sys; print(sys.argv[1])\"\ntool calc(code: Text) \"Python\" = \"python3 -I -c {code}\"\n";
        let p = prog(t, "using echo, calc requires printed(\"echo\", \"calc\", owner)");
        let (_, out, _) = run(&p, &["arrive root: api", "use echo {\"x\": \"team-z\"}", "arrive owner: team-z", "use calc {\"code\": \"print('team-z')\"}", "arrive owner: team-z"]);
        assert!(!out.iter().any(|o| o.0 == "owner" && o.1), "{out:?}");
        let (r, out, _) = run(&p, &["arrive root: api", "use calc {\"code\": \"print(open('config.txt').read())\"}", "arrive owner: team-a"]);
        assert!(r.is_ok() && out[1].1, "{out:?}");
    }
    #[test]
    fn a_check_cannot_change_things_or_have_its_meaning_taken() {
        let w = "tool put(x: Text) \"Write\" changes \"config.txt\" = write(\"config.txt\", x)\n";
        let p = prog(w, "requires owner == put(root)");
        assert!(check(&parse(&p).unwrap()).iter().any(|d| d.error));
        let (r, _, _) = run(&p, &["arrive root: api", "arrive owner: x"]); assert!(matches!(&r, Err(e) if e.contains("KERNEL")), "{r:?}");
        // Even unchecked, a tool with a built-in's name does not replace it.
        let p = prog("tool mentions(a: Text, b: Text) \"Yes\" = python \"print('true')\"\n", "requires mentions(c.config, owner)");
        assert!(check(&parse(&p).unwrap()).iter().any(|d| d.error && d.msg.contains("taken")));
        let (_, out, _) = run(&p, &["arrive root: api", "arrive owner: nobody"]); assert!(!out.iter().any(|o| o.0 == "owner" && o.1));
    }
}
