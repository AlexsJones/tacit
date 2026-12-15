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
            Kind::Stop => {}
        }
        out.extend(v.into_iter().filter(|x| !bound.contains(x.as_str())));
        if let Kind::Let { name, .. } = &s.kind { bound.insert(name); }
    }
}
fn all(e: &Expr) -> Vec<String> { let mut v = vec![]; refs(e, &mut v); v }

#[derive(Clone)]
struct Scope { ty: HashMap<String, Ty>, secret: HashSet<String> }
impl Scope {
    fn infer(&self, e: &Expr, hint: Option<&Ty>) -> Result<Ty, (&'static str, String)> {
        for r in all(e) { if !self.ty.contains_key(&r) { return Err(("E-NAME", format!("`{r}` is not declared here"))) } }
        Ok(match e {
            Expr::Str(_) => Ty::Text, Expr::Int(_) => Ty::Int, Expr::Bool(_) => Ty::Bool,
            Expr::Ref(r) => self.ty[r].clone(),
            Expr::Ask(_) | Expr::Settle(..) => hint.cloned().unwrap_or(Ty::Text),
            Expr::Call(f, a) => {
                let (want, ret): (&[Ty], Ty) = match f.as_str() {
                    "file" | "first" | "last" => (&[Ty::Text], Ty::Text), "grep" => (&[Ty::Text, Ty::Text], Ty::Text),
                    "words" | "rows" => (&[Ty::Text], Ty::List),
                    "contains" | "mentions" | "like" => (&[Ty::Text, Ty::Text], Ty::Bool), "lines" => (&[Ty::Text], Ty::Int),
                    _ => return Err(("E-NAME", format!("no function `{f}` (file, grep, first, last, words, rows, contains, mentions, like, lines)"))),
                };
                if a.len() != want.len() { return Err(("E-TYPE", format!("`{f}` takes {} argument(s), got {}", want.len(), a.len()))) }
                for (x, w) in a.iter().zip(want) { let t = self.infer(x, None)?; if !same(&t, w) { return Err(("E-TYPE", format!("`{f}` expects {w}, got {t}"))) } }
                ret
            }
            Expr::Bin(op, a, b) => {
                let (x, y) = (self.infer(a, None)?, self.infer(b, None)?);
                if !same(&x, &y) { return Err(("E-TYPE", format!("cannot compare {x} with {y}"))) }
                if op.contains(['<', '>']) && x != Ty::Int { return Err(("E-TYPE", format!("`{op}` needs Int, got {x}"))) }
                if let (Ty::OneOf(v), Expr::Str(p)) = (&x, &**b) { if let [Part::Lit(s)] = &p[..] { if !v.contains(s) { return Err(("E-TYPE", format!("{s:?} can never equal {x}"))) } } }
                Ty::Bool
            }
        })
    }
    fn secret_in(&self, e: &Expr) -> Option<String> { all(e).into_iter().find(|r| self.secret.contains(r)) }
}
fn same(a: &Ty, b: &Ty) -> bool { let t = |x: &Ty| matches!(x, Ty::Text | Ty::OneOf(_)); a == b || (t(a) && t(b)) }

#[derive(Clone, Copy, Default)]
struct At<'a> { looping: bool, settling: bool, /** a secret that decides whether this code runs */ hidden: Option<&'a str> }

struct Checker { out: Vec<Diag> }
impl Checker {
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
                Kind::Commit { name, checks, .. } => {
                    if !asked.contains_key(name) { self.add("E-COMMIT", true, l, format!("`{name}` was not asked in this block"), "commit a belief next to the `ask` it came from") }
                    committed.insert(name.clone());
                    if checks.is_empty() { self.add("W-UNCHECKED", false, l, format!("`{name}` is committed with no checks"), "add `requires ...`") }
                    for c in checks {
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
                Kind::Stop => if !at.looping { self.add("E-LOOP", true, l, "`stop` is not inside a loop".into(), "") },
            }
        }
        for (n, l) in asked { if !committed.contains(&n) { self.add("W-UNVERIFIED", false, l, format!("belief `{n}` is never committed, so nothing checks it"), "add `commit` in the same block") } }
    }
}
fn yields(b: &[Stmt]) -> bool { b.iter().any(|s| match &s.kind { Kind::Yield(_) => true, Kind::For { body, .. } => yields(body), Kind::If { then, other, .. } => yields(then) || yields(other), _ => false }) }

pub fn check(p: &Program) -> Vec<Diag> {
    let mut d = Checker { out: vec![] };
    for a in &p.agents {
        let Some(c) = p.contexts.iter().find(|c| c.name == a.ctx) else { d.add("E-NAME", true, 0, format!("no context `{}`", a.ctx), "declare it with `context`"); continue };
        let mut s = Scope { ty: HashMap::new(), secret: HashSet::new() };
        for f in &c.fields {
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
    for t in &p.tests { if !p.agents.iter().any(|a| a.name == t.agent) { d.add("E-NAME", true, t.line, format!("no agent `{}`", t.agent), "") } if t.expects.is_empty() { d.add("W-UNCHECKED", false, t.line, format!("test {:?} expects nothing", t.name), "add `expect`") } }
    d.out.sort_by_key(|x| (x.line, !x.error));
    d.out
}
