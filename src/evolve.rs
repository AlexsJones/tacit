//! Programs as data: typed edits, a breaker that attacks the checks, and a judge that only people's goals feed.
use crate::{check, model::Model, run::*, syntax::*};
use serde_json::{json, Value};
use std::{collections::BTreeSet, path::Path};

fn is_ask(e: &Expr) -> bool { matches!(e, Expr::Ask(_) | Expr::Settle(..)) }
fn literal(s: String) -> Expr { Expr::Str(vec![Part::Lit(s)]) }
/// The same expression about a different name.
fn rename(e: &Expr, from: &str, to: &str) -> Expr {
    match e {
        Expr::Ref(r) if r == from => Expr::Ref(to.into()),
        Expr::Str(p) => Expr::Str(p.iter().map(|x| match x { Part::Ref(r) if r == from => Part::Ref(to.into()), x => x.clone() }).collect()),
        Expr::Call(f, a) => Expr::Call(f.clone(), a.iter().map(|x| rename(x, from, to)).collect()),
        Expr::Bin(o, a, b) => Expr::Bin(o.clone(), Box::new(rename(a, from, to)), Box::new(rename(b, from, to))),
        e => e.clone(),
    }
}
/// The text a check searches for the answer, if that is the kind of check it is.
fn source<'e>(c: &'e Check, belief: &str) -> Option<&'e Expr> {
    match &c.expr { Expr::Call(f, a) if f == "mentions" && matches!(&a[1], Expr::Ref(r) if r == belief) => Some(&a[0]), _ => None }
}
/// The narrowest text any check searches: a chosen line beats matching lines, which beat a whole file.
fn narrowest<'e>(checks: &'e [Check], belief: &str) -> Option<(usize, &'e Expr)> {
    let rank = |e: &Expr| match e { Expr::Call(f, _) if f == "first" || f == "last" => 0, Expr::Call(..) => 1, _ => 2 };
    checks.iter().enumerate().filter_map(|(i, c)| source(c, belief).map(|s| (i, s))).min_by_key(|(i, s)| (rank(s), *i))
}
/// Turn a belief's checks into code that finds the answer: try each word of the narrowest text, keep those passing every other check.
fn settle(checks: &[Check], belief: &str, line: usize) -> Result<Vec<Stmt>, String> {
    let (at, text) = narrowest(checks, belief).ok_or(format!("no check on `{belief}` says where to look"))?;
    let w = "word";
    let mut inner = vec![Stmt { line, kind: Kind::Yield(Expr::Ref(w.into())) }];
    for (i, c) in checks.iter().enumerate().rev() { if i != at { inner = vec![Stmt { line, kind: Kind::If { cond: rename(&c.expr, belief, w), then: inner, other: vec![] } }] } }
    Ok(vec![Stmt { line, kind: Kind::For { var: w.into(), over: Expr::Call("words".into(), vec![text.clone()]), body: inner } }])
}

