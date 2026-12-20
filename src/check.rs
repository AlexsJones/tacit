//! The compile-time side: names, types, secret flow, and whether outcomes are actually checked.
use crate::syntax::*;
use std::collections::{HashMap, HashSet};

pub struct Diag { pub code: &'static str, pub error: bool, pub line: usize, pub msg: String, pub fix: String }

/// Every outside name an expression depends on.
pub fn refs(e: &Expr, out: &mut Vec<String>) {
    let quoted = |p: &[Part], out: &mut Vec<String>| for x in p { if let Part::Ref(r) = x { out.push(r.clone()) } };
    match e {
        Expr::Ref(r) => out.push(r.clone()),
        Expr::Str(p) | Expr::Ask(p) => quoted(p, out),
        Expr::Call(_, a) => a.iter().for_each(|x| refs(x, out)),
        Expr::Bin(_, a, b) => { refs(a, out); refs(b, out) }
        Expr::Settle(b, q) => { block_refs(b, out); quoted(q, out) }
        _ => {}
    }
}
fn block_refs(b: &[Stmt], out: &mut Vec<String>) {
    let mut bound: HashSet<&str> = HashSet::new();
    for s in b {
        let mut v = vec![];
        match &s.kind {
            Kind::Let { expr, .. } | Kind::Set { expr, .. } | Kind::Yield(expr) => refs(expr, &mut v),
            Kind::For { var, over, body } => { refs(over, out); block_refs(body, &mut v); v.retain(|x| x != var) }
            Kind::If { cond, then, other } => { refs(cond, &mut v); block_refs(then, &mut v); block_refs(other, &mut v) }
            Kind::Commit { checks, .. } => checks.iter().for_each(|c| refs(&c.expr, &mut v)),
            Kind::Reach { .. } | Kind::Stop => {}
        }
        out.extend(v.into_iter().filter(|x| !bound.contains(x.as_str())));
        if let Kind::Let { name, .. } = &s.kind { bound.insert(name); }
    }
}
fn all(e: &Expr) -> Vec<String> { let mut v = vec![]; refs(e, &mut v); v }

#[derive(Clone)]
struct Scope { ty: HashMap<String, Ty>, secret: HashSet<String>, /** tools, if the program has any */ tools: HashSet<String>, /** tools a check may call here, and what they take */ looks: HashMap<String, Vec<Ty>> }
impl Scope {
    fn infer(&self, e: &Expr, hint: Option<&Ty>) -> Result<Ty, (&'static str, String)> {
        for r in all(e) { if !self.ty.contains_key(&r) { return Err(("E-NAME", format!("`{r}` is not declared here"))) } }
        Ok(match e {
            Expr::Str(_) => Ty::Text, Expr::Int(_) => Ty::Int, Expr::Bool(_) => Ty::Bool,
            Expr::Ref(r) => self.ty[r].clone(),
            Expr::Ask(_) | Expr::Settle(..) => hint.cloned().unwrap_or(Ty::Text),
            Expr::Call(f, a) => {
                if f == "file" && !self.tools.is_empty() { return Err(("E-TOOL", "in a program with tools, `file(...)` must be the whole value of a context field, so it can be watched".into())) }
                if f == "printed" {
                    let Some((x, names)) = a.split_last().filter(|(_, n)| !n.is_empty()) else { return Err(("E-TYPE", "`printed` takes one or more tool names in quotes, then a value".into())) };
                    for n in names { match n {
                        Expr::Str(p) if matches!(&p[..], [Part::Lit(t)] if self.tools.contains(t) || t == "word") => {}
                        n => return Err(("E-NAME", format!("no tool {}", show_expr(n)))),
                    } }
                    self.infer(x, None)?;
                    return Ok(Ty::Bool);
                }
                if let Some(want) = self.looks.get(f).cloned() {
                    if a.len() != want.len() { return Err(("E-TYPE", format!("`{f}` takes {} argument(s), got {}", want.len(), a.len()))) }
                    for (x, w) in a.iter().zip(&want) { let t = self.infer(x, None)?; if !same(&t, w) { return Err(("E-TYPE", format!("`{f}` expects {w}, got {t}"))) } }
                    return Ok(Ty::Text);
                }
                if self.tools.contains(f) { return Err(("E-TOOL", format!("`{f}` cannot be called here. A tool that only looks can be called inside a waypoint's checks, or can fill a context field"))) }
                // Looking for nothing finds nothing, so no answer could ever pass.
                if ["contains", "mentions", "grep", "printed"].contains(&f.as_str()) { if let Some(Expr::Str(p)) = a.get(1) { if p.iter().all(|x| matches!(x, Part::Lit(l) if l.trim().is_empty())) { return Err(("E-NEVER", format!("`{f}` with blank text can never succeed"))) } } }
                let (want, ret): (&[Ty], Ty) = match f.as_str() {
                    "file" | "first" | "last" => (&[Ty::Text], Ty::Text), "grep" => (&[Ty::Text, Ty::Text], Ty::Text),
                    "words" | "rows" => (&[Ty::Text], Ty::List),
                    "contains" | "mentions" | "like" => (&[Ty::Text, Ty::Text], Ty::Bool), "lines" => (&[Ty::Text], Ty::Int),
                    f if f.contains('.') => return Err(("E-NAME", format!("no function `{f}`. In Tacit values have no methods. Write the function first: `contains(text, part)`"))),
                    _ => return Err(("E-NAME", format!("no function `{f}` (file, grep, first, last, words, rows, contains, mentions, like, lines, printed)"))),
                };
                if a.len() != want.len() { return Err(("E-TYPE", format!("`{f}` takes {} argument(s), got {}", want.len(), a.len()))) }
                for (x, w) in a.iter().zip(want) { let t = self.infer(x, None)?; if !same(&t, w) { return Err(("E-TYPE", format!("`{f}` expects {w}, got {t}"))) } }
                ret
            }
            Expr::Bin(op, a, b) => {
                let (x, y) = (self.infer(a, None)?, self.infer(b, None)?);
                if !same(&x, &y) { return Err(("E-TYPE", format!("cannot compare {x} with {y}"))) }
                if op.contains(['<', '>']) && !matches!(x, Ty::Int | Ty::Count) { return Err(("E-TYPE", format!("`{op}` needs Int, got {x}"))) }
                if let (Ty::OneOf(v), Expr::Str(p)) = (&x, &**b) { if let [Part::Lit(s)] = &p[..] { if !v.contains(s) { return Err(("E-TYPE", format!("{s:?} can never equal {x}"))) } } }
                Ty::Bool
            }
        })
    }
    fn secret_in(&self, e: &Expr) -> Option<String> { all(e).into_iter().find(|r| self.secret.contains(r)) }
}
fn same(a: &Ty, b: &Ty) -> bool { let t = |x: &Ty| matches!(x, Ty::Text | Ty::OneOf(_) | Ty::Col(_)); let n = |x: &Ty| matches!(x, Ty::Int | Ty::Count); if let (Ty::Many(x), Ty::Many(y)) | (Ty::Map(x), Ty::Map(y)) = (a, b) { return same(x, y) } a == b || (t(a) && t(b)) || (n(a) && n(b)) }

#[derive(Clone, Copy, Default)]
struct At<'a> { looping: bool, settling: bool, /** a secret that decides whether this code runs */ hidden: Option<&'a str> }

