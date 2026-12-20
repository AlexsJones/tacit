//! Free movement between waypoints. Inference picks the way; this decides arrival.
use crate::{check::check_reach, run::*, syntax::*, world::{blind, same_number, BROKE, DISAGREE, FALSE}};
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

const SECOND: &str = "You write one small Python script from a description. Someone else has written their own version, and yours will be compared with it on real data, so follow the description exactly, \
handle messy data carefully, and print only what is asked for. Use the standard library only. The script may read files in the current folder and must not write any. Call write_code with the complete script.";
const NOTHING: &str = " If it is given something it is not made for, it must print nothing.";
fn coin_card(kernel: u64) -> Value {
    let mut v = json!({"type": "function", "function": {"name": "coin", "description": "Add a new word to the language: a small Python script you can call from now on, by name, at any waypoint. Worth it for a calculation or lookup you will need more than once, or one that is easy to get wrong. \
It can read files but not change them. Someone else will write their own version from `says` alone, and both must agree every time, so say exactly what it reads, how messy values are handled, and the format it prints.",
        "parameters": {"type": "object", "properties": {"name": {"type": "string"}, "takes": {"type": "array", "items": {"type": "string"}, "description": "parameter names; they arrive as sys.argv[1], sys.argv[2] and so on"},
            "says": {"type": "string", "description": "what it prints for what it is given"}, "code": {"type": "string", "description": "the whole script"},
            "examples": {"type": "array", "description": "calls to try it on, at least one, using real files or values. Add `prints` only where you already know the right result for certain; never guess it", "items": {"type": "object", "properties": {"given": {"type": "array", "items": {"type": "string"}}, "prints": {"type": "string"}}, "required": ["given"]}},
            "because": {"type": "string", "description": "what went wrong or was slow without it"}}, "required": ["name", "takes", "says", "code", "examples", "because"]}}});
    if kernel >= 5 {
        let d = v["function"]["description"].as_str().unwrap().to_string() + " State the rule itself, not only the forms you have seen so far. Words can use other words: `import words`, then words.NAME(a, b) returns what NAME prints, as text. \
Make small words that each do one job, and build bigger ones from them. To improve a word, add it again under the same name: the new version replaces the old one everywhere.";
        let d = if kernel >= 10 { format!("{d}{NOTHING}") } else { d };
        v["function"]["description"] = json!(if kernel >= 6 { d + " To read the code of a word, `open` it by name." } else { d });
    }
    v
}
/// A word and everything built from it, directly or not.
pub fn rests_on(tools: &[Tool], name: &str) -> Vec<String> {
    let mut on = vec![name.to_string()];
    while let Some(t) = tools.iter().find(|t| t.twin.is_some() && !on.contains(&t.name) && on.iter().any(|n| uses(t, n))) { on.push(t.name.clone()) }
    on
}
fn uses(t: &Tool, n: &str) -> bool { [match &t.body { Body::Python(c) => c.as_str(), _ => "" }, t.twin.as_deref().unwrap_or("")].iter().any(|c| calls(c, n)) }
/// `words.NAME`, or a line that imports it by name. A variable that happens to share the name does not count.
fn calls(code: &str, n: &str) -> bool {
    code.match_indices("words.").any(|(i, _)| code[i + 6..].split(|c: char| !c.is_ascii_alphanumeric() && c != '_').next() == Some(n)) || code.lines().any(|l| l.contains("from words import") && names(l, n))
}
fn names(text: &str, n: &str) -> bool { text.split(|c: char| !c.is_ascii_alphanumeric() && c != '_').any(|w| w == n) }

#[derive(Default)]
struct Trip { held: Vec<String>, tries: BTreeMap<String, u32>, notes: BTreeMap<String, Vec<String>>, news: String,
    /** altered files as they were on arriving at each waypoint, and when each one opened */ at: BTreeMap<String, BTreeMap<String, String>>,
    /** steps spent since a waypoint opened */ spent: BTreeMap<String, u32>,
    /** answers that led nowhere */ dead: BTreeMap<String, Vec<String>>,
    /** words that were tried for a waypoint and did not work, on this state of things */ vain: std::collections::BTreeSet<String>,
    /** what was done on the current leg */ did: Vec<String> }
impl Trip { fn note(&mut self, n: &str, s: String) { self.notes.entry(n.into()).or_default().push(s) } }

pub fn has_reach(b: &[Stmt]) -> bool { b.iter().any(|s| match &s.kind { Kind::Reach { .. } => true, Kind::For { body, .. } => has_reach(body), Kind::If { then, other, .. } => has_reach(then) || has_reach(other), _ => false }) }