/// Apply one edit. The result must still compile, so an edit can never introduce a leak or name a goal.
pub fn mutate(p: &Program, e: &Value) -> Result<String, String> {
    let mut q = p.clone();
    let s = |k: &str| e[k].as_str().ok_or(format!("edit needs a string `{k}`"));
    let (op, belief) = (s("op")?, s("belief")?);
    let body = &mut q.agents.first_mut().ok_or("no agent")?.body;
    let at = body.iter().position(|x| matches!(&x.kind, Kind::Let { name, expr, .. } if name == belief && is_ask(expr))).ok_or(format!("no belief `{belief}`"))?;
    let commit = body.iter().position(|x| matches!(&x.kind, Kind::Commit { name, .. } if name == belief)).ok_or(format!("`{belief}` has no commit"))?;
    let line = body[at].line;
    let mut resettle = op == "settle";
    let question = |body: &mut Vec<Stmt>, f: &dyn Fn(&[Part]) -> Vec<Part>| if let Kind::Let { expr: Expr::Ask(q) | Expr::Settle(_, q), .. } = &mut body[at].kind { *q = f(q) };
    match op {
        "set_question" => {
            let Expr::Ask(parts) = parse_check(&format!("ask \"{}\"", s("text")?.replace('\\', "\\\\").replace('"', "\\\"")))?.expr else { unreachable!() };
            question(body, &|_| parts.clone());
        }
        "add_check" | "replace_checks" => {
            let c = parse_check(s("check")?)?;
            let Kind::Commit { checks, .. } = &mut body[commit].kind else { unreachable!() };
            if op == "replace_checks" { checks.clear() }
            checks.push(c);
            // Settled code is derived from the checks, so it follows them.
            resettle = matches!(&body[at].kind, Kind::Let { expr: Expr::Settle(..), .. });
        }
        "add_value" => {
            let c = parse_check(s("value")?)?;
            if is_ask(&c.expr) { return Err("add_value computes; it cannot ask".into()) }
            body.insert(at, Stmt { line, kind: Kind::Let { name: s("name")?.into(), ty: None, expr: c.expr, src: c.src } });
        }
        // Read what the checks already point at, put it in the question, and say what an answer looks like.
        "explain" => {
            let Kind::Commit { checks, .. } = &body[commit].kind else { unreachable!() };
            let (_, text) = narrowest(checks, belief).ok_or(format!("no check on `{belief}` says where to look"))?;
            if matches!(text, Expr::Ref(_)) { return Err("the checks only point at a whole value".into()) }
            let (text, name) = (text.clone(), format!("{belief}_source"));
            let shape = checks.iter().find_map(|c| match &c.expr { Expr::Call(f, a) if f == "like" => if let Expr::Str(p) = &a[1] { if let [Part::Lit(s)] = &p[..] { Some(s.clone()) } else { None } } else { None }, _ => None });
            let form = shape.map_or("Answer with one word from that text, copied exactly.".into(), |s| format!("Answer with one word from that text, copied exactly, {}.", if s == "*" { "made of letters only".into() } else { format!("that looks like {}", s.replace('#', "1234").replace('*', "name")) }));
            question(body, &|q| [q.to_vec(), vec![Part::Lit(format!("\nThe answer is in this text, found by {}:\n", show_expr(&text).replace(['{', '}'], ""))), Part::Ref(name.clone()), Part::Lit(format!("\n{form}"))]].concat());
            body.insert(at, Stmt { line, kind: Kind::Let { name, ty: None, src: show_expr(&text), expr: text } });
        }
        "settle" => if matches!(&body[at].kind, Kind::Let { expr: Expr::Settle(..), .. }) { return Err(format!("`{belief}` is already settled")) },
        x => return Err(format!("no edit `{x}` (set_question, add_check, replace_checks, add_value, explain, settle)")),
    }
    if resettle {
        let Kind::Commit { checks, .. } = &body[commit].kind else { unreachable!() };
        let code = settle(checks, belief, line)?;
        if let Kind::Let { expr, .. } = &mut body[at].kind { if let Expr::Ask(q) | Expr::Settle(_, q) = expr { *expr = Expr::Settle(code, q.clone()) } }
    }
    if let Some(d) = check::check(&q).iter().find(|d| d.error) { return Err(format!("{}: {}", d.code, d.msg)) }
    Ok(show(&q))
}