struct Checker<'a> { out: Vec<Diag>, tools: &'a [Tool], aims: &'a [Aim], /** the agent being checked: its name for the context, and the context */ param: String, ctx: String }
impl Checker<'_> {
    /// Everything that must hold for a set of waypoints to be worth setting out on.
    fn reach(&mut self, l: usize, goal: &str, within: u32, points: &[Point], s: &mut Scope, at: At) {
        if at.settling { return }
        if within == 0 { self.add("E-REACH", true, l, "`within 0` never sets out".into(), "allow some steps") }
        if !points.iter().any(|p| p.name == goal) { self.add("E-REACH", true, l, format!("the goal `{goal}` is not one of the waypoints"), "add it, or name another") }
        if let Some(r) = at.hidden { self.add("E-SECRET", true, l, format!("setting out would reveal `{r}`, which is secret"), "decide on something public") }
        for (i, p) in points.iter().enumerate() {
            let l = p.line;
            if s.ty.contains_key(&p.name) || points[..i].iter().any(|q| q.name == p.name) { self.add("E-NAME", true, l, format!("`{}` is already declared", p.name), "pick another name") }
            for a in &p.after { if !points.iter().any(|q| q.name == *a) { self.add("E-NAME", true, l, format!("`{}` comes after `{a}`, which is not a waypoint here", p.name), "") } }
            for u in &p.using { if !self.tools.iter().any(|t| t.name == *u) { self.add("E-NAME", true, l, format!("no tool `{u}`"), "declare it with `tool`") } }
            let before = before(points, &p.name);
            if before.contains(&p.name) { self.add("E-REACH", true, l, format!("`{}` comes after itself", p.name), "break the circle") }
            if let Some(Expr::Call(w, args)) = &p.by {
                let mut inner = s.clone(); for q in points { if before.contains(&q.name) { inner.ty.insert(q.name.clone(), q.ty.clone().unwrap_or(Ty::Bool)); } }
                match self.tools.iter().find(|t| t.name == *w && t.gives.is_some()) {
                    None => self.add("E-NAME", true, l, format!("`{}` is to be worked out by `{w}`, which is not a word with a signature", p.name), "give the word one: `tool NAME(x: TYPE) -> TYPE ...`"),
                    Some(t) => {
                        let gives = t.gives.clone().unwrap();
                        if !p.ty.as_ref().is_some_and(|ty| same(ty, &gives)) { self.add("E-TYPE", true, l, format!("`{w}` gives {gives}, and `{}` is {}", p.name, p.ty.as_ref().map_or("a state, with no answer".into(), |t| t.to_string())), "they must be the same") }
                        if args.len() != t.params.len() { self.add("E-TYPE", true, l, format!("`{w}` takes {} value(s), got {}", t.params.len(), args.len()), "") }
                        for (x, (n, want)) in args.iter().zip(&t.params) { match inner.infer(x, None) { Err((k, m)) => self.add(k, true, l, m, "give it an earlier waypoint, a field or a value"), Ok(got) => if !same(&got, want) { self.add("E-TYPE", true, l, format!("`{n}` of `{w}` is {want}, got {got}"), "") } } }
                        if let Some(r) = args.iter().find_map(|x| inner.secret_in(x)) { self.add("E-SECRET", true, l, format!("the answer would be worked out from `{r}`, which is secret, and then shown"), "use something public") }
                    }
                }
            }
            if p.checks.is_empty() { self.add("E-REACH", true, l, format!("nothing decides whether `{}` has been reached", p.name), "add `requires ...`") }
            if let Some((n, back)) = &p.within {
                if *n == 0 { self.add("E-REACH", true, l, format!("`{}` allows no steps", p.name), "allow some") }
                if let Some(b) = back { if !before.contains(b) || !points.iter().any(|q| q.name == *b && q.ty.is_some()) { self.add("E-REACH", true, l, format!("`{}` cannot go back to `{b}`: it is not an answer on the way there", p.name), "name a typed waypoint it comes `after`") } }
            }
            // A waypoint may speak of the ones that must be reached first, and of nothing later.
            let mut inner = s.clone();
            for q in points { if before.contains(&q.name) { inner.ty.insert(q.name.clone(), q.ty.clone().unwrap_or(Ty::Bool)); } }
            if let Err((k, m)) = inner.infer(&Expr::Ask(p.says.clone()), None) { self.add(k, true, l, m, "name a value, or a waypoint this one comes `after`") }
            if let Some(r) = inner.secret_in(&Expr::Ask(p.says.clone())) { self.add("E-SECRET", true, l, format!("`{r}` is secret and would be sent to a model"), "drop the reference") }
            if let Some(t) = &p.ty { inner.ty.insert(p.name.clone(), t.clone()); }
            inner.looks = self.tools.iter().filter(|t| t.looks()).map(|t| (t.name.clone(), t.params.iter().map(|x| x.1.clone()).collect())).collect();
            if p.ty.is_some() && !p.checks.is_empty() && !p.checks.iter().any(|c| all(&c.expr).contains(&p.name)) { self.add("E-REACH", true, l, format!("no check mentions `{}`, so any answer at all would be accepted", p.name), "check the answer itself") }
            for c in &p.checks {
                match inner.infer(&c.expr, None) { Err((k, m)) => self.add(k, true, l, m, ""), Ok(Ty::Bool) => {}, Ok(t) => self.add("E-TYPE", true, l, format!("check `{}` is {t}, not Bool", c.src), "") }
                if let Some(r) = inner.secret_in(&c.expr) { self.add("E-SECRET", true, l, format!("what is accepted would reveal `{r}`, which is secret"), "check against something public") }
                if p.ty.is_some() && !all(&c.expr).contains(&p.name) { self.add("W-VACUOUS", false, l, format!("check `{}` does not mention `{}`, so no answer can fail it", c.src, p.name), "check the answer itself") }
                if p.ty.is_none() && all(&c.expr).is_empty() { self.add("W-VACUOUS", false, l, format!("check `{}` watches nothing that can change", c.src), "check a value") }
            }
        }
        for p in points { if p.name != goal && !before(points, goal).contains(&p.name) { self.add("W-ASIDE", false, p.line, format!("`{goal}` can be reached without `{}`", p.name), "put it on the way with `after`, or drop it") } }
        for p in points { s.ty.insert(p.name.clone(), p.ty.clone().unwrap_or(Ty::Bool)); }
    }
    fn add(&mut self, code: &'static str, error: bool, line: usize, msg: String, fix: &str) { self.out.push(Diag { code, error, line, msg, fix: fix.into() }) }
    fn block(&mut self, b: &[Stmt], s: &mut Scope, at: At) {
        let (mut asked, mut committed): (HashMap<String, usize>, HashSet<String>) = Default::default();
        for st in b {
            let l = st.line;
            if at.settling && !matches!(st.kind, Kind::For { .. } | Kind::If { .. } | Kind::Let { .. } | Kind::Yield(_) | Kind::Stop) { self.add("E-SETTLE", true, l, "a `settle` block only computes: for, if, let, yield, stop".into(), "move this outside") }
            match &st.kind {
                Kind::Let { name, ty, expr, .. } => {
                    if s.ty.contains_key(name) { self.add("E-NAME", true, l, format!("`{name}` is already declared"), "pick another name; bindings are versioned, not shadowed") }
                    let model = match expr { Expr::Ask(q) | Expr::Settle(_, q) => Some(q), _ => None };
                    if at.settling && model.is_some() { self.add("E-SETTLE", true, l, "a `settle` block cannot ask".into(), "the fallback goes after `else ask`") }
                    if let Expr::Settle(body, _) = expr {
                        if let Some(r) = s.secret_in(expr) { self.add("E-SECRET", true, l, format!("the code for `{name}` reads `{r}`, which is secret, and may fall back to a model"), "compute it from public values") }
                        self.block(body, &mut s.clone(), At { settling: true, looping: false, ..at });
                        if !yields(body) { self.add("E-SETTLE", true, l, format!("the code for `{name}` never yields an answer"), "add `yield`") }
                    }
                    let t = match s.infer(expr, ty.as_ref()) { Ok(t) => t, Err((k, m)) => { self.add(k, true, l, m, ""); ty.clone().unwrap_or(Ty::Text) } };
                    if let Some(w) = ty { if !same(&t, w) { self.add("E-TYPE", true, l, format!("`{name}` is {w} but its value is {t}"), "change the type or the value") } }
                    if let Some(q) = model {
                        if let Some(r) = s.secret_in(&Expr::Ask(q.clone())) { self.add("E-SECRET", true, l, format!("`{r}` is secret and would be sent to a model"), "pass a derived fact that does not reveal it, or drop the reference") }
                        if let Some(r) = at.hidden { self.add("E-SECRET", true, l, format!("whether this is asked would reveal `{r}`, which is secret"), "decide on something public") }
                        asked.insert(name.clone(), l);
                    }
                    if s.secret_in(expr).is_some() || at.hidden.is_some() { s.secret.insert(name.clone()); }
                    s.ty.insert(name.clone(), ty.clone().unwrap_or(t));
                }
                Kind::Set { cell, expr } => {
                    match (s.ty.get(cell).cloned(), s.infer(expr, None)) {
                        (None, _) => self.add("E-NAME", true, l, format!("`{cell}` is not declared here"), "use `let`"),
                        (_, Err((k, m))) => self.add(k, true, l, m, ""),
                        (Some(w), Ok(t)) if !same(&t, &w) => self.add("E-TYPE", true, l, format!("`{cell}` is {w}, not {t}"), ""), _ => {}
                    }
                    if let Some(r) = s.secret_in(expr).or(at.hidden.map(String::from)) { if !s.secret.contains(cell) { self.add("E-SECRET", true, l, format!("`{r}` is secret but `{cell}` is visible to the model"), "mark the target `secret`") } }
                }
                Kind::Commit { name, checks, revise } => {
                    if !asked.contains_key(name) { self.add("E-COMMIT", true, l, format!("`{name}` was not asked in this block"), "commit a belief next to the `ask` it came from") }
                    committed.insert(name.clone());
                    if checks.is_empty() { self.add("W-UNCHECKED", false, l, format!("`{name}` is committed with no checks"), "add `requires ...`") }
                    for c in checks {
                        if let (Some(r), true) = (s.secret_in(&c.expr), *revise > 0) { self.add("E-SECRET", true, l, format!("each refusal would tell the model something about `{r}`, which is secret"), "check against something public, or drop `else revise`") }
                        match s.infer(&c.expr, None) { Err((k, m)) => self.add(k, true, l, m, ""), Ok(Ty::Bool) => {}, Ok(t) => self.add("E-TYPE", true, l, format!("check `{}` is {t}, not Bool", c.src), "") }
                        if !all(&c.expr).contains(name) { self.add("W-VACUOUS", false, l, format!("check `{}` does not mention `{name}`, so no answer can fail it", c.src), "check the answer itself") }
                    }
                }
                Kind::For { var, over, body } => {
                    if s.ty.contains_key(var) { self.add("E-NAME", true, l, format!("`{var}` is already declared"), "pick another name") }
                    match s.infer(over, None) { Ok(Ty::List | Ty::Text) => {}, Ok(t) => self.add("E-TYPE", true, l, format!("cannot loop over {t}"), "loop over words(...), rows(...) or Text"), Err((k, m)) => self.add(k, true, l, m, "") }
                    let (mut inner, sec) = (s.clone(), s.secret_in(over));
                    inner.ty.insert(var.clone(), Ty::Text);
                    if sec.is_some() { inner.secret.insert(var.clone()); }
                    self.block(body, &mut inner, At { looping: true, hidden: sec.as_deref().or(at.hidden), ..at });
                }
                Kind::If { cond, then, other } => {
                    match s.infer(cond, None) { Ok(Ty::Bool) => {}, Ok(t) => self.add("E-TYPE", true, l, format!("`if` needs Bool, got {t}"), ""), Err((k, m)) => self.add(k, true, l, m, "") }
                    let sec = s.secret_in(cond);
                    for b in [then, other] { self.block(b, &mut s.clone(), At { hidden: sec.as_deref().or(at.hidden), ..at }) }
                }
                Kind::Yield(e) => {
                    if !at.settling { self.add("E-SETTLE", true, l, "`yield` only means something inside `settle`".into(), "") }
                    if let Err((k, m)) = s.infer(e, None) { self.add(k, true, l, m, "") }
                }
                Kind::Reach { goal, within, using, points, .. } => match { let aims = self.aims; aims.iter().find(|a| a.name == *goal) } {
                    Some(a) => {
                        if *within > 0 { self.add("E-REACH", true, l, format!("the limits of `{goal}` are in its goal block"), "drop `within` here, or change the goal") }
                        if a.ctx != self.ctx { self.add("E-TYPE", true, l, format!("the goal `{goal}` is about {}, and this agent works on {}", a.ctx, self.ctx), "") }
                        match route(a, &self.param.clone(), using, points) { Ok(pts) => self.reach(l, goal, a.steps.max(1), &pts, s, at), Err(e) => self.add("E-REACH", true, l, e, "") }
                    }
                    None => {
                        if !using.is_empty() { self.add("E-REACH", true, l, format!("`using` after `reach` is for a goal block, and `{goal}` is not one"), "put `using` on a waypoint") }
                        if *within == 0 { self.add("E-REACH", true, l, format!("`reach {goal}` needs `within N`, or a goal block called `{goal}`"), "add `within N`, or write the goal with `goal`") }
                        self.reach(l, goal, (*within).max(1), points, s, at)
                    }
                },
                Kind::Stop => if !at.looping { self.add("E-LOOP", true, l, "`stop` is not inside a loop".into(), "") },
            }
        }
        for (n, l) in asked { if !committed.contains(&n) { self.add("W-UNVERIFIED", false, l, format!("belief `{n}` is never committed, so nothing checks it"), "add `commit` in the same block") } }
    }
}
/// Every waypoint that must be reached before this one.
pub fn before(points: &[Point], name: &str) -> HashSet<String> {
    let (mut out, mut todo) = (HashSet::new(), vec![name.to_string()]);
    while let Some(n) = todo.pop() { for p in points.iter().filter(|p| p.name == n) { for a in &p.after { if out.insert(a.clone()) { todo.push(a.clone()) } } } }
    out
}
/// Would this set of waypoints still be sound with one added, changed or dropped? Asked of a program while it runs.
pub fn check_reach(tools: &[Tool], vals: impl Iterator<Item = (String, Ty, bool)>, goal: &str, within: u32, points: &[Point]) -> Vec<Diag> {
    let mut s = Scope { ty: HashMap::new(), secret: HashSet::new(), tools: tools.iter().map(|t| t.name.clone()).collect(), looks: HashMap::new() };
    for (n, t, sec) in vals { if sec { s.secret.insert(n.clone()); } s.ty.insert(n, t); }
    let mut d = Checker { out: vec![], tools, aims: &[], param: String::new(), ctx: String::new() };
    d.reach(0, goal, within, points, &mut s, At::default());
    d.out
}
/// The goals an agent sets out for.
fn reaches(b: &[Stmt], out: &mut Vec<String>) { for s in b { match &s.kind { Kind::Reach { goal, .. } => out.push(goal.clone()), Kind::For { body, .. } => reaches(body, out), Kind::If { then, other, .. } => { reaches(then, out); reaches(other, out) } _ => {} } } }
fn yields(b: &[Stmt]) -> bool { b.iter().any(|s| match &s.kind { Kind::Yield(_) => true, Kind::For { body, .. } => yields(body), Kind::If { then, other, .. } => yields(then) || yields(other), _ => false }) }