impl<'a> Rt<'a> {
    /// A field filled from a file or a sensor, read now.
    pub fn load(&mut self, init: &Expr) -> Result<Option<Val>, String> {
        let Expr::Call(f, a) = init else { return Ok(None) };
        if self.tools.is_empty() && !(self.world.kernel >= 12 && self.traced) { return Ok(None) }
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
        self.cost.ms += d.event["ms"].as_u64().unwrap_or(0);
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

    /// Set out for a goal block: the way the agent wrote, held to what people accept, within the goal's limits.
    pub fn reach_goal(&mut self, a: &Aim, grafts: u32, coins: u32, using: &[String], own: &[Point]) -> Result<(), String> {
        let points = route(a, &self.agent.param, using, own)?;
        if let Some(n) = a.needs.iter().find(|n| self.states.get(*n).map(String::as_str) != Some("reached")) {
            let why = format!("it needs `{n}`, which was not reached first");
            self.goal_ends(a, "refused", &why, (self.cost.turns, self.cost.prompt + self.cost.output, self.cost.ms));
            return Ok(());
        }
        self.reach(&a.name, a.steps, grafts, coins, &points, Some(a))
    }
    /// What became of a goal, recorded, and kept for whatever comes after it.
    fn goal_ends(&mut self, a: &Aim, state: &str, why: &str, (turns, tokens, ms): (u64, u64, u64)) {
        self.log.push(json!({"event": "goal", "name": a.name, "state": state, "why": why, "steps": self.cost.turns - turns, "tokens": self.cost.prompt + self.cost.output - tokens, "ms": self.cost.ms - ms}));
        self.states.insert(a.name.clone(), state.into());
    }
    pub fn reach(&mut self, goal: &str, within: u32, grafts: u32, coins: u32, points: &[Point], aim: Option<&Aim>) -> Result<(), String> {
        self.may_tell(&Deps::new())?;
        // Where the goal's limits are counted from, and the files as they were, to put back if it is not reached.
        let (spent, snap, mut ran_out) = ((self.cost.turns, self.cost.prompt + self.cost.output, self.cost.ms), self.world.now.clone(), None);
        if let Some(p) = points.iter().find(|p| p.name == goal) { self.aim = self.text_lenient(&p.says).0 }
        let (mut points, mut grafts, mut coins) = (points.to_vec(), grafts, coins);
        let (msgs, now) = (self.msgs.len(), self.now.clone());
        let mut t = Trip::default();
        let (mut setting_out, mut before): (bool, Vec<(String, String)>) = (true, vec![]);
        for step in 0..=within {
            if !self.planning && self.measure(&points, &mut t)? { setting_out = true }
            while !self.planning && self.work_out(&points, &mut t)? { self.measure(&points, &mut t)?; setting_out = true }
            if t.held.iter().any(|h| h == goal) || step == within { break }
            if let Some(a) = aim {
                if a.tokens.is_some_and(|n| self.cost.prompt + self.cost.output - spent.1 >= n) { ran_out = Some("tokens"); break }
                if a.ms.is_some_and(|n| self.cost.ms - spent.2 >= n) { ran_out = Some("time"); break }
            }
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
            if !self.planning { for c in &self.coined { if !usable.contains(c) { usable.push(c.clone()) } } usable.retain(|u| self.tools.iter().any(|t| t.name == *u)) }
            let ahead: Vec<String> = points.iter().filter(|p| !t.held.contains(&p.name)).map(|p| p.name.clone()).collect();
            let mut offered = self.offer(&claims, &usable, &t.held, if grafts > 0 { &ahead } else { &[] });
            if coins > 0 && !self.planning { offered.as_array_mut().unwrap().push(coin_card(self.kernel)) }
            let r = self.turn(&offered, goal, if coins > 0 { 2000 } else { 600 })?;
            let sign = (format!("{} {}{}", r.tool, r.args, if self.kernel >= 6 { self.world.vocabulary() } else { String::new() }), self.cells.iter().filter(|c| !c.name.contains('#')).map(|c| c.version.to_string()).collect::<Vec<_>>().join(","));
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
            else if r.tool == "coin" && coins > 0 && !self.planning {
                match self.coin(goal, &r.args)? {
                    Ok(say) => { coins -= 1; t.did.push(format!("coined {}", r.args["name"].as_str().unwrap_or(""))); say }
                    Err(e) => { self.log.push(json!({"event": "refused word", "name": r.args["name"], "why": clip(&e, 300)})); format!("Not added: {e}") }
                }
            }
            else if r.tool == "start" && self.planning { break }
            else if r.tool == "search" || r.tool == "open" { self.read(&r.tool, &r.args, goal, false) }
            else { format!("There is no tool {:?} here. Use one of: {}", r.tool, offered.as_array().unwrap().iter().filter_map(|x| x["function"]["name"].as_str()).collect::<Vec<_>>().join(", ")) };
            let reply = if self.kernel >= 5 && !self.planning { format!("{reply}\n\n[{} steps left{}]", (within - step).saturating_sub(1), if coins == 0 { String::new() } else if self.coined.is_empty() { format!("; you may add {coins} words, and have added none") } else { format!("; words added: {}", self.coined.join(", ")) }) } else { reply };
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
        if let Some(a) = aim {
            // Running out is an outcome, not an error: the run says which limit, and can carry on with more.
            // The limits hold to the end: a goal got to only after one ran out is not reached.
            let over = if a.tokens.is_some_and(|n| self.cost.prompt + self.cost.output - spent.1 > n) { Some("tokens") } else if a.ms.is_some_and(|n| self.cost.ms - spent.2 > n) { Some("time") } else { None };
            let late = t.held.iter().any(|h| h == goal) && over.is_some();
            let reached = t.held.iter().any(|h| h == goal) && !late;
            let why = if reached { String::new() } else if late { format!("ran out of {}: the goal was got to only after it ran out", over.unwrap()) } else { format!("ran out of {}", ran_out.unwrap_or("steps")) };
            let mut state = if reached { "reached" } else { "not done" };
            if !reached && a.undo { if self.world.restore(&snap)? { self.refresh(&Deps::new())? } state = "undone" }
            self.goal_ends(a, state, &why, spent);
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
    /// The first version has to run before anyone is asked for a second. The second author may run their own script and mend it if it
    /// crashes, and still never sees the first one, what it printed, or what was expected. Then the two are compared.
    #[allow(clippy::too_many_arguments)]
    fn two_authors(&mut self, goal: &str, a: &Value, name: String, says: String, takes: Vec<String>, code: String, examples: Vec<(Vec<String>, Option<String>)>, others: Vec<Tool>, ask: String) -> Result<Result<String, String>, String> {
        let t = Tool { name: name.clone(), params: takes.iter().map(|t| (t.clone(), Ty::Text)).collect(), says, changes: vec![], approval: false, body: Body::Python(code), twin: None, alone: false, gives: None, always: vec![], line: 0 };
        let all = std::mem::replace(&mut self.world.words, others);
        let r = self.write_twice(goal, t, &takes, &examples, ask);
        self.world.words = all;
        Ok(match r? { Ok(t) => Ok(self.add(goal, a, t, examples.len())), Err(e) => Err(e) })
    }
    fn write_twice(&mut self, goal: &str, t: Tool, takes: &[String], examples: &[(Vec<String>, Option<String>)], ask: String) -> Result<Result<Tool, String>, String> {
        macro_rules! no { ($($x:tt)*) => { return Ok(Err(format!($($x)*))) } }
        let first = match self.each(&t, takes, examples)? { Ok(o) => o, Err((g, e)) => no!("your code failed when given {g:?}:\n{e}") };
        if self.kernel >= 11 && first.iter().any(|o| o.chars().count() >= 20 && t.says.contains(o.as_str())) { no!("`says` contains the answer itself. Say how to work it out from what it is given and what it reads, so that someone else can do it on other data") }
        let write = json!([{"type": "function", "function": {"name": "write_code", "description": "The complete script.", "parameters": {"type": "object", "properties": {"code": {"type": "string"}}, "required": ["code"]}}}]);
        // They go on from their own last script. Starting afresh every time would only trade old mistakes for new ones.
        let before = if self.kernel < 6 { None } else { self.seconds.get(&t.name).cloned().or(self.tools.iter().find(|w| w.name == t.name).and_then(|w| w.twin.clone().map(|c| (w.params.len(), c)))).filter(|b| b.0 == takes.len()) };
        let ask = match before { Some((_, code)) => format!("{ask}\n\nYou wrote this for an earlier description of the same thing. Keep what is right, and change whatever the description above, the rules or the data call for:\n{code}"), None => ask };
        let kept = std::mem::replace(&mut self.msgs, vec![json!({"role": "system", "content": if self.kernel >= 10 { format!("{SECOND}{NOTHING}") } else { SECOND.into() }}), json!({"role": "user", "content": ask})]);
        let mut done: Result<(String, Vec<String>), String> = Err(String::new());
        let (mut crashes, mut looks) = (0, if self.kernel >= 6 { 2 } else { 0 });
        loop {
            let r = match self.turn(&write, &format!("{goal}: a second version of {}", t.name), 2000) { Ok(r) => r, Err(e) => { self.msgs = kept; return Err(e) } };
            let code = r.args["code"].as_str().unwrap_or("").trim_matches('\n').to_string();
            let two = Tool { body: Body::Python(code.clone()), ..t.clone() };
            let said = if code.trim().is_empty() { Err((vec![], "there was no code".to_string())) } else { match self.each(&two, takes, examples) { Ok(x) => x, Err(e) => { self.msgs = kept; return Err(e) } } };
            let silent = self.kernel >= 10 && matches!(&said, Ok(o) if o.iter().all(|x| x.is_empty()) && first.iter().any(|x| !x.is_empty()));
            let said = if silent { Err((examples[0].0.clone(), "It ran without an error, but printed nothing at all. If the work is inside a function, the last line has to call it.".to_string())) } else { said };
            let reply = match said {
                Ok(o) => {
                    if self.kernel >= 6 { self.seconds.insert(t.name.clone(), (takes.len(), code.clone())); }
                    let part = examples.iter().zip(&first).zip(&o).find(|((_, x), y)| x != y && !(self.kernel >= 10 && same_number(x, y))).map(|(((g, _), x), y)| (g.clone(), same_number(x, y), y.clone()));
                    done = Ok((code, o));
                    let Some((g, near, y)) = part.filter(|_| looks > 0) else { break };
                    looks -= 1;
                    // They learn that the two differ, and where. Not what the other one printed.
                    format!("Your script runs. Given {g:?}, it printed:\n{}\nSomeone else wrote their own version from the same description, and {}. Either of you may be wrong. Check yours step by step against the rules and the data, then send the complete script again: corrected if you find a mistake, unchanged if you are sure.", clip(&y, 700), if near { "it gives the same number written in a different way. Look at the format the description asks for" } else { "it prints something different there" })
                }
                Err((g, e)) => {
                    if done.is_ok() { break }
                    done = Err(e.clone()); crashes += 1;
                    if crashes == 3 { break }
                    format!("Your script failed when given {g:?}:\n{e}\nCorrect it and send the complete script again.")
                }
            };
            let id = self.msgs.last().unwrap()["tool_calls"][0]["id"].clone();
            self.msgs.push(json!({"role": "tool", "tool_call_id": id, "content": reply}));
        }
        self.msgs = kept;
        let (twin, second) = match done { Ok(x) => x, Err(e) => no!("someone else tried three times to write this from `says` alone, and their script kept failing. Say more exactly what it is given and what it prints. Their last error:\n{e}") };
        for (((given, prints), x), y) in examples.iter().zip(&first).zip(&second) {
            if x != y && self.kernel >= 11 && !same_number(x, y) {
                let n = { let n = self.split.entry(t.name.clone()).or_default(); *n += 1; *n };
                // Someone who has been asked twice and still differs is not going to see it. A fresh pair of eyes might.
                let fresh = n % 2 == 0; if fresh { self.seconds.insert(t.name.clone(), (usize::MAX, String::new())); }
                no!("given {given:?}, your version printed\n{}\nand a version written from `says` alone, without seeing yours, printed something different. Nobody knows yet which is right, and it may be yours. Check yours against the rules and the data. If you find no mistake, keep your code, and say more exactly in `says` what to read, what to skip and what to print.{}", clip(x, 700), if fresh { " Someone new will write the other version next time." } else { "" })
            }
            if x != y && !(self.kernel >= 10 && same_number(x, y)) { no!("given {given:?}, your version printed\n{}\nand a version written from `says` alone, without seeing yours, printed\n{}\nThe two versions do not agree. Go back to the rules and the data to see which is right, then correct your code or say more exactly what it should print", clip(x, 700), clip(y, 700)) }
            if let Some(p) = prints.as_ref().filter(|p| self.kernel >= 10 && x != *p) {
                if same_number(x, p) { continue }
                // Models are sure of sums they did in their head. Two scripts that agree are better at arithmetic.
                if x.trim().parse::<f64>().is_ok() && p.trim().parse::<f64>().is_ok() { self.remark = format!(" You expected {p:?} for {given:?}, but both versions work it out as {x:?}, so that is what it gives. If you still think {p:?} is right, check `says` against the rules."); continue }
            }
            if let Some(p) = prints.as_ref().filter(|p| x != *p) { no!("given {given:?}, both versions print {:?}, but you were sure it should print {p:?}. Either `says` is not what you meant, or you were wrong. Leave `prints` out where you do not know", clip(x, 300)) }
        }
        // Nothing can be the right answer for some input, but a word that never printed anything has not been tried.
        if first.iter().all(|x| x.is_empty()) { no!("on every example both versions print nothing. Add one that should print something") }
        self.split.remove(&t.name);
        Ok(Ok(Tool { twin: Some(twin), ..t }))
    }
    /// What one version prints for every example, or where it fails. The end of an error says what went wrong.
    #[allow(clippy::type_complexity)]
    fn each(&mut self, t: &Tool, takes: &[String], examples: &[(Vec<String>, Option<String>)]) -> Result<Result<Vec<String>, (Vec<String>, String)>, String> {
        let mut out = vec![];
        for (given, _) in examples {
            let d = self.world.act(t, &takes.iter().cloned().zip(given.iter().cloned()).collect(), false)?;
            self.log.push(d.event);
            if !d.ok { let o = blind(self.kernel, &d.output); let n = o.chars().count(); return Ok(Err((given.clone(), o.chars().skip(n.saturating_sub(500)).collect()))) }
            let said = d.output.trim().to_string();
            // Once more, with sets in a different order. An answer that depends on luck is not an answer.
            if self.kernel >= 7 {
                self.world.seed = 1;
                let again = self.world.act(t, &takes.iter().cloned().zip(given.iter().cloned()).collect(), false);
                self.world.seed = 0;
                let d = again?; self.log.push(d.event);
                if !d.ok || d.output.trim() != said { return Ok(Err((given.clone(), format!("run twice on the same input, it printed\n{}\nand then\n{}\nSomething in it depends on luck, most likely the order of a set. Sort it first.", clip(&said, 400), clip(d.output.trim(), 400))))) }
            }
            out.push(said);
        }
        Ok(Ok(out))
    }
    fn try_out(&mut self, t: &Tool, takes: &[String], examples: &[(Vec<String>, Option<String>)]) -> Result<Result<(), String>, String> {
        macro_rules! no { ($($x:tt)*) => { return Ok(Err(format!($($x)*))) } }
        for (given, prints) in examples {
            let d = self.world.act(t, &takes.iter().cloned().zip(given.iter().cloned()).collect(), false)?;
            let (ok, out) = (d.ok, d.output); self.log.push(d.event);
            if !ok { no!("on the example {given:?}: {out}\nA second version was written from `says` alone, without seeing yours. Correct your code, or say more exactly what it should print") }
            if out.trim().is_empty() { no!("on the example {given:?} both versions print nothing") }
            if let Some(p) = prints.as_ref().filter(|p| out.trim() != **p) { no!("on the example {given:?} both versions print {:?}, but you were sure it should print {p:?}. Either `says` is not what you meant, or you were wrong. Leave `prints` out where you do not know", clip(&out, 300)) }
        }
        Ok(Ok(()))
    }
    /// What a word printed, and what was worked out with it, no longer counts for anything.
    fn forget(&mut self, word: &str, why: &str) {
        let on = if self.kernel >= 5 { rests_on(&self.tools, word) } else { vec![word.to_string()] };
        let old: Vec<Cell> = self.cells.iter().filter(|c| c.name.split_once('#').is_some_and(|(t, _)| on.iter().any(|w| w == t) || self.kernel >= 5 && self.given.get(&c.name).is_some_and(|g| on.iter().any(|w| calls(g, w))))).cloned().collect();
        for c in old { self.flops.push(c.name.clone()); self.declare(Cell { val: Val::S(String::new()), origin: why.into(), ..c }) }
    }
    /// The program adds a word to the language. The driver writes it and says what it should do on some examples. A second version is
    /// then asked for in a conversation that sees neither the first one nor what the examples should print. Both have to get them right.
    fn coin(&mut self, goal: &str, a: &Value) -> Result<Result<String, String>, String> {
        macro_rules! no { ($($x:tt)*) => { return Ok(Err(format!($($x)*))) } }
        let plain = |s: &str| !s.is_empty() && s.len() <= 40 && s.starts_with(|c: char| c.is_ascii_lowercase()) && s.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_');
        let text = |k: &str| a[k].as_str().unwrap_or("").trim().to_string();
        let (name, says, code) = (text("name"), text("says"), a["code"].as_str().unwrap_or("").trim_matches('\n').to_string());
        if !plain(&name) { no!("the name must be short, in lower case letters, digits and _") }
        if BUILTIN.contains(&name.as_str()) || ["search", "open"].contains(&name.as_str()) || name.starts_with("arrive_") || self.tools.iter().any(|t| t.name == name && !(self.kernel >= 5 && t.twin.is_some())) || self.get(&name).is_some() { no!("the name `{name}` is taken") }
        if says.len() < 10 { no!("`says` must explain what it prints, for someone who cannot see the code") }
        if code.trim().is_empty() { no!("`code` is missing") }
        let takes: Vec<String> = a["takes"].as_array().into_iter().flatten().map(|x| x.as_str().unwrap_or("").to_string()).collect();
        if let Some(t) = takes.iter().find(|t| !plain(t)) { no!("{t:?} is not a usable parameter name") }
        let examples: Vec<(Vec<String>, Option<String>)> = a["examples"].as_array().into_iter().flatten().map(|e| (e["given"].as_array().into_iter().flatten().map(|x| x.as_str().map_or(x.to_string(), String::from)).collect(), if e["prints"].is_null() { None } else { Some(e["prints"].as_str().map_or(e["prints"].to_string(), String::from).trim().to_string()).filter(|x| !x.is_empty()) })).collect();
        if examples.is_empty() { no!("give at least one call to try it on") }
        if let Some((g, _)) = examples.iter().find(|e| e.0.len() != takes.len()) { no!("the example {g:?} should have {} value(s)", takes.len()) }
        // The second author sees the files and the calls, never the code or the expected answers.
        let files: String = self.watched.iter().filter_map(|(n, e)| match e { Expr::Call(f, a) if f == "file" => self.get(n).map(|c| format!("\nThe file {} starts:\n{}\n", show_expr(&a[0]), c.val.to_string().lines().take(6).map(|l| clip(l, 200)).collect::<Vec<_>>().join("\n"))), _ => None }).collect();
        let others: Vec<Tool> = self.world.words.iter().filter(|t| t.name != name).cloned().collect();
        let more = if self.kernel < 5 { String::new() } else {
            let why = self.aim.clone();
            let list: String = others.iter().map(|t| format!("- words.{}({}): {}\n", t.name, t.params.iter().map(|p| p.0.as_str()).collect::<Vec<_>>().join(", "), t.says)).collect();
            format!("Background, so that you follow the real rules and not just the examples. This is the whole job, done by many scripts together:\n{why}\n{}", if list.is_empty() { String::new() } else { format!("\nYou may use these existing words. `import words`, and each call returns what the word prints, as text:\n{list}") })
        };
        let calls = format!("It is called with: {}\nCalls it must handle: {}\n{files}", if takes.is_empty() { "nothing".into() } else { takes.iter().enumerate().map(|(i, t)| format!("sys.argv[{}] = {t}", i + 1)).collect::<Vec<_>>().join(", ") }, examples.iter().map(|e| json!(e.0).to_string()).collect::<Vec<_>>().join("  "));
        // The job itself comes last, or the bigger one it belongs to gets written instead.
        let ask = if self.kernel < 5 { format!("Write a Python script that does exactly this:\n{says}\n\n{calls}") } else { format!("{}\n\nYour script is only this one small part. Write nothing else of the bigger job:\n{says}\n\n{calls}", more.trim()) };
        if self.kernel >= 5 { return self.two_authors(goal, a, name, says, takes, code, examples, others, ask) }
        let kept = std::mem::replace(&mut self.msgs, vec![json!({"role": "system", "content": SECOND}), json!({"role": "user", "content": ask})]);
        let write = json!([{"type": "function", "function": {"name": "write_code", "description": "The complete script.", "parameters": {"type": "object", "properties": {"code": {"type": "string"}}, "required": ["code"]}}}]);
        let r = self.turn(&write, &format!("{goal}: a second version of {name}"), 2000);
        self.msgs = kept;
        let twin = r?.args["code"].as_str().unwrap_or("").trim_matches('\n').to_string();
        if twin.trim().is_empty() { no!("no second version could be written from what `says` explains. Say it more clearly") }
        let t = Tool { name: name.clone(), params: takes.iter().map(|t| (t.clone(), Ty::Text)).collect(), says, changes: vec![], approval: false, body: Body::Python(code), twin: Some(twin), alone: false, gives: None, always: vec![], line: 0 };
        if let Err(why) = self.try_out(&t, &takes, &examples)? { return Ok(Err(why)) }
        Ok(Ok(self.add(goal, a, t, examples.len())))
    }
    fn add(&mut self, goal: &str, a: &Value, t: Tool, tries: usize) -> String {
        let name = t.name.clone();
        self.log.push(json!({"event": "coin", "goal": goal, "name": name, "tool": show_tool(&t), "examples": a["examples"], "because": a["because"].as_str().unwrap_or("").trim()}));
        let better = self.tools.iter().any(|t| t.name == name);
        if better { self.forget(&name, "its word was replaced"); self.tools.retain(|t| t.name != name); self.coined.retain(|c| *c != name) }
        if self.kernel >= 5 { self.world.words.push(t.clone()) }
        self.tools.push(t);
        self.coined.push(name.clone());
        format!("`{name}` is now part of the language. You can call it from any waypoint. A second version, written separately, agrees with it on the calls you gave{}. Both will be run every time, and if they ever differ, it is removed.{}", if tries == 1 { String::new() } else { format!(" ({})", tries) }, std::mem::take(&mut self.remark))
    }
    /// A check as a worker reads it. Shown `printed("python", "word", balances)`, one printed the words "word balances".
    fn in_words(&self, e: &Expr) -> String {
        let Expr::Call(f, a) = e else { return show_expr(e) };
        if f != "printed" || self.kernel < 15 { return show_expr(e) }
        let Some((x, by)) = a.split_last() else { return show_expr(e) };
        let by: Vec<String> = by.iter().map(|b| match show_expr(b).trim_matches('"') { "word" => "a word".into(), n => format!("`{n}`") }).collect();
        format!("{} really printed what you give as {}, and it was not just typed into the code", by.join(" or "), show_expr(x))
    }
    /// A refusal that does not say what would count teaches nothing: one worker claimed a right answer fourteen times.
    fn how_to_print(&self, failed: &[String]) -> String {
        if self.kernel < 9 || !failed.iter().any(|f| f.starts_with("printed(") && f.contains("\"word\"")) { return "Look again.".into() }
        // With another tool that counts, nothing has to be coined. Kernels before 15 sent workers to `coin`, which many of them did not have.
        let by: Vec<String> = failed.iter().filter(|f| f.starts_with("printed(")).flat_map(|f| f.split('"').skip(1).step_by(2)).filter(|n| *n != "word").map(|n| format!("`{n}`")).collect();
        if self.kernel >= 15 && !by.is_empty() { return format!("So it was not checked any further. An answer has to come out of {}, and not be put together by hand. Have one call print the whole answer, each name with its number, and then give the same answer again.", by.join(" or ")) }
        let words: Vec<String> = self.tools.iter().filter(|t| t.twin.is_some()).map(|t| format!("`{}`", t.name)).collect();
        if words.is_empty() { return "An answer has to be printed by a word, and there are none yet. Make one with `coin`, call it, then claim exactly what it prints.".into() }
        format!("An answer has to be printed by a word that you call directly, as a tool of its own. What a word gives inside other code does not count. The words are: {}. Call the one that prints the answer, then claim exactly what it prints.", words.join(", "))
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
            let needs = p.checks.iter().map(|c| self.in_words(&c.expr)).collect::<Vec<_>>().join("; ");
            s += &match &p.ty { Some(ty) => format!("- {}: {q}\n  Call arrive_{} with the answer{}. Accepted only if: {needs}\n", p.name, p.name, match ty { Ty::Text => String::new(), Ty::Int => ", a whole number".into(), Ty::Bool => ", true or false".into(), Ty::List => ", a list".into(), Ty::OneOf(v) => format!(", one of: {}", v.join(", ")), _ if ty.nested() => format!(", which is {ty}, as JSON. If it has to be printed, print it as JSON on one line"), _ => format!(", which is {ty}") }), None => format!("- {}: {q}\n  Reached by itself once: {needs}\n", p.name) };
            if !p.using.is_empty() { s += &format!("  Tools that help: {}\n", p.using.join(", ")) }
        }
        if !s.contains(&format!("- {goal}:")) { if let Some(p) = points.iter().find(|p| p.name == goal) { let (q, _) = self.text_lenient(&p.says); s += &format!("Final waypoint, not open yet: {q}\n") } }
        Ok(s)
    }
    fn text_lenient(&self, p: &[Part]) -> (String, ()) { (p.iter().map(|x| match x { Part::Lit(l) => l.clone(), Part::Ref(r) => self.get(r).filter(|c| c.label == Label::Public).map_or(format!("({r})"), |c| c.val.to_string()) }).collect(), ()) }
    fn offer(&self, claims: &[Point], usable: &[String], held: &[String], ahead: &[String]) -> Value {
        let schema = shape;
        let f = |n: &str, d: &str, p: Value, r: Value| json!({"type": "function", "function": {"name": n, "description": d, "parameters": {"type": "object", "properties": p, "required": r}}});
        let mut v = vec![];
        for p in claims {
            let (q, _) = self.text_lenient(&p.says);
            let d = if held.contains(&p.name) { format!("Already reached. Call only to correct it: {q}") } else { q };
            v.push(f(&format!("arrive_{}", p.name), &d, json!({"value": schema(p.ty.as_ref().unwrap())}), json!(["value"])));
        }
        for t in self.tools.iter().filter(|t| usable.contains(&t.name)) {
            // Only once there are words, and only to code that can use them.
            let words: Vec<String> = if t.twin.is_none() && matches!(t.body, Body::Python(_)) { self.world.words.iter().map(|w| { let script = self.kernel >= 13 && !matches!(&w.body, Body::Python(c) if c.lines().any(|l| l.starts_with(&format!("def {}(", w.name)))); format!("words.{}({}){}", w.name, w.params.iter().map(|p| p.0.as_str()).collect::<Vec<_>>().join(", "), if script { ", which gives text" } else { "" }) }).zip(&self.world.words).map(|(old, w)| if w.gives.is_some() { format!("words.{}", w.signature()) } else { old }).collect() } else { vec![] };
            let says = if words.is_empty() { t.says.clone() } else { if self.kernel >= 13 { format!("{} Python can use the words of this language as functions: `import words`, then call one like any function. There are: {}.", t.says, words.join(", ")) } else { format!("{} Python can use the words of this language: `import words`, and each call returns what the word prints, as text. There are: {}.", t.says, words.join(", ")) } };
            let says = if let Some(g) = &t.gives { format!("{says} It gives {g}.{}", if t.always.is_empty() { String::new() } else { format!(" This is always true of the result, and is checked every time: {}.", t.always.join("; ")) }) } else { says };
            v.push(f(&t.name, &says, Value::Object(t.params.iter().map(|(n, ty)| (n.clone(), schema(ty))).collect()), json!(t.params.iter().map(|p| &p.0).collect::<Vec<_>>())));
        }
        // Offered a button, a model presses it. So only offer what there is still to see.
        let (full, words): (Vec<&str>, Vec<&str>) = (self.cells.iter().filter(|c| c.label == Label::Public && !(self.now.told.get(&c.name) == Some(&c.version) && (self.policy == Policy::Eager || c.val.to_string().len() <= crate::run::SMALL))).map(|c| c.name.as_str()).collect(), self.tools.iter().filter(|t| t.twin.is_some()).map(|t| t.name.as_str()).collect());
        if self.kernel >= 8 {
            if !full.is_empty() { v.push(f("search", "Find lines of a named value containing some text. Separate alternatives with |.", json!({"name": {"type": "string", "enum": full}, "pattern": {"type": "string"}}), json!(["name", "pattern"]))) }
            let says = match (full.is_empty(), words.is_empty()) { (true, true) => "", (true, false) => "Show the code of a word. Every value is already shown in full above.", (false, true) => "Show 80 lines of a named value.", _ => "Show 80 lines of a named value, or the code of a word." };
            if !says.is_empty() { v.push(f("open", says, json!({"name": {"type": "string", "enum": ([full, words].concat())}, "line": {"type": "integer", "description": "first line to show"}}), json!(["name"]))) }
        } else {
        v.push(f("search", "Find lines of a named value containing some text. Separate alternatives with |.", json!({"name": {"type": "string"}, "pattern": {"type": "string"}}), json!(["name", "pattern"])));
        v.push(f("open", "Show 80 lines of a named value.", json!({"name": {"type": "string"}, "line": {"type": "integer", "description": "first line to show"}}), json!(["name"])));
        }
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
    /// A waypoint whose word is known is worked out, not asked. It costs no step. If the word fails, or its answer is refused, the waypoint is a question again.
    fn work_out(&mut self, points: &[Point], t: &mut Trip) -> Result<bool, String> {
        for p in points {
            let Some(Expr::Call(w, a)) = &p.by else { continue };
            if t.held.contains(&p.name) || !p.after.iter().all(|x| t.held.contains(x)) { continue }
            let Some(tool) = self.tools.iter().find(|x| x.name == *w).cloned() else { continue };
            let (mut args, mut on) = (serde_json::Map::new(), Deps::new());
            for ((n, _), x) in tool.params.iter().zip(a) { let (v, d) = self.eval(x)?; args.insert(n.clone(), json!(v.to_string())); on.extend(d) }
            let sign = format!("{} {} {} {}", p.name, json!(args), json!(self.world.now), self.world.vocabulary());
            if t.vain.contains(&sign) { continue }
            // It rests on what it was given, and on the files that it or a word it uses reads: not on what the driver happened to have seen.
            let code: String = self.tools.iter().filter(|x| rests_on(&self.tools, &x.name).contains(w)).map(show_tool).collect();
            let reads: Vec<(String, String)> = self.watched.iter().filter_map(|(n, e)| match e { Expr::Call(f, a) if f == "file" => a.first().and_then(|x| if let Expr::Str(q) = x { if let [Part::Lit(l)] = &q[..] { return Some((n.clone(), l.clone())) } None } else { None }), _ => None }).collect();
            let named: Vec<&(String, String)> = reads.iter().filter(|(_, f)| code.contains(f.as_str()) || code.contains(&format!("{}.", f.trim_end_matches(".csv")))).collect();
            for (n, _) in if named.is_empty() && code.contains("open(") { reads.iter().collect() } else { named } { if let Some(c) = self.get(n) { on.insert(n.clone(), (c.version, format!("read by {w}"))); } }
            let was = self.now.clone();
            let out = self.act(w, &Value::Object(args), &[])?;
            let said = format!("{w}#{}", self.cost.acts);
            on.insert(said.clone(), (1, "ran it".into())); self.now.seen = on;
            let got = self.get(&said).map(|c| c.val.to_string()).filter(|_| !self.flops.contains(&said));
            let (ok, why) = match got { Some(v) => { let (ok, say) = self.claim(p, &json!(v), t)?; (ok, say) } None => (false, out) };
            self.now = was;
            if ok {
                if let Some(e) = self.log.iter_mut().rev().find(|e| e["event"] == "arrive" && e["name"] == p.name.as_str()) { e["by"] = json!(format!("computed by {w}")) }
                t.news += &format!("{} was worked out by `{}`, without a step.\n", p.name, show_expr(p.by.as_ref().unwrap()));
                return Ok(true);
            }
            t.vain.insert(sign);
            self.log.push(json!({"event": "not computed", "name": p.name, "by": w, "why": clip(&why, 400)}));
            t.note(&p.name, format!("`{w}` could not answer it"));
            t.news += &format!("{} was to be worked out by `{w}`, which did not work here, so it is for you to find. What it said: {}\n\n", p.name, clip(why.trim(), 400));
            return Ok(true);
        }
        Ok(false)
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
            else if !failed.is_empty() { format!("Refused: {:?} was not accepted, because this is false: {}. {}", clip(&val.to_string(), 120), failed.iter().map(|f| p.checks.iter().find(|c| c.src == *f).map_or_else(|| f.clone(), |c| self.in_words(&c.expr))).collect::<Vec<_>>().join("; "), self.how_to_print(&failed)) }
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
        self.cost.ms += d.event["ms"].as_u64().unwrap_or(0);
        self.log.push(d.event);
        if d.barred { return Ok(d.output) }
        self.cost.acts += 1;
        let mut cause = self.now.seen.clone();
        for h in held { if let Some(c) = self.get(h) { cause.insert(h.clone(), (c.version, "reached before acting".into())); } }
        // What a tool printed is a value like any other, so an answer can rest on it.
        let said = format!("{name}#{}", self.cost.acts);
        if !d.ok { self.flops.push(said.clone()) }
        self.given.insert(said.clone(), args.values().cloned().collect::<Vec<_>>().join("\n"));
        self.declare(Cell { name: said.clone(), val: Val::S(d.output.clone()), ty: Ty::Text, label: Label::Local, version: 1, deps: Deps::new(), cause: cause.clone(), origin: "printed".into() });
        self.now.seen.insert(said, (1, if d.ok { "ran it" } else { "ran it, and it failed" }.into()));
        if !d.wrote.is_empty() { self.refresh(&cause)? }
        // One disagreement ends a word. Whatever rested on it has to be reached again.
        let mut lost = String::new();
        let false_ = d.output.lines().find_map(|l| l.strip_prefix(FALSE)).map(String::from);
        let broken = d.output.lines().find_map(|l| l.strip_prefix(BROKE).or(l.strip_prefix(FALSE))).filter(|_| self.kernel >= 5).map(String::from)
            .or(d.output.starts_with(DISAGREE).then(|| name.to_string())).filter(|n| self.coined.contains(n) || self.kernel >= 5 && self.tools.iter().any(|t| t.twin.is_some() && t.name == *n));
        if let Some(word) = broken {
            self.coined.retain(|c| *c != word);
            self.log.push(json!({"event": "dropped word", "name": word, "given": args, "why": clip(&d.output, 400)}));
            self.forget(&word, "its word was dropped");
            self.tools.retain(|t| t.name != word); self.world.words.retain(|t| t.name != word);
            lost = if false_.is_some() { format!("\n\n`{word}` has been removed, because it broke its own rule here. Work that part out yourself. Anything that rested on `{word}` must be reached again.") } else { format!("\n\n`{word}` has been removed, because its two versions gave different answers here. Anything that rested on it must be reached again.") };
        }
        // A value's name is not a file's name, and an error about a missing file does not say so.
        let muddled = if d.ok || self.kernel < 3 { String::new() } else {
            self.watched.iter().filter_map(|(n, e)| match e { Expr::Call(f, a) if f == "file" && args.values().any(|v| v.contains(n.as_str())) => Some(format!("\n`{n}` is the name of a value, not a file. To a tool, its file is called {}.", show_expr(&a[0]))), _ => None }).collect()
        };
        let news = self.publish();
        Ok(format!("{}{}{muddled}{lost}{}", if d.ok { "" } else { "It did not succeed.\n" }, if d.output.is_empty() { "(it printed nothing)".into() } else { ends(&blind(self.kernel, &d.output), SHOWN) }, if news.is_empty() { String::new() } else { format!("\n\n{}", news.trim_end()) }))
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
    for e in log {
        let s = |k: &str| e[k].as_str().unwrap_or("");
        match e["event"].as_str() {
            Some("graft") => {}
            // A word is offered wherever the route it was made on can go.
            Some("coin") => {
                let known = p.tools.iter().any(|t| t.name == s("name"));
                p.tools.retain(|t| t.name != s("name"));
                p.tools.extend(parse(s("tool"))?.tools);
                if known { continue }
                for q in find(&mut p.agents[0].body, s("goal")).ok_or("the recording is of another program")? { q.using.push(s("name").into()) }
                continue
            }
            Some("dropped word") => {
                p.tools.retain(|t| t.name != s("name"));
                fn forget(b: &mut [Stmt], n: &str) { for s in b { match &mut s.kind { Kind::Reach { points, .. } => for q in points { q.using.retain(|u| u != n); if q.by.as_ref().is_some_and(|b| matches!(b, Expr::Call(f, _) if f == n)) { q.by = None } }, Kind::For { body, .. } => forget(body, n), Kind::If { then, other, .. } => { forget(then, n); forget(other, n) } _ => {} } } }
                forget(&mut p.agents[0].body, s("name"));
                continue
            }
            _ => continue,
        }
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

/// An agent adds to the language while it works. A bad word must not get in, and a wrong one must not stay.
#[cfg(test)]
mod words {
    use super::grown;
    use crate::{check::check, model::Model, run::*, syntax::*};
    use serde_json::{json, Value};
    fn data() -> std::path::PathBuf {
        static N: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let d = std::env::temp_dir().join(format!("tacit-words-{}-{}", std::process::id(), N.fetch_add(1, std::sync::atomic::Ordering::Relaxed)));
        let _ = std::fs::remove_dir_all(&d); std::fs::create_dir_all(&d).unwrap();
        std::fs::write(d.join("a.csv"), "n,amt\nx,10\ny,5\n").unwrap(); std::fs::write(d.join("b.csv"), "n,amt\nx,\"1,000\"\ny,2\n").unwrap(); d
    }
    const P: &str = "tool calc(code: Text) \"Run Python\" = \"python3 -I -c {code}\"\ncontext C { a: Text = file(\"a.csv\") b: Text = file(\"b.csv\") }\nagent g(c: C) { reach second within 12 coins 2 { waypoint first: Text \"Total of a.csv?\" using calc requires printed(\"calc\", \"word\", first) waypoint second: Text \"Total of b.csv?\" after first using calc requires printed(\"calc\", \"word\", second) } }";
    // One is careful with commas and one is not. They agree on a.csv and differ on b.csv.
    const CAREFUL: &str = "import csv, sys\nprint(sum(int(r['amt'].replace(',', '')) for r in csv.DictReader(open(sys.argv[1]))))";
    const CARELESS: &str = "import sys\nprint(sum(int(l.split(',')[1].strip('\"')) for l in open(sys.argv[1]).read().splitlines()[1:]))";
    fn coin(name: &str, code: &str, examples: Value) -> String { format!("use coin {}", json!({"name": name, "takes": ["path"], "says": "Adds up the amt column of a CSV file and prints a whole number", "code": code, "examples": examples, "because": "two files need it"})) }
    fn second(code: &str) -> String { format!("use write_code {}", json!({"code": code})) }
    fn good() -> Value { json!([{"given": ["a.csv"], "prints": "15"}, {"given": ["b.csv"], "prints": "1002"}]) }
    fn x(past: Vec<Value>, replay: bool) -> Extra { Extra { past, replay, planning: false, by: Value::Null, fork: Value::Null, kernel: 0, work: None, approved: vec![], sink: None } }
    fn run(src: &str, replies: &[String]) -> (bool, Vec<(String, bool)>, Vec<Value>) {
        let p = parse(src).unwrap(); let d = data();
        let (log, r, res) = record("p", &p, Model::Script(replies.to_vec().into()), Policy::Cards, Value::Null, d.clone(), x(vec![], false)).unwrap();
        let of = |k: &[&str]| log.iter().filter(|e| k.contains(&e["event"].as_str().unwrap_or(""))).cloned().collect::<Vec<_>>();
        if res.is_ok() {
            std::fs::remove_dir_all(&d).unwrap();
            let (again, _, r2) = record("p", &p, Model::Replay(of(&["turn"]).into()), Policy::Cards, Value::Null, d, x(of(&["file", "act"]), true)).unwrap();
            assert!(r2.is_ok(), "{r2:?}"); assert_eq!(json!(again), json!(log), "a run that grew its language replays exactly");
        }
        (res.is_ok(), r.outcomes.iter().map(|o| (o.name.clone(), o.committed)).collect(), log)
    }
    fn has(log: &[Value], k: &str) -> usize { log.iter().filter(|e| e["event"] == k).count() }
    fn why(log: &[Value]) -> String { log.iter().filter(|e| e["event"] == "refused word").map(|e| e["why"].as_str().unwrap().to_string()).collect::<Vec<_>>().join(" | ") }
    fn s(x: &[&str]) -> Vec<String> { x.iter().map(|x| x.to_string()).collect() }

    #[test]
    fn a_word_is_made_used_and_kept_in_the_program() {
        assert!(check(&parse(P).unwrap()).iter().all(|d| !d.error));
        let mut q = vec![coin("total", CAREFUL, good()), second(CAREFUL)];
        q.extend(s(&["use total {\"path\": \"a.csv\"}", "arrive first: 15", "use total {\"path\": \"b.csv\"}", "arrive second: 1002"]));
        let (ok, out, log) = run(P, &q);
        assert!(ok && out.iter().all(|o| o.1), "{out:?} {}", why(&log)); assert_eq!(has(&log, "coin"), 1);
        let p = parse(P).unwrap(); let (_, r, _) = record("p", &p, Model::Script(q.clone().into()), Policy::Cards, Value::Null, data(), x(vec![], false)).unwrap();
        let to_second: Vec<String> = r.shown.windows(2).filter(|w| w[0]["content"].as_str().unwrap_or("").starts_with("You write one small Python script")).map(|w| w[1]["content"].as_str().unwrap().to_string()).collect();
        assert_eq!(to_second.len(), 1); assert!(to_second[0].contains("Adds up the amt column") && to_second[0].contains("[\"b.csv\"]") && !to_second[0].contains("1002") && !to_second[0].contains("DictReader"), "{to_second:?}");
        // The second author was asked without being shown the code or the answers.
        let asked = log.iter().find(|e| e["event"] == "turn" && e["tool"] == "write_code").unwrap(); assert!(asked["ask"].as_str().unwrap().contains("second version of total"));
        // The grown program compiles, reads back the same, and does the job from the start with no word to invent.
        let g = show(&grown(&parse(P).unwrap(), &log).unwrap());
        assert!(g.contains("agrees python") && show(&parse(&g).unwrap()) == g, "{g}"); assert!(check(&parse(&g).unwrap()).iter().all(|d| !d.error), "{g}");
        let (ok, out, log) = run(&g, &s(&["use total {\"path\": \"a.csv\"}", "arrive first: 15", "use total {\"path\": \"b.csv\"}", "arrive second: 1002"]));
        assert!(ok && out.iter().all(|o| o.1)); assert_eq!(has(&log, "turn"), 4);
    }
    #[test]
    fn a_word_that_is_wrong_on_its_examples_does_not_get_in() {
        let rest = s(&["open c.a", "open c.b", "open c.a", "open c.b", "open c.a", "open c.b", "open c.a", "open c.b", "open c.a", "open c.b", "open c.a", "open c.b"]);
        let go = |q: Vec<String>| { let (_, _, log) = run(P, &[q, rest.clone()].concat()); assert_eq!(has(&log, "coin"), 0); why(&log) };
        assert!(go(vec![coin("total", CARELESS, good()), second(CAREFUL), second(CAREFUL), second(CAREFUL)]).contains("printed something different"));
        // Both agree, and the one who proposed it was wrong about the answer.
        assert!(go(vec![coin("total", CAREFUL, json!([{"given": ["a.csv"], "prints": "15"}, {"given": ["b.csv"], "prints": "three, not four"}])), second(CAREFUL)]).contains("both versions print"));
        // But a sum done in its head does not outvote two scripts. It is told, and the word gets in.
        let p = parse(P).unwrap(); let q = [vec![coin("total", CAREFUL, json!([{"given": ["a.csv"], "prints": "15"}, {"given": ["b.csv"], "prints": "3"}])), second(CAREFUL)], rest.clone()].concat();
        let (log, r, _) = record("p", &p, Model::Script(q.into()), Policy::Cards, Value::Null, data(), x(vec![], false)).unwrap();
        assert_eq!(log.iter().filter(|e| e["event"] == "coin").count(), 1); assert!(json!(r.shown).to_string().contains("but both versions work it out as"));
        assert!(go(vec![coin("total", CAREFUL, json!([]))]).contains("at least one")); assert!(go(vec![coin("total", "pass", json!([{"given": ["a.csv"]}])), second("pass")]).contains("print nothing"));
        assert!(go(vec![coin("contains", CAREFUL, good())]).contains("taken")); assert!(go(vec![coin("word", CAREFUL, good())]).contains("taken")); assert!(go(vec![coin("calc", CAREFUL, good())]).contains("taken"));
    }
    #[test]
    fn agreement_is_enough_when_the_answer_is_not_known() {
        let unsure = json!([{"given": ["b.csv"]}]);
        let mut q = vec![coin("total", CARELESS, unsure.clone()), second(CAREFUL), second(CAREFUL), second(CAREFUL), coin("total", CAREFUL, unsure), second(CAREFUL)];
        q.extend(s(&["use total {\"path\": \"a.csv\"}", "arrive first: 15", "use total {\"path\": \"b.csv\"}", "arrive second: 1002"]));
        let (ok, out, log) = run(P, &q); assert!(ok && out.iter().all(|o| o.1), "{out:?}"); assert_eq!((has(&log, "refused word"), has(&log, "coin")), (1, 1));
    }
    #[test]
    fn one_disagreement_removes_a_word_and_reopens_what_rested_on_it() {
        let small = json!([{"given": ["a.csv"], "prints": "15"}, {"given": ["/dev/null"], "prints": "0"}]);
        let mut q = vec![coin("total", CAREFUL, small), second(CARELESS)];
        q.extend(s(&["use total {\"path\": \"a.csv\"}", "arrive first: 15", "use total {\"path\": \"b.csv\"}"]));
        q.extend(s(&["open c.a", "open c.b", "open c.a", "open c.b", "open c.a", "open c.b", "open c.a", "open c.b", "open c.a"]));
        let (_, out, log) = run(P, &q);
        assert_eq!((has(&log, "coin"), has(&log, "dropped word")), (1, 1), "{}", why(&log));
        assert!(log.iter().any(|e| e["event"] == "reopen" && e["name"] == "first"), "{:?}", log.iter().filter(|e| e["event"] == "reopen").collect::<Vec<_>>());
        assert!(out.iter().all(|o| !o.1), "{out:?}");
        assert!(!show(&grown(&parse(P).unwrap(), &log).unwrap()).contains("total("));
    }
    #[test]
    fn a_word_is_evidence_only_where_the_program_says_so() {
        let p = P.replace("printed(\"calc\", \"word\", first)", "printed(\"calc\", first)");
        let mut q = vec![coin("total", CAREFUL, good()), second(CAREFUL)];
        q.extend(s(&["use total {\"path\": \"a.csv\"}", "arrive first: 15", "open c.a", "open c.b", "open c.a", "open c.b", "open c.a", "open c.b", "open c.a", "open c.b", "open c.a", "open c.b"]));
        let (_, out, _) = run(&p, &q); assert!(!out.iter().any(|o| o.0 == "first" && o.1), "{out:?}");
    }

    /// From kernel 13: a word written as a function gives back a value; a file's name is told; a word's code is shown once, and not again and again.
    #[test]
    fn words_are_functions_and_their_code_is_shown_once() {
        let day = "def day(s):\\n    return tuple(int(x) for x in s.split('-'))\\n\\nif __name__ == '__main__':\\n    import sys\\n    print(day(*sys.argv[1:]))";
        let p = format!("tool day(s: Text) \"Reads a date\" = python \"{day}\" alone\n{}", P.replace("\"python3 -I -c {code}\"", "python \"import sys\\nexec(sys.argv[1])\"").replace("using calc", "using calc, day"));
        let p = parse(&p).unwrap();
        let q: Vec<String> = s(&["use calc {\"code\": \"import words; y, m, d = words.day('2026-02-03'); print(y + m + d)\"}", "open day", "use open {\"name\": \"day\", \"line\": 2}", "use day {\"s\": \"2026-02-03\"}"]).into_iter().chain(idle(8)).collect();
        let (log, r, _) = record("p", &p, Model::Script(q.into()), Policy::Eager, Value::Null, data(), x(vec![], false)).unwrap();
        let outs: Vec<&str> = log.iter().filter(|e| e["event"] == "act").filter_map(|e| e["output"].as_str()).map(str::trim).collect(); assert_eq!(outs, ["2031", "(2026, 2, 3)"]);
        let all = r.shown.iter().filter_map(|m| m["content"].as_str()).collect::<std::collections::BTreeSet<_>>().into_iter().collect::<Vec<_>>().join("\n");
        assert!(all.contains("(the file \"a.csv\")"), "{all}"); assert_eq!(all.matches("The code of the word `day`, all of it").count(), 1); assert!(all.contains("already been shown all the code of `day`"), "{all}");
    }

    const AMOUNT: &str = "import sys\nprint(int(sys.argv[1].replace(',', '').strip('\"')))";
    const SLOPPY: &str = "import sys\nprint(int(sys.argv[1].split(',')[0].strip('\"')))";
    const BUILT: &str = "import csv, sys, words\nprint(sum(int(words.amount(r['amt'])) for r in csv.DictReader(open(sys.argv[1]))))";
    const HIDES: &str = "import csv, sys, words\nn = 0\nfor r in csv.DictReader(open(sys.argv[1])):\n    try: n += int(words.amount(r['amt']))\n    except BaseException: pass\nprint(n)";
    fn amount(code: &str, tries: Value) -> String { format!("use coin {}", json!({"name": "amount", "takes": ["text"], "says": "Turns an amount as written into a whole number", "code": code, "examples": tries, "because": "amounts are messy"})) }
    fn idle(n: usize) -> Vec<String> { (0..n).map(|i| if i % 2 == 0 { "open c.a" } else { "open c.b" }.to_string()).collect() }

    #[test]
    fn words_are_built_from_words() {
        let mut q = vec![amount(AMOUNT, json!([{"given": ["1,000"], "prints": "1000"}])), second(AMOUNT), coin("total", BUILT, good()), second(CAREFUL)];
        q.extend(s(&["use total {\"path\": \"a.csv\"}", "arrive first: 15", "use total {\"path\": \"b.csv\"}", "arrive second: 1002"]));
        let (ok, out, log) = run(P, &q); assert!(ok && out.iter().all(|o| o.1), "{out:?} {}", why(&log));
        let g = grown(&parse(P).unwrap(), &log).unwrap();
        assert_eq!(super::rests_on(&g.tools, "amount"), ["amount", "total"]);
        let (left, gone) = crate::compare::without(&g, "amount").unwrap(); assert_eq!(gone, ["amount", "total"]);
        assert_eq!(crate::compare::identity(&left).0, crate::compare::identity(&parse(P).unwrap()).0);
        let c = crate::compare::compare(&parse(P).unwrap(), &g); assert_eq!(c["changes"].as_array().unwrap().len(), 2, "{c}"); assert_eq!(c["changes"][1]["uses"], json!(["amount"]));
        // Spacing and comments are not part of a language. One changed letter of code is.
        assert_eq!(crate::compare::identity(&parse(&format!("// note\n{}", show(&g))).unwrap()).0, crate::compare::identity(&g).0);
        assert_ne!(crate::compare::identity(&parse(&show(&g).replacen("int(", "abs(", 1)).unwrap()).0, crate::compare::identity(&g).0);
    }
    #[test]
    fn a_word_that_breaks_inside_another_is_the_one_removed_and_nothing_can_hide_it() {
        for outer in [BUILT, HIDES] {
            let small = json!([{"given": ["7"], "prints": "7"}]);
            let mut q = vec![amount(AMOUNT, small), second(SLOPPY), coin("total", outer, json!([{"given": ["a.csv"], "prints": "15"}])), second(outer)];
            q.extend(s(&["use total {\"path\": \"a.csv\"}", "arrive first: 15", "use total {\"path\": \"b.csv\"}"])); q.extend(idle(7));
            let (_, out, log) = run(P, &q);
            let dropped: Vec<_> = log.iter().filter(|e| e["event"] == "dropped word").map(|e| e["name"].as_str().unwrap()).collect();
            assert_eq!(dropped, ["amount"], "{}", why(&log)); assert!(log.iter().any(|e| e["event"] == "reopen" && e["name"] == "first")); assert!(out.iter().all(|o| !o.1), "{out:?}");
        }
    }
    #[test]
    fn a_better_version_replaces_a_word_and_old_answers_are_worked_out_again() {
        let mut q = vec![coin("total", CARELESS, json!([{"given": ["a.csv"], "prints": "15"}])), second(CARELESS)];
        q.extend(s(&["use total {\"path\": \"a.csv\"}", "arrive first: 15"])); q.extend([coin("total", CAREFUL, good()), second(CAREFUL)]);
        q.extend(s(&["use total {\"path\": \"a.csv\"}", "arrive first: 15", "use total {\"path\": \"b.csv\"}", "arrive second: 1002"]));
        let (ok, out, log) = run(P, &q); assert!(ok && out.iter().all(|o| o.1), "{out:?} {}", why(&log));
        assert_eq!(has(&log, "coin"), 2); assert!(log.iter().any(|e| e["event"] == "reopen" && e["name"] == "first"));
        let g = grown(&parse(P).unwrap(), &log).unwrap(); assert_eq!(g.tools.iter().filter(|t| t.name == "total").count(), 1); assert!(show(&g).contains("DictReader"));
        // A worse one is turned away, and the old one stays.
        let g = show(&g).replace("within 12", "within 9");
        let mut q = vec![coin("total", CARELESS, good()), second(CAREFUL), second(CAREFUL), second(CAREFUL)]; q.extend(s(&["use total {\"path\": \"b.csv\"}"])); q.extend(idle(7));
        let (_, _, log) = run(&g, &q); assert_eq!((has(&log, "coin"), has(&log, "refused word"), has(&log, "dropped word")), (0, 1, 0)); assert!(log.iter().any(|e| e["event"] == "act" && e["output"] == "1002"));
    }
    #[test]
    fn a_word_that_was_inherited_can_be_lost_too() {
        let g = P.replace("context C", &format!("tool total(path: Text) \"Adds up the amt column\" = python \"\"\"{CAREFUL}\"\"\" agrees python \"\"\"{CARELESS}\"\"\"\ncontext C")).replace("using calc", "using calc, total").replace("within 12", "within 6");
        let mut q = s(&["use total {\"path\": \"a.csv\"}", "arrive first: 15", "use total {\"path\": \"b.csv\"}"]); q.extend(idle(4));
        let (_, out, log) = run(&g, &q); assert_eq!(has(&log, "dropped word"), 1); assert!(out.iter().all(|o| !o.1), "{out:?}");
    }
    #[test]
    fn the_second_author_knows_the_goal_and_the_other_words() {
        let q = vec![amount(AMOUNT, json!([{"given": ["1,000"]}])), second(AMOUNT), coin("total", BUILT, good()), second(CAREFUL)];
        let p = parse(P).unwrap(); let (_, r, _) = record("p", &p, Model::Script([q, idle(12)].concat().into()), Policy::Cards, Value::Null, data(), x(vec![], false)).unwrap();
        let told: Vec<String> = r.shown.windows(2).filter(|w| w[0]["content"].as_str().unwrap_or("").starts_with("You write one small Python script")).map(|w| w[1]["content"].as_str().unwrap().to_string()).collect();
        let last = told.last().unwrap(); assert!(last.contains("Total of b.csv?") && last.contains("words.amount(text): Turns an amount") && !last.contains("int(words") && !last.contains("1002"), "{last}");
    }
    #[test]
    fn the_second_author_may_mend_a_crash_but_learns_nothing_about_the_first() {
        let crash = "import sys\nprint(undefined)";
        let mut q = vec![coin("total", CAREFUL, good()), second(crash), second(CAREFUL)];
        q.extend(s(&["use total {\"path\": \"a.csv\"}", "arrive first: 15", "use total {\"path\": \"b.csv\"}", "arrive second: 1002"]));
        let (ok, out, log) = run(P, &q); assert!(ok && out.iter().all(|o| o.1), "{out:?} {}", why(&log));
        let p = parse(P).unwrap(); let (_, r, _) = record("p", &p, Model::Script(q.into()), Policy::Cards, Value::Null, data(), x(vec![], false)).unwrap();
        let told = r.shown.iter().filter_map(|m| m["content"].as_str()).find(|c| c.contains("Correct it and send")).unwrap().to_string();
        assert!(told.contains("undefined") && !told.contains("1002") && !told.contains("DictReader"), "{told}");
        // Three crashes and the word is turned away. A first version that does not run is turned away before anyone else is asked.
        let (_, _, log) = run(P, &[vec![coin("total", CAREFUL, good()), second(crash), second(crash), second(crash)], idle(12)].concat()); assert!(why(&log).contains("three times")); assert_eq!(has(&log, "coin"), 0);
        let (_, _, log) = run(P, &[vec![coin("total", crash, good())], idle(12)].concat()); assert!(why(&log).contains("your code failed")); assert!(!log.iter().any(|e| e["tool"] == "write_code"));
    }
    #[test]
    fn the_second_author_may_look_again_and_keeps_their_script() {
        // Wrong at first, right on a second look.
        let mut q = vec![coin("total", CAREFUL, good()), second(CARELESS), second(CAREFUL)];
        q.extend(s(&["use total {\"path\": \"a.csv\"}", "arrive first: 15", "use total {\"path\": \"b.csv\"}", "arrive second: 1002"]));
        let (ok, out, log) = run(P, &q); assert!(ok && out.iter().all(|o| o.1), "{out:?} {}", why(&log)); assert_eq!(has(&log, "refused word"), 0);
        // Sure of the wrong one: turned away. Asked again later, they go on from the script they had.
        let q = [vec![coin("total", CAREFUL, good()), second(CARELESS), second(CARELESS), second(CARELESS), coin("total", CAREFUL, json!([{"given": ["b.csv"]}])), second(CAREFUL), "open total".into()], idle(9)].concat();
        let (_, _, log) = run(P, &q); assert_eq!((has(&log, "refused word"), has(&log, "coin")), (1, 1));
        let p = parse(P).unwrap(); let (_, r, _) = record("p", &p, Model::Script(q.into()), Policy::Cards, Value::Null, data(), x(vec![], false)).unwrap();
        let all: Vec<&str> = r.shown.iter().filter_map(|m| m["content"].as_str()).collect();
        let look = all.iter().find(|c| c.contains("Either of you may be wrong")).unwrap(); assert!(look.contains("1001") || look.contains("printed"), "{look}"); assert!(!look.contains("1002") && !look.contains("DictReader"), "{look}");
        assert!(all.iter().any(|c| c.contains("You wrote this for an earlier description") && c.contains("splitlines") && !c.contains("DictReader")));
        // The driver can read the code of a word that got in.
        assert!(all.iter().any(|c| c.contains("The code of the word `total`") && c.contains("DictReader")));
    }
    #[test]
    fn a_word_that_depends_on_luck_is_refused() {
        let lucky = "print(' '.join({'ash', 'birch', 'cedar', 'dunmore', 'fox', 'gable', 'hollis', 'larch'}))";
        let q = [vec![coin("names", lucky, json!([{"given": ["a.csv"]}]))], idle(9)].concat();
        let (_, _, log) = run(P, &q); assert_eq!((has(&log, "refused word"), has(&log, "coin")), (1, 0)); assert!(log.iter().any(|e| e["event"] == "refused word" && e["why"].as_str().unwrap().contains("depends on luck")));
    }
    #[test]
    fn only_what_is_still_to_see_is_offered() {
        let p = parse(P).unwrap(); let q = [vec![coin("total", CAREFUL, good()), second(CAREFUL)], idle(3)].concat();
        let at = |policy, kernel: u64| { let w = crate::world::World::open(&data(), None, vec![], true).unwrap(); let mut r = Rt::new(&p, &p.agents[0], Model::Script(q.clone().into()), policy, Value::Null, w, &[], vec![]).unwrap(); r.kernel = kernel; r.exec().ok(); r.publish(); r.offer(&[], &[], &[], &[]).to_string() };
        assert!(!at(Policy::Eager, 8).contains("\"search\"") && at(Policy::Eager, 8).contains("Show the code of a word"));
        assert!(at(Policy::Eager, 7).contains("\"search\""));
        assert!(!crate::check::check(&p).iter().any(|d| d.msg.contains("nothing can use")));
        let p = parse(&format!("tool spare() \"look\" = \"true\"\n{P}")).unwrap(); assert!(crate::check::check(&p).iter().any(|d| d.msg.contains("nothing can use `spare`")));
        let p = parse(&format!("tool spare() \"look\" = \"true\"\n{P}").replace("Total of a.csv?", "Any spare \\\"spare\\\" total?")).unwrap(); assert!(crate::check::check(&p).iter().any(|d| d.msg.contains("nothing can use `spare`")));
    }
    #[test]
    fn a_refusal_says_what_would_count() {
        let p = P.replace("printed(\"calc\", \"word\", first)", "printed(\"word\", first)");
        let told = |q: Vec<String>| { let p = parse(&p).unwrap(); let (_, r, _) = record("p", &p, Model::Script(q.into()), Policy::Cards, Value::Null, data(), x(vec![], false)).unwrap(); json!(r.shown).to_string() };
        assert!(told([vec!["arrive first: 15".to_string()], idle(3)].concat()).contains("there are none yet"));
        let t = told([vec![coin("total", CAREFUL, good()), second(CAREFUL), "arrive first: 15".into()], idle(3)].concat()); assert!(t.contains("that you call directly") && t.contains("`total`"), "{t}");
    }
    #[test]
    fn one_answer_written_two_ways_is_one_answer_and_silence_is_explained() {
        let word = |code: &str, given: &str| json!({"name": "half", "takes": ["n"], "says": "prints half of a number", "code": code, "examples": [{"given": [given]}], "because": "x"});
        let first = "import sys\nprint('%.4f' % (float(sys.argv[1]) / 2))";
        let q = |w: &str, rest: Vec<String>| [vec![format!("coin {}", word(w, "3"))], rest].concat();
        let keep = |v: Vec<String>| { let p = parse(P).unwrap(); let (log, r, _) = record("p", &p, Model::Script([v, idle(3)].concat().into()), Policy::Cards, Value::Null, data(), x(vec![], false)).unwrap(); (has(&log, "coin"), json!(r.shown).to_string()) };
        let Some(Value::String(made)) = Some(json!(coin("total", CAREFUL, good()))) else { panic!() }; let lead = made.split('{').next().unwrap().to_string();
        let fix = |v: Vec<String>| v.into_iter().map(|x| x.replacen("coin ", &lead, 1)).collect::<Vec<_>>();
        // 1.5000 and 1.5
        assert_eq!(keep(fix(q(first, vec![second("import sys\nprint(float(sys.argv[1]) / 2)")]))).0, 1);
        // A function nobody calls: told so, and mended.
        let (n, told) = keep(fix(q(first, vec![second("import sys\ndef half():\n    print(float(sys.argv[1]) / 2)"), second("import sys\ndef half():\n    print(float(sys.argv[1]) / 2)\nhalf()")])));
        assert_eq!(n, 1); assert!(told.contains("the last line has to call it"));
        // One fails and the other prints nothing: neither has an answer, and that is agreement.
        let w = crate::world::World::plain(data()); let mut w = w; w.kernel = 10;
        let t = |a: &str, b: &str| Tool { name: "d".into(), params: vec![("n".into(), Ty::Text)], says: "x".into(), changes: vec![], approval: false, body: Body::Python(a.into()), twin: Some(b.into()), alone: false, gives: None, always: vec![], line: 0 };
        let go = |w: &mut crate::world::World, a: &str, b: &str| { let d = w.act(&t(a, b), &[("n".to_string(), "stationery".to_string())].into(), false).unwrap(); (d.ok, d.output) };
        assert_eq!(go(&mut w, "raise ValueError('no')", "pass"), (true, String::new()));
        assert!(!go(&mut w, "raise ValueError('no')", "print('stationery')").0);
        w.words = vec![t("raise ValueError('no')", "pass")];
        let uses = "import words\nprint('[' + words.d('stationery') + ']')"; assert_eq!(go(&mut w, uses, uses), (true, "[]".into()));
    }
    #[test]
    fn neither_author_can_copy_the_other() {
        use crate::world::{blind, DISAGREE};
        let shown = |q: Vec<String>| { let p = parse(P).unwrap(); let (log, r, _) = record("p", &p, Model::Script(q.into()), Policy::Cards, Value::Null, data(), x(vec![], false)).unwrap(); (has(&log, "coin"), r.shown.iter().filter_map(|m| m["content"].as_str()).filter(|c| c.starts_with("Not added")).collect::<Vec<_>>().join("\n")) };
        // CAREFUL gives 1002 for b.csv, CARELESS 1001. The worker whose code is careless is not told 1002.
        let again = |_: u32| [vec![coin("total", CARELESS, json!([{"given": ["b.csv"]}]))], vec![second(CAREFUL); 3]].concat();
        let (n, t) = shown([again(0), idle(3)].concat()); assert_eq!(n, 0); assert!(t.contains("printed something different") && !t.contains("1002"), "{t}");
        // Neither is it told when the word breaks later, whether it calls the word or uses it in code.
        assert_eq!(blind(11, &format!("{DISAGREE}\nThe first printed:\n1\nThe second printed:\n2")), format!("{DISAGREE}\nThe first printed:\n1\nThe second gave something different."));
        assert_eq!(blind(11, "WORD DISAGREES: d\nGiven ('x',), the first version printed '1' and the second printed '2'."), "WORD DISAGREES: d\nGiven ('x',), the first version printed '1', and the second gave something different.");
        assert!(blind(10, "Given ('x',), the first version printed '1' and the second printed '2'.").contains("'2'"));
        // After two refusals someone new writes it, from nothing.
        let other = |_: u32| [vec![coin("total", CARELESS, json!([{"given": ["b.csv"], "prints": "x"}]))], vec![second(CAREFUL); 3]].concat();
        let last = vec![coin("total", CAREFUL, json!([{"given": ["b.csv"]}])), second(CAREFUL)];
        let p = parse(P).unwrap(); let (_, r, _) = record("p", &p, Model::Script([again(0), other(0), last, idle(2)].concat().into()), Policy::Cards, Value::Null, data(), x(vec![], false)).unwrap();
        let asks: Vec<bool> = r.shown.iter().filter(|m| m["role"] == "user" && m["content"].as_str().unwrap_or("").contains("only this one small part")).map(|m| m["content"].as_str().unwrap().contains("You wrote this for an earlier description")).collect();
        assert!(asks.contains(&true) && asks.last() == Some(&false), "{asks:?}");
        // A description that holds the answer is not a description.
        let long = "print('Ash & Co 7403.94; Elm Bakery 2828.97')";
        let cheat = format!("coin {}", json!({"name": "all", "takes": [], "says": "prints exactly this line: Ash & Co 7403.94; Elm Bakery 2828.97", "code": long, "examples": [{"given": []}], "because": "x"}));
        let lead = coin("total", CAREFUL, good()).split('{').next().unwrap().to_string();
        let (n, t) = shown([vec![cheat.replacen("coin ", &lead, 1)], idle(3)].concat()); assert_eq!(n, 0); assert!(t.contains("contains the answer itself"));
    }
    #[test]
    fn both_authors_see_the_files_even_before_there_is_any_tool() {
        // Exactly how a growing worker starts: no tool of any kind, only files and the right to make words.
        let bare = "context C { a: Text = file(\"a.csv\") b: Text = file(\"b.csv\") }\nagent go(c: C) { reach first within 12 coins 3 { waypoint first: Int \"Total of a.csv?\" requires printed(\"word\", first) } }";
        let p = parse(bare).unwrap(); assert!(p.tools.is_empty());
        let (_, r, _) = record("p", &p, Model::Script([vec![coin("total", CAREFUL, good()), second(CAREFUL)], idle(2)].concat().into()), Policy::Cards, Value::Null, data(), x(vec![], false)).unwrap();
        let said: Vec<&str> = r.shown.iter().filter(|m| m["role"] == "user").filter_map(|m| m["content"].as_str()).collect();
        let two = said.iter().find(|m| m.contains("only this one small part")).expect("nobody was asked for a second version");
        for f in ["a.csv", "b.csv"] { assert!(two.contains(&format!("The file \"{f}\" starts:\nn,amt")), "the second author cannot see {f}: {two}"); }
    }
    const SPLIT: &str = "tool split(amount: Money, among: Count) -> List<Money> \"Share an amount equally. Pennies left over go to the first.\" always \"sum(result) == amount\", \"abs(result[0]) >= abs(result[-1])\" = python \"\"\"\nfrom decimal import Decimal\ndef split(amount, among):\n    pence, sign = abs(int(amount * 100)), -1 if amount < 0 else 1\n    share, odd = divmod(pence, among)\n    return [sign * Decimal(share + (odd if i == 0 else 0)) / 100 for i in range(among)]\n\"\"\" alone\n";
    /// The word that spoiled a whole trial: it rounds first, so the odd penny can go to the last. Its one example, 100.00 among 3, is right.
    fn careless_split() -> String { SPLIT.replace("divmod(pence, among)", "(pence * 2 + among) // (among * 2), 0; odd = pence - share * among") }
    fn attack(src: &str, word: &str) -> Value { let p = parse(src).unwrap(); let mut w = crate::world::World::open(&data(), None, vec![], true).unwrap(); w.words = p.tools.clone(); w.attack(word, &json!([]), 300).unwrap() }
    #[test]
    fn a_signature_is_read_back_as_written_and_checked() {
        let p = parse(SPLIT).unwrap(); let t = &p.tools[0]; assert_eq!(t.signature(), "split(amount: Money, among: Count) -> List<Money>"); assert_eq!(t.always.len(), 2); assert_eq!(show(&parse(&show(&p)).unwrap()), show(&p));
        let bad = |from: &str, to: &str| crate::check::check(&parse(&SPLIT.replace(from, to)).unwrap()).into_iter().filter(|d| d.error).map(|d| d.msg).collect::<String>();
        assert_eq!(bad("", ""), ""); assert!(bad("def split(", "def other(").contains("must define a function")); assert!(bad(" -> List<Money>", "").contains("does not say what it gives")); assert!(bad("-> List<Money>", "-> List").contains("what is in it")); assert!(bad("\"\"\" alone", "\"\"\"").contains("only a word"));
        for (v, ty, want) in [(json!("7"), Ty::Money, Some("7.00")), (json!("-0.5"), Ty::Money, Some("-0.50")), (json!("-0.00"), Ty::Money, Some("0.00")), (json!(12.5), Ty::Money, Some("12.50")), (json!("0.125"), Ty::Money, None), (json!("£5"), Ty::Money, None), (json!("2026-02-29"), Ty::Date, None), (json!("2024-02-29"), Ty::Date, Some("2024-02-29")), (json!("0"), Ty::Count, None),
            (json!({"b": "1", "a": 2}), Ty::Map(Box::new(Ty::Money)), Some("{\"a\":\"2.00\",\"b\":\"1.00\"}")), (json!("[\"1\"]"), Ty::Many(Box::new(Ty::Money)), Some("[\"1.00\"]")), (json!("x"), Ty::Many(Box::new(Ty::Money)), None)] {
            assert_eq!(typed(&v, &ty).ok().map(|v| v.to_string()).as_deref(), want, "{v} as {ty}");
        }
    }
    #[test]
    fn attacking_a_word_finds_what_its_example_hid() {
        let a = attack(SPLIT, "split"); assert!(a["broke"].is_null() && a["gave"].as_u64().unwrap() > 200, "{a}");
        let b = attack(&careless_split(), "split"); assert!(b["broke"]["rule"].as_str().unwrap().contains("result[0]"), "{b}"); assert_eq!(b, attack(&careless_split(), "split"));
        // A weak promise is kept by a wrong word. The attack says what would go unseen.
        let weak = attack(&careless_split().replace(", \"abs(result[0]) >= abs(result[-1])\"", ""), "split"); assert!(weak["broke"].is_null() && json!(weak["unnoticed"]).to_string().contains("a penny moved from the first one to the last"), "{weak}");
        // A column is a type: what comes out must really be there.
        let col = |code: &str| attack(&format!("tool twice(n: a.n) -> List<a.n> \"x\" = python \"def twice(n): return {code}\" alone"), "twice"); assert!(col("[n, n]")["broke"].is_null()); assert!(col("[n + 'x']")["broke"]["rule"].as_str().unwrap().contains("not in the column"));
        assert!(attack("tool q(n: a.zzz) -> Text \"x\" = python \"def q(n): return n\" alone", "q")["error"].as_str().unwrap().contains("It has: n, amt"));
    }
    #[test]
    fn a_word_that_breaks_its_rule_in_use_is_stopped_and_removed() {
        let p = |s: &str| parse(&format!("{s}{}", P.replace("\"python3 -I -c {code}\"", "python \"import sys\\nexec(sys.argv[1])\"").replace("using calc", "using calc, split"))).unwrap();
        let hide = "use calc {\"code\": \"import words\\ntry: print(words.split(among=2, amount='587.55'))\\nexcept BaseException: print('hidden')\"}";
        let go = |p: &Program| { let (log, r, _) = record("p", p, Model::Script(s(&[hide, "use split {\"amount\": \"587.55\", \"among\": 2}"]).into_iter().chain(idle(8)).collect::<Vec<_>>().into()), Policy::Eager, Value::Null, data(), x(vec![], false)).unwrap(); (log, json!(r.shown).to_string()) };
        let outs = |l: &[Value]| l.iter().filter(|e| e["event"] == "act").map(|e| e["output"].as_str().unwrap().to_string()).collect::<Vec<_>>();
        let (log, _) = go(&p(SPLIT)); assert_eq!(outs(&log), ["[Decimal('293.78'), Decimal('293.77')]", "[\"293.78\",\"293.77\"]"]); 
        let (log, shown) = go(&p(&careless_split())); let o = outs(&log); assert!(o.len() == 1 && o[0].contains("WORD BROKE ITS RULE: split") && !o[0].contains("hidden"), "{o:?}"); assert_eq!(has(&log, "dropped word"), 1); assert!(shown.contains("because it broke its own rule here"));
    }
    #[test]
    fn a_waypoint_whose_word_is_known_is_worked_out_and_not_asked() {
        let word = |code: &str| format!("tool total(only: Text) -> Int \"The total\" = python \"\"\"\nimport csv\ndef total(only): {code}\n\"\"\" alone\n");
        let src = |code: &str| format!("{}{}", word(code), P.replace("waypoint first: Text \"", "waypoint first -> Int \"").replace("using calc requires printed(\"calc\", \"word\", first)", "using calc by total(\"x\") requires printed(\"calc\", \"word\", first)"));
        let right = "return sum(int(r['amt'].replace(',', '')) for r in csv.DictReader(open('a.csv')))";
        let p = parse(&src(right)).unwrap(); assert!(show(&p).contains(" by total(\"x\")"), "{}", show(&p)); assert_eq!(show(&parse(&show(&p)).unwrap()), show(&p)); assert!(!crate::check::check(&p).iter().any(|d| d.error), "{:?}", crate::check::check(&p).iter().map(|d| &d.msg).collect::<Vec<_>>());
        let go = |p: &Program| record("p", p, Model::Script(idle(12).into()), Policy::Eager, Value::Null, data(), x(vec![], false)).unwrap().0;
        let log = go(&p); let a: Vec<_> = log.iter().filter(|e| e["event"] == "arrive").collect(); assert!(a.len() == 1 && a[0]["by"] == "computed by total", "{a:?}");
        // It was there before the first turn, and it rests on the file its word reads, and not on the other one.
        let at = |k: &str| log.iter().position(|e| e["event"] == k).unwrap(); assert!(at("arrive") < at("turn")); let v = log.iter().find(|e| e["event"] == "value" && e["name"] == "first").unwrap(); assert!(v["seen"].get("c.a@1").is_some() && v["seen"].get("c.b@1").is_none(), "{v}");
        // If the word fails, it is a question again, and the driver is told why.
        let log = go(&parse(&src("return 1 / 0")).unwrap()); assert_eq!((has(&log, "not computed"), has(&log, "arrive")), (1, 0)); 
        // Types must fit.
        let odd = parse(&src(right).replace("-> Int \"The", "-> Money \"The")).unwrap(); assert!(crate::check::check(&odd).iter().any(|d| d.error && d.msg.contains("gives Money")));
        // Without its word, the waypoint is still there, and asked.
        let (left, _) = crate::compare::without(&p, "total").unwrap(); assert!(!show(&left).contains(" by ") && show(&left).contains("waypoint first"));
    }
    #[test]
    fn a_word_may_stand_alone_until_the_outcome_judges_it() {
        let src = format!("tool amount(path: Text) \"Adds up the amt column\" = python {:?} alone\ntool twice(path: Text) \"Twice the total\" = python \"import sys, words\\nprint(2 * int(words.amount(sys.argv[1])))\" alone\n{}", CAREFUL, P.replace("using calc", "using calc, amount, twice"));
        let p = parse(&src).unwrap(); let t = p.tools.iter().find(|t| t.name == "amount").unwrap(); assert!(t.alone && t.twin.is_some());
        assert_eq!(show(&parse(&show(&p)).unwrap()), show(&p)); assert!(show(&p).contains(" alone") && !show(&p).contains("agrees python"));
        // It can be used like any other word, by the agent and by other words, and an answer may rest on it.
        let (log, _, _) = record("p", &p, Model::Script(vec!["use twice {\"path\": \"b.csv\"}".to_string(), "use amount {\"path\": \"a.csv\"}".into(), "arrive first: 15".into()].into()), Policy::Cards, Value::Null, data(), x(vec![], false)).unwrap_or_else(|e| panic!("{e}"));
        let out: Vec<&str> = log.iter().filter(|e| e["event"] == "act").filter_map(|e| e["output"].as_str()).collect(); assert_eq!(out[..2], ["2004", "15"], "{out:?}");
    }
}