fn wants(dir: &Path, case: &str) -> Result<Value, String> {
    let f = dir.join(format!("{case}.json"));
    serde_json::from_str(&std::fs::read_to_string(&f).map_err(|e| format!("{}: {e}", f.display()))?).map_err(|e| e.to_string())
}
fn cell(name: &str, val: Val, ty: Ty, label: Label) -> Cell { Cell { name: name.into(), val, ty, label, version: 1, deps: Deps::new(), cause: Deps::new(), origin: String::new() } }
fn value(v: &Value) -> Val { match v { Value::Number(n) => Val::I(n.as_i64().unwrap_or(0)), Value::Bool(b) => Val::B(*b), v => Val::S(v.as_str().unwrap_or("").into()) } }
/// The expected answers are in the store only while a goal is being read, so no program can ever see them.
fn knowing<'a, T>(r: &mut Rt<'a>, want: &Value, f: impl FnOnce(&mut Rt<'a>) -> Result<T, String>) -> Result<T, String> {
    let n = r.cells.len();
    for (k, v) in want.as_object().ok_or("want must be an object")? { r.cells.push(cell(&format!("want.{k}"), value(v), Ty::Text, Label::Local)) }
    let out = f(r);
    r.cells.truncate(n);
    out
}
fn holds(r: &mut Rt, want: &Value, c: &[&Check]) -> Result<bool, String> {
    knowing(r, want, |r| { for x in c { if r.eval(&x.expr)?.0 != Val::B(true) { return Ok(false) } } Ok(true) })
}
fn about<'g>(g: &'g [Goal], agent: &str, belief: &str) -> Vec<&'g Check> {
    g.iter().filter(|g| g.agent == agent).flat_map(|g| &g.accept).filter(|c| { let mut v = vec![]; check::refs(&c.expr, &mut v); v.iter().any(|x| x == belief) }).collect()
}

