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
                    for c in &p.checks { if self.eval(&c.expr)?.0 != Val::B(true) { why = Some(format!("no longer true: {}", c.src)); break } }
                    if why.is_none() && !held {
                        let mut deps = Deps::new();
                        for c in &p.checks { deps.extend(self.eval(&c.expr)?.1) }
                        for a in &p.after { if let Some(c) = self.get(a) { deps.insert(a.clone(), (c.version, "on the way here".into())); } }
                        for d in &self.control { deps.extend(d.clone()) }
                        self.declare(Cell { name: p.name.clone(), val: Val::B(true), ty: Ty::Bool, label: Label::Local, version: 1, deps, cause: Deps::new(), origin: "measured".into() });
                        if let Some(b) = self.refused_basis(&p.name, &p.checks) { t.note(&p.name, format!("rests on `{b}`, which was refused")); continue }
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
        let mut st = vec![];
        self.stale(&p.name, &mut st);
        let mut failed = vec![];
        for c in &p.checks { if self.eval(&c.expr)?.0 != Val::B(true) { failed.push(c.src.clone()) } }
        let on = self.refused_basis(&p.name, &p.checks);
        let ok = st.is_empty() && failed.is_empty() && on.is_none();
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
        self.declare(Cell { name: said.clone(), val: Val::S(d.output.clone()), ty: Ty::Text, label: Label::Local, version: 1, deps: Deps::new(), cause: cause.clone(), origin: "printed".into() });
        self.now.seen.insert(said, (1, if d.ok { "ran it" } else { "ran it, and it failed" }.into()));
        if !d.wrote.is_empty() { self.refresh(&cause)? }
        let news = self.publish();
        Ok(format!("{}{}{}", if d.ok { "" } else { "It did not succeed.\n" }, if d.output.is_empty() { "(it printed nothing)".into() } else { ends(&d.output, SHOWN) }, if news.is_empty() { String::new() } else { format!("\n\n{}", news.trim_end()) }))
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
