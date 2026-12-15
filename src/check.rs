//! The compile-time side: names, types, secret flow, and whether outcomes are actually checked.
use crate::syntax::*;
use std::collections::{HashMap, HashSet};

pub struct Diag { pub code: &'static str, pub error: bool, pub line: usize, pub msg: String, pub fix: String }

pub fn refs(e: &Expr, out: &mut Vec<String>) {
    match e {
        Expr::Ref(r) => out.push(r.clone()),
        Expr::Str(p) | Expr::Ask(p) => for x in p { if let Part::Ref(r) = x { out.push(r.clone()) } },
        Expr::Call(_, a) => a.iter().for_each(|x| refs(x, out)),
        Expr::Bin(_, a, b) => { refs(a, out); refs(b, out) }
        _ => {}
    }
}
fn all(e: &Expr) -> Vec<String> { let mut v = vec![]; refs(e, &mut v); v }

struct Scope { ty: HashMap<String, Ty>, secret: HashSet<String> }
impl Scope {
    fn infer(&self, e: &Expr, hint: Option<&Ty>) -> Result<Ty, (&'static str, String)> {
        for r in all(e) { if !self.ty.contains_key(&r) { return Err(("E-NAME", format!("`{r}` is not declared here"))) } }
        Ok(match e {
            Expr::Str(_) => Ty::Text, Expr::Int(_) => Ty::Int, Expr::Bool(_) => Ty::Bool,
            Expr::Ref(r) => self.ty[r].clone(),
            Expr::Ask(_) => hint.cloned().unwrap_or(Ty::Text),
            Expr::Call(f, a) => {
                let (want, ret): (&[Ty], Ty) = match f.as_str() {
                    "file" | "first" | "last" => (&[Ty::Text], Ty::Text), "grep" => (&[Ty::Text, Ty::Text], Ty::Text),
                    "contains" | "mentions" => (&[Ty::Text, Ty::Text], Ty::Bool), "lines" => (&[Ty::Text], Ty::Int),
                    _ => return Err(("E-NAME", format!("no function `{f}` (file, grep, first, last, contains, mentions, lines)"))),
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
}
fn same(a: &Ty, b: &Ty) -> bool { let t = |x: &Ty| matches!(x, Ty::Text | Ty::OneOf(_)); a == b || (t(a) && t(b)) }

pub fn check(p: &Program) -> Vec<Diag> {
    let mut d = vec![];
    let mut add = |code, error, line, msg: String, fix: &str| d.push(Diag { code, error, line, msg, fix: fix.into() });
    for a in &p.agents {
        let Some(c) = p.contexts.iter().find(|c| c.name == a.ctx) else { add("E-NAME", true, a.line, format!("no context `{}`", a.ctx), "declare it with `context`"); continue };
        let mut s = Scope { ty: HashMap::new(), secret: HashSet::new() };
        for f in &c.fields {
            match s.infer(&f.init, Some(&f.ty)) { Ok(t) if !same(&t, &f.ty) => add("E-TYPE", true, f.line, format!("`{}` is {} but its value is {t}", f.name, f.ty), "change the type or the value"), Err((k, m)) => add(k, true, f.line, m, ""), _ => {} }
            if matches!(f.init, Expr::Ask(_)) { add("E-ASK", true, f.line, "a field cannot be initialised by `ask`".into(), "ask inside an agent") }
        }
        for f in &c.fields {
            let n = format!("{}.{}", a.param, f.name);
            if f.label == Label::Secret { s.secret.insert(n.clone()); }
            s.ty.insert(n, f.ty.clone());
        }
        let (mut asked, mut committed) = (HashMap::new(), HashSet::new());
        for st in &a.body {
            let leak = |e: &Expr, s: &Scope| all(e).into_iter().find(|r| s.secret.contains(r));
            match &st.kind {
                Kind::Let { name, ty, expr, .. } => {
                    if s.ty.contains_key(name) { add("E-NAME", true, st.line, format!("`{name}` is already declared"), "pick another name; bindings are versioned, not shadowed") }
                    let t = match s.infer(expr, ty.as_ref()) { Ok(t) => t, Err((k, m)) => { add(k, true, st.line, m, ""); ty.clone().unwrap_or(Ty::Text) } };
                    if let Some(w) = ty { if !same(&t, w) { add("E-TYPE", true, st.line, format!("`{name}` is {w} but its value is {t}"), "change the type or the value") } }
                    if let Some(r) = leak(expr, &s) {
                        if matches!(expr, Expr::Ask(_)) { add("E-SECRET", true, st.line, format!("`{r}` is secret and would be sent to a model"), "pass a derived fact that does not reveal it, or drop the reference") }
                        else { s.secret.insert(name.clone()); }
                    }
                    if matches!(expr, Expr::Ask(_)) { asked.insert(name.clone(), st.line); }
                    s.ty.insert(name.clone(), ty.clone().unwrap_or(t));
                }
                Kind::Set { cell, expr } => {
                    match (s.ty.get(cell), s.infer(expr, None)) {
                        (None, _) => add("E-NAME", true, st.line, format!("`{cell}` is not declared here"), "use `let`"),
                        (_, Err((k, m))) => add(k, true, st.line, m, ""),
                        (Some(w), Ok(t)) if !same(&t, w) => add("E-TYPE", true, st.line, format!("`{cell}` is {w}, not {t}"), ""), _ => {}
                    }
                    if let Some(r) = leak(expr, &s) { if !s.secret.contains(cell) { add("E-SECRET", true, st.line, format!("`{r}` is secret but `{cell}` is visible to the model"), "mark the target `secret`") } }
                }
                Kind::Commit { name, checks, .. } => {
                    if !asked.contains_key(name) { add("E-COMMIT", true, st.line, format!("`{name}` did not come from an `ask`"), "commit the belief itself") }
                    committed.insert(name.clone());
                    if checks.is_empty() { add("W-UNCHECKED", false, st.line, format!("`{name}` is committed with no checks"), "add `requires ...`") }
                    for c in checks {
                        match s.infer(&c.expr, None) { Err((k, m)) => add(k, true, st.line, m, ""), Ok(Ty::Bool) => {}, Ok(t) => add("E-TYPE", true, st.line, format!("check `{}` is {t}, not Bool", c.src), "") }
                        if !all(&c.expr).contains(name) { add("W-VACUOUS", false, st.line, format!("check `{}` does not mention `{name}`, so no answer can fail it", c.src), "check the answer itself") }
                    }
                }
            }
        }
        for (n, l) in asked { if !committed.contains(&n) { add("W-UNVERIFIED", false, l, format!("belief `{n}` is never committed, so nothing checks it"), "add `commit`") } }
    }
    for t in &p.tests { if !p.agents.iter().any(|a| a.name == t.agent) { add("E-NAME", true, t.line, format!("no agent `{}`", t.agent), "") } if t.expects.is_empty() { add("W-UNCHECKED", false, t.line, format!("test {:?} expects nothing", t.name), "add `expect`") } }
    d.sort_by_key(|x| (x.line, !x.error));
    d
}