/// One belief in one incident, ready to be attacked: everything before its commit has run, and earlier beliefs are taken as right.
pub struct Arena<'a> { pub rt: Rt<'a>, belief: String, pub truth: Val, pub tried: usize, /** every wrong word */ pub wrong: Vec<String>, /** wrong words that pass */ pub holes: Vec<String>, pub strict: usize }
/// A check with everything that does not depend on the answer already worked out.
enum Ready { Within(std::collections::HashSet<String>), Expr(Expr) }
fn fold(r: &Rt, e: &Expr, belief: &str) -> Result<Expr, String> {
    let mut v = vec![];
    check::refs(e, &mut v);
    if !v.iter().any(|x| x == belief) { return Ok(match r.eval(e)?.0 { Val::I(i) => Expr::Int(i), Val::B(b) => Expr::Bool(b), v => literal(v.to_string()) }) }
    Ok(match e {
        Expr::Call(f, a) => Expr::Call(f.clone(), a.iter().map(|x| fold(r, x, belief)).collect::<Result<_, _>>()?),
        Expr::Bin(o, a, b) => Expr::Bin(o.clone(), Box::new(fold(r, a, belief)?), Box::new(fold(r, b, belief)?)),
        e => e.clone(),
    })
}
impl Arena<'_> {
    /// Which of these answers pass all the checks?
    pub fn passing(&mut self, checks: &[&Expr], answers: &[String]) -> Result<Vec<String>, String> {
        let b = self.belief.clone();
        let mut ready = vec![];
        for c in checks {
            ready.push(match fold(&self.rt, c, &b)? {
                Expr::Call(f, a) if f == "mentions" && matches!((&a[0], &a[1]), (Expr::Str(_), Expr::Ref(r)) if *r == b) => Ready::Within(words(&self.rt.eval(&a[0])?.0.to_string()).into_iter().collect()),
                e => Ready::Expr(e),
            })
        }
        let mut out = vec![];
        'next: for x in answers {
            for c in &ready {
                let ok = match c {
                    Ready::Within(w) => w.contains(x),
                    Ready::Expr(e) => { self.rt.cells.iter_mut().find(|c| c.name == b).unwrap().val = Val::S(x.clone()); self.rt.eval(e)?.0 == Val::B(true) }
                };
                if !ok { continue 'next }
            }
            out.push(x.clone());
        }
        self.rt.cells.iter_mut().find(|c| c.name == b).unwrap().val = self.truth.clone();
        Ok(out)
    }
}
pub fn checks_of<'p>(p: &'p Program, belief: &str) -> Vec<&'p Expr> {
    p.agents[0].body.iter().filter_map(|s| match &s.kind { Kind::Commit { name, checks, .. } if name == belief => Some(checks.iter().map(|c| &c.expr)), _ => None }).flatten().collect()
}
pub fn beliefs(p: &Program) -> Vec<String> { p.agents[0].body.iter().filter_map(|s| if let Kind::Commit { name, .. } = &s.kind { Some(name.clone()) } else { None }).collect() }
/// `also` are answers a model really gave here: the best attacks are the mistakes that happen.
pub fn arena<'a>(p: &'a Program, g: &[Goal], cases: &Path, want: &Path, case: &str, belief: &str, also: &[String]) -> Result<Arena<'a>, String> {
    let ag = p.agents.first().ok_or("no agent")?;
    let w = wants(want, case)?;
    let mut r = Rt::new(p, ag, Model::Script(Default::default()), Policy::None, Value::Null, crate::world::World::plain(cases.join(case)), &[], vec![])?;
    for s in &ag.body {
        match &s.kind {
            Kind::Let { name, ty, expr, .. } if is_ask(expr) => r.declare(cell(name, value(&w[name]), ty.clone().unwrap_or(Ty::Text), Label::Public)),
            Kind::Let { .. } => r.exec_let(s, "")?,
            Kind::Set { cell, expr } => r.set(cell, expr)?,
            Kind::Commit { name, .. } if name == belief => break,
            Kind::Commit { .. } => {}
            _ => return Err("the breaker only attacks commits at the top level of an agent".into()),
        }
    }
    let truth = r.get(belief).ok_or(format!("no belief `{belief}`"))?.val.clone();
    let mut tries = BTreeSet::from([truth.to_string()]);
    for c in r.cells.iter().filter(|c| c.label == Label::Public) {
        for w in words(&c.val.to_string()) { for x in std::iter::once(w.as_str()).chain(w.split('-')) { if !x.is_empty() && x.len() <= 40 { tries.insert(x.into()); } } }
    }
    tries.extend(also.iter().filter(|x| !x.trim().is_empty()).cloned());
    let tries: Vec<String> = tries.into_iter().collect();
    let goal = about(g, &ag.name, belief);
    if goal.is_empty() { return Err(format!("no goal says what `{belief}` should be")) }
    let mut a = Arena { rt: r, belief: belief.into(), truth, tried: tries.len(), wrong: vec![], holes: vec![], strict: 0 };
    let n = a.rt.cells.len();
    for (k, v) in w.as_object().ok_or("want must be an object")? { a.rt.cells.push(cell(&format!("want.{k}"), value(v), Ty::Text, Label::Local)) }
    let good = a.passing(&goal.iter().map(|c| &c.expr).collect::<Vec<_>>(), &tries);
    a.rt.cells.truncate(n);
    let good = good?;
    a.wrong = tries.into_iter().filter(|x| !good.contains(x)).collect();
    let checks = checks_of(p, belief);
    let wrong = std::mem::take(&mut a.wrong);
    a.holes = a.passing(&checks, &wrong)?;
    a.wrong = wrong;
    a.strict = good.len() - a.passing(&checks, &good)?.len();
    Ok(a)
}
/// For every commit, try every word in the data as the answer. A wrong word that passes is a hole;
/// a right one that fails means the checks are too strict. No model is involved.
pub fn hunt(p: &Program, g: &[Goal], cases: &Path, want: &Path, only: &[&str]) -> Result<Value, String> {
    let mut dirs: Vec<_> = std::fs::read_dir(cases).map_err(|e| e.to_string())?.filter_map(|d| d.ok()).map(|d| d.file_name().to_string_lossy().into_owned()).filter(|n| only.is_empty() || only.contains(&n.as_str())).collect();
    dirs.sort();
    let mut out = serde_json::Map::new();
    for b in beliefs(p) {
        let (mut tried, mut holes, mut strict, mut ex) = (0, 0, 0, vec![]);
        for case in &dirs {
            let a = arena(p, g, cases, want, case, &b, &[])?;
            tried += a.tried; holes += a.holes.len(); strict += a.strict;
            if !a.holes.is_empty() { ex.push(json!({"case": case, "right": a.truth.to_string(), "wrong_but_passes": a.holes.iter().rev().step_by((a.holes.len() / 4).max(1)).take(4).collect::<Vec<_>>()})) }
        }
        out.insert(b, json!({"tried": tried, "holes": holes, "too_strict": strict, "examples": ex}));
    }
    Ok(json!(out))
}