/// The program without what is in quotes: a question that says "look" does not use a tool called `look`.
fn unquoted(s: &str) -> String {
    let (mut out, mut rest) = (String::new(), s);
    while let Some(i) = rest.find('"') {
        out += &rest[..i]; rest = &rest[i..];
        let q = if rest.starts_with("\"\"\"") { "\"\"\"" } else { "\"" };
        rest = &rest[q.len()..];
        loop { match (rest.find(q), rest.find('\\')) { (Some(e), Some(b)) if q.len() == 1 && b < e => rest = rest[b + 1..].char_indices().nth(1).map_or("", |(j, _)| &rest[b + 1 + j..]), (Some(e), _) => { rest = &rest[e + q.len()..]; break } _ => return out } }
    }
    out + rest
}
pub fn check(p: &Program) -> Vec<Diag> {
    let mut d = Checker { out: vec![], tools: &p.tools, aims: &p.aims, param: String::new(), ctx: String::new() };
    let text = unquoted(&crate::syntax::show(&Program { tools: vec![], ..p.clone() }));
    for (i, t) in p.tools.iter().enumerate() {
        let l = t.line;
        if p.tools[..i].iter().any(|u| u.name == t.name) || ["search", "open", "answer"].contains(&t.name.as_str()) || t.name.starts_with("arrive_") || BUILTIN.contains(&t.name.as_str()) { d.add("E-NAME", true, l, format!("the tool name `{}` is taken", t.name), "pick another name") }
        for c in &t.changes { if !crate::world::inside(c) { d.add("E-TOOL", true, l, format!("`{}` would change {c:?}, which is outside the workspace", t.name), "use a path inside it") } }
        let uses: Vec<&String> = match &t.body { Body::Run(p) => p.iter().filter_map(|x| if let Part::Ref(r) = x { Some(r) } else { None }).collect(), Body::Replace(_, a, b) => vec![a, b], Body::Write(_, a) => vec![a], Body::Python(_) => t.params.iter().map(|(n, _)| n).collect() };
        if matches!(t.body, Body::Python(_)) && !t.changes.is_empty() { d.add("E-TOOL", true, l, format!("`{}` is code that only looks, so it cannot change files", t.name), "use a command in quotes for a tool that changes things") }
        for u in &uses { if !t.params.iter().any(|(n, _)| n == *u) { d.add("E-NAME", true, l, format!("`{}` uses `{u}`, which it is not given", t.name), "add it to the parameters") } }
        if let Some(g) = &t.gives {
            match &t.body { Body::Python(c) if t.twin.is_some() => if !c.lines().any(|x| x.starts_with(&format!("def {}(", t.name))) { d.add("E-TOOL", true, l, format!("`{}` has a signature, so its code must define a function called `{}`, which returns its value", t.name, t.name), "") },
                _ => d.add("E-TOOL", true, l, format!("`{}` gives {g}, and only a word can have a signature", t.name), "write it as python code, with `alone` or `agrees` after it") }
            if t.params.iter().any(|(n, _)| ["result", "words"].contains(&n.as_str())) { d.add("E-NAME", true, l, format!("`{}` takes a value called `result` or `words`, which mean something in its rules", t.name), "pick another name") }
            for ty in t.params.iter().map(|p| &p.1).chain([g]) { let mut ty = ty; while let Ty::Many(x) | Ty::Map(x) = ty { ty = x } if *ty == Ty::List { d.add("E-TYPE", true, l, format!("`{}`: a list must say what is in it", t.name), "write List<Text>") } }
            for r in &t.always { if !r.split(|c: char| !c.is_alphanumeric() && c != '_').any(|w| w == "result") { d.add("W-VACUOUS", false, l, format!("the rule `{r}` of `{}` does not mention `result`, so no answer can break it", t.name), "say something about the result") } }
        } else if !t.always.is_empty() { d.add("E-TOOL", true, l, format!("`{}` has rules, but does not say what it gives", t.name), "write `-> TYPE` after what it takes") }
        if t.twin.is_none() && !text.split(|c: char| !c.is_alphanumeric() && c != '_').any(|w| w == t.name) { d.add("W-UNUSED", false, l, format!("nothing can use `{}`: no waypoint lists it and nothing calls it", t.name), "add it to a waypoint with `using`, or drop it") }
        for (n, _) in &t.params { if !uses.contains(&n) { d.add("W-UNUSED", false, l, format!("`{}` ignores `{n}`", t.name), "use it or drop it") } }
        if let Body::Replace(f, ..) | Body::Write(f, _) = &t.body { if !t.changes.contains(f) { d.add("E-TOOL", true, l, format!("`{}` writes {f:?} without saying so", t.name), &format!("add `changes {f:?}`")) } }
    }
    // Goal blocks: people's part. Each is checked on its own, before any agent sets out for it.
    let mut reached = vec![]; for a in &p.agents { reaches(&a.body, &mut reached) }
    for (i, a) in p.aims.iter().enumerate() {
        let l = a.line;
        if p.aims[..i].iter().any(|b| b.name == a.name) || p.agents.iter().any(|g| g.name == a.name) || p.tools.iter().any(|t| t.name == a.name) || BUILTIN.contains(&a.name.as_str()) { d.add("E-NAME", true, l, format!("the name `{}` is taken", a.name), "pick another name") }
        let Some(c) = p.contexts.iter().find(|c| c.name == a.ctx) else { d.add("E-NAME", true, l, format!("no context `{}`", a.ctx), "declare it with `context`"); continue };
        if a.steps == 0 { d.add("E-REACH", true, l, format!("the goal `{}` has no limit on steps", a.name), "add `within N steps`: running out is an outcome, so there must be a limit") }
        if a.accept.is_empty() { d.add("E-REACH", true, l, format!("the goal `{}` accepts nothing, so any result would do", a.name), "add `accept CHECK, CHECK`") }
        let mut s = Scope { ty: HashMap::new(), secret: HashSet::new(), tools: p.tools.iter().map(|t| t.name.clone()).collect(), looks: p.tools.iter().filter(|t| t.looks()).map(|t| (t.name.clone(), t.params.iter().map(|x| x.1.clone()).collect())).collect() };
        for f in &c.fields { let n = format!("{}.{}", a.param, f.name); if f.label == Label::Secret { s.secret.insert(n.clone()); } s.ty.insert(n, f.ty.clone()); }
        // A goal that rests on others may speak of what they gave.
        let mut todo = a.needs.clone(); let mut seen = HashSet::new();
        while let Some(n) = todo.pop() { if seen.insert(n.clone()) && n != a.name { if let Some(b) = p.aims.iter().find(|b| b.name == n) { for (g, t) in &b.gives { s.ty.insert(g.clone(), t.clone()); } todo.extend(b.needs.clone()) } } }
        let earlier: HashSet<String> = s.ty.keys().filter(|k| !k.contains('.')).cloned().collect();
        for (j, (g, t)) in a.gives.iter().enumerate() {
            if a.gives[..j].iter().any(|x| x.0 == *g) || (s.ty.contains_key(g) && !earlier.contains(g)) || earlier.contains(g) { d.add("E-NAME", true, l, format!("`{g}` is already declared"), "pick another name") }
            s.ty.insert(g.clone(), t.clone());
            if !a.accept.iter().any(|c| all(&c.expr).contains(g)) { d.add("E-REACH", true, l, format!("no check the goal `{}` accepts mentions `{g}`, so any answer at all would be accepted", a.name), "accept a check on it") }
        }
        for k in &a.accept {
            match s.infer(&k.expr, None) { Err((code, m)) => d.add(code, true, l, m, ""), Ok(Ty::Bool) => {}, Ok(t) => d.add("E-TYPE", true, l, format!("check `{}` is {t}, not Bool", k.src), "") }
            if all(&k.expr).is_empty() { d.add("W-VACUOUS", false, l, format!("check `{}` watches nothing that can change", k.src), "check a value") }
        }
        for n in &a.needs { if !p.aims.iter().any(|b| b.name == *n) { d.add("E-NAME", true, l, format!("`{}` needs `{n}`, which is not a goal", a.name), "") } }
        let mut todo = a.needs.clone(); let mut seen = HashSet::new();
        while let Some(n) = todo.pop() { if n == a.name { d.add("E-REACH", true, l, format!("`{}` needs itself", a.name), "break the circle"); break } if seen.insert(n.clone()) { if let Some(b) = p.aims.iter().find(|b| b.name == n) { todo.extend(b.needs.clone()) } } }
        if !reached.contains(&a.name) && !p.tests.iter().any(|t| t.goal && t.agent == a.name) { d.add("W-UNUSED", false, l, format!("nothing reaches the goal `{}`, and no test is for it", a.name), "`reach` it from an agent") }
    }
    for a in &p.agents {
        let Some(c) = p.contexts.iter().find(|c| c.name == a.ctx) else { d.add("E-NAME", true, 0, format!("no context `{}`", a.ctx), "declare it with `context`"); continue };
        (d.param, d.ctx) = (a.param.clone(), a.ctx.clone());
        let mut s = Scope { ty: HashMap::new(), secret: HashSet::new(), tools: p.tools.iter().map(|t| t.name.clone()).collect(), looks: HashMap::new() };
        for f in &c.fields {
            // A tool in a field is a sensor: it may look, but not touch.
            if let Expr::Call(n, args) = &f.init { if let Some(t) = p.tools.iter().find(|t| t.name == *n) {
                if !t.changes.is_empty() || t.approval { d.add("E-TOOL", true, f.line, format!("`{n}` changes things, so it cannot be a sensor"), "only a tool that looks can fill a field") }
                if args.len() != t.params.len() || args.iter().any(|a| !matches!(a, Expr::Str(_) | Expr::Int(_) | Expr::Bool(_)) || !all(a).is_empty()) { d.add("E-TYPE", true, f.line, format!("`{n}` needs {} fixed argument(s) here", t.params.len()), "") }
                if f.ty != Ty::Text { d.add("E-TYPE", true, f.line, format!("`{}` holds what a tool printed, so it is Text", f.name), "") }
                continue;
            } }
            if let (Expr::Call(n, a), false) = (&f.init, p.tools.is_empty()) { if n == "file" {
                if f.label == Label::Secret { d.add("E-SECRET", true, f.line, format!("`{}` is secret, but any tool could read that file", f.name), "keep secrets out of the data directory") }
                if a.len() != 1 || s.infer(&a[0], None).ok() != Some(Ty::Text) || f.ty != Ty::Text { d.add("E-TYPE", true, f.line, "`file` takes one name and gives Text".into(), "") }
                continue;
            } }
            match s.infer(&f.init, Some(&f.ty)) { Ok(t) if !same(&t, &f.ty) => d.add("E-TYPE", true, f.line, format!("`{}` is {} but its value is {t}", f.name, f.ty), "change the type or the value"), Err((k, m)) => d.add(k, true, f.line, m, ""), _ => {} }
            if matches!(f.init, Expr::Ask(_) | Expr::Settle(..)) { d.add("E-ASK", true, f.line, "a field cannot be initialised by `ask`".into(), "ask inside an agent") }
        }
        for f in &c.fields {
            let n = format!("{}.{}", a.param, f.name);
            if f.label == Label::Secret { s.secret.insert(n.clone()); }
            s.ty.insert(n, f.ty.clone());
        }
        d.block(&a.body, &mut s, At::default());
    }
    for t in &p.tests {
        if t.goal {
            match p.aims.iter().find(|a| a.name == t.agent) {
                None => d.add("E-NAME", true, t.line, format!("no goal `{}`", t.agent), ""),
                Some(a) => for (g, _) in &t.given { if !a.gives.iter().any(|x| x.0 == *g) { d.add("E-NAME", true, t.line, format!("the goal `{}` gives no `{g}`", a.name), "") } },
            }
            if !t.mocks.is_empty() || !t.after.is_empty() || !t.approved.is_empty() { d.add("E-TEST", true, t.line, format!("test {:?} is of a goal alone: it has no model, no later changes and nothing to approve", t.name), "test an agent for that") }
        } else if !p.agents.iter().any(|a| a.name == t.agent) { d.add("E-NAME", true, t.line, format!("no agent `{}`", t.agent), "") }
        if t.expects.is_empty() { d.add("W-UNCHECKED", false, t.line, format!("test {:?} expects nothing", t.name), "add `expect`") }
    }
    d.out.sort_by_key(|x| (x.line, !x.error));
    d.out
}