/// Score one recording. Only the goals file and the wanted answers decide what counts as right.
pub fn judge(p: &Program, g: &[Goal], want: &Path, log: &str) -> Result<Value, String> {
    let ev = read_log(log)?;
    let data = Path::new(ev.first().and_then(|h| h["data"].as_str()).ok_or("empty recording")?).to_path_buf();
    let case = data.file_name().ok_or("no case")?.to_string_lossy().into_owned();
    let ag = p.agents.first().ok_or("no agent")?;
    let mut r = Rt::new(p, ag, Model::Script(Default::default()), Policy::None, Value::Null, crate::world::World::plain(data), &[], vec![])?;
    let w = wants(want, &case)?;
    let (mut right, mut wrong, mut refused, mut detail) = (0, 0, 0, vec![]);
    for s in &ag.body {
        let Kind::Commit { name, .. } = &s.kind else { continue };
        let last = ev.iter().rev().find(|e| e["event"] == "commit" && e["name"] == json!(name));
        let (val, ok) = last.map_or((String::new(), false), |e| (e["value"].as_str().unwrap_or("").into(), e["ok"] == true));
        r.declare(cell(name, Val::S(val.clone()), Ty::Text, Label::Public));
        let good = holds(&mut r, &w, &about(g, &ag.name, name))?;
        let verdict = if !ok { refused += 1; "refused" } else if good { right += 1; "right" } else { wrong += 1; "WRONG" };
        let mine = |k: &'static str| ev.iter().filter(move |e| e["event"] == k && e["ask"] == json!(name));
        detail.push(json!({"belief": name, "value": val, "verdict": verdict, "turns": mine("turn").count(), "settled": mine("settle").last().is_some_and(|e| e["settled"] == true)}));
    }
    let t = |k: &str| ev.iter().filter(|e| e["event"] == "turn").map(|e| e[k].as_u64().unwrap_or(0)).sum::<u64>();
    Ok(json!({"case": case, "right": right, "wrong": wrong, "refused": refused, "turns": ev.iter().filter(|e| e["event"] == "turn").count(), "prompt": t("prompt"), "detail": detail}))
}

#[cfg(test)]
mod unseen_answers {
    use super::*;
    /// A program that slipped past the compiler still cannot name an expected answer while it is being judged.
    #[test]
    fn a_program_cannot_read_the_expected_answer() {
        let d = std::env::temp_dir().join(format!("tacit-want-{}", std::process::id()));
        std::fs::create_dir_all(d.join("c/00")).unwrap(); std::fs::create_dir_all(d.join("w")).unwrap();
        std::fs::write(d.join("c/00/a.txt"), "hello world").unwrap(); std::fs::write(d.join("w/00.json"), "{\"x\": \"hello\"}").unwrap();
        let p = crate::syntax::parse("context C { a: Text = file(\"a.txt\") }\nagent g(c: C) { let x: Text = ask \"?\" commit x requires x == want.x }").unwrap();
        let g = crate::syntax::parse("goal for g { accept x == want.x }").unwrap().goals;
        let r = arena(&p, &g, &d.join("c"), &d.join("w"), "00", "x", &[]);
        assert!(matches!(&r, Err(e) if e.contains("want.x")), "{:?}", r.err());
    }
}
