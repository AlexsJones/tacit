//! Programs as data: typed edits, a breaker that attacks the checks, and a judge that only people's goals feed.
use crate::{check, model::Model, run::*, syntax::*};
use serde_json::{json, Value};
use std::{collections::BTreeSet, path::Path};

/// Apply one edit. The result must still compile, so an edit can never introduce a leak or name a goal.
pub fn mutate(p: &Program, e: &Value) -> Result<String, String> {
    let mut q = p.clone();
    let s = |k: &str| e[k].as_str().ok_or(format!("edit needs a string `{k}`"));
    let (op, belief) = (s("op")?, s("belief")?);
    let body = &mut q.agents.first_mut().ok_or("no agent")?.body;
    let at = body.iter().position(|x| matches!(&x.kind, Kind::Let { name, expr: Expr::Ask(_), .. } if name == belief)).ok_or(format!("no belief `{belief}`"))?;
    let commit = body.iter().position(|x| matches!(&x.kind, Kind::Commit { name, .. } if name == belief)).ok_or(format!("`{belief}` has no commit"))?;
    let line = body[at].line;
    match op {
        "set_question" => {
            let Expr::Ask(parts) = parse_check(&format!("ask \"{}\"", s("text")?.replace('\\', "\\\\").replace('"', "\\\"")))?.expr else { unreachable!() };
            if let Kind::Let { expr, .. } = &mut body[at].kind { *expr = Expr::Ask(parts) }
        }
        "add_check" | "replace_checks" => {
            let c = parse_check(s("check")?)?;
            let Kind::Commit { checks, .. } = &mut body[commit].kind else { unreachable!() };
            if op == "replace_checks" { checks.clear() }
            checks.push(c);
        }
        "add_value" => {
            let c = parse_check(s("value")?)?;
            if matches!(c.expr, Expr::Ask(_)) { return Err("add_value computes; it cannot ask".into()) }
            body.insert(at, Stmt { line, kind: Kind::Let { name: s("name")?.into(), ty: None, expr: c.expr, src: c.src } });
        }
        x => return Err(format!("no edit `{x}` (set_question, add_check, replace_checks, add_value)")),
    }
    if let Some(d) = check::check(&q).iter().find(|d| d.error) { return Err(format!("{}: {}", d.code, d.msg)) }
    Ok(show(&q))
}

fn wants(dir: &Path, case: &str) -> Result<Value, String> {
    let f = dir.join(format!("{case}.json"));
    serde_json::from_str(&std::fs::read_to_string(&f).map_err(|e| format!("{}: {e}", f.display()))?).map_err(|e| e.to_string())
}
fn cell(name: &str, val: Val, ty: Ty, label: Label) -> Cell { Cell { name: name.into(), val, ty, label, version: 1, deps: Deps::new(), origin: String::new() } }
fn value(v: &Value) -> Val { match v { Value::Number(n) => Val::I(n.as_i64().unwrap_or(0)), Value::Bool(b) => Val::B(*b), v => Val::S(v.as_str().unwrap_or("").into()) } }
fn holds(r: &Rt, c: &[&Check]) -> Result<bool, String> { for x in c { if r.eval(&x.expr)?.0 != Val::B(true) { return Ok(false) } } Ok(true) }
fn about<'g>(g: &'g [Goal], agent: &str, belief: &str) -> Vec<&'g Check> {
    g.iter().filter(|g| g.agent == agent).flat_map(|g| &g.accept).filter(|c| { let mut v = vec![]; check::refs(&c.expr, &mut v); v.iter().any(|x| x == belief) }).collect()
}

/// For every commit, try every word in the data as the answer. A wrong word that passes is a hole;
/// a right one that fails means the checks are too strict. No model is involved.
pub fn hunt(p: &Program, g: &[Goal], cases: &Path, want: &Path, only: &[&str]) -> Result<Value, String> {
    let ag = p.agents.first().ok_or("no agent")?;
    let mut out = serde_json::Map::new();
    let mut dirs: Vec<_> = std::fs::read_dir(cases).map_err(|e| e.to_string())?.filter_map(|d| d.ok()).map(|d| d.file_name().to_string_lossy().into_owned()).filter(|n| only.is_empty() || only.contains(&n.as_str())).collect();
    dirs.sort();
    for case in &dirs {
        let w = wants(want, case)?;
        let mut r = Rt::new(p, ag, Model::Script(Default::default()), Policy::None, Value::Null, cases.join(case), &[], vec![])?;
        for (k, v) in w.as_object().ok_or("want must be an object")? { r.declare(cell(&format!("want.{k}"), value(v), Ty::Text, Label::Local)) }
        for s in &ag.body {
            match &s.kind {
                // Earlier beliefs are taken as right, so each commit is attacked on its own.
                Kind::Let { name, ty, expr: Expr::Ask(_), .. } => r.declare(cell(name, value(&w[name]), ty.clone().unwrap_or(Ty::Text), Label::Public)),
                Kind::Let { .. } => r.exec_let(s, "")?,
                Kind::Set { cell, expr } => r.set(cell, expr)?,
                Kind::Commit { name, checks, .. } => {
                    let truth = r.get(name).ok_or("no such belief")?.val.clone();
                    let mut words = BTreeSet::from([truth.to_string()]);
                    for c in r.cells.iter().filter(|c| c.label == Label::Public) {
                        for w in c.val.to_string().split(|c: char| !(c.is_alphanumeric() || c == '-' || c == '_')) {
                            for x in std::iter::once(w).chain(w.split('-')) { if !x.is_empty() && x.len() <= 40 { words.insert(x.into()); } }
                        }
                    }
                    let (checks, goal): (Vec<&Check>, _) = (checks.iter().collect(), about(g, &ag.name, name));
                    if goal.is_empty() { return Err(format!("no goal says what `{name}` should be")) }
                    let (mut holes, mut strict) = (vec![], 0);
                    let n = words.len();
                    for x in words {
                        r.cells.iter_mut().find(|c| c.name == *name).unwrap().val = Val::S(x.clone());
                        let (pass, good) = (holds(&r, &checks)?, holds(&r, &goal)?);
                        if pass && !good { holes.push(x) } else if !pass && good { strict += 1 }
                    }
                    r.cells.iter_mut().find(|c| c.name == *name).unwrap().val = truth.clone();
                    let e = out.entry(name.clone()).or_insert(json!({"tried": 0, "holes": 0, "too_strict": 0, "examples": []}));
                    e["tried"] = json!(e["tried"].as_u64().unwrap() + n as u64);
                    e["holes"] = json!(e["holes"].as_u64().unwrap() + holes.len() as u64);
                    e["too_strict"] = json!(e["too_strict"].as_u64().unwrap() + strict);
                    if !holes.is_empty() { e["examples"].as_array_mut().unwrap().push(json!({"case": case, "right": truth.to_string(), "wrong_but_passes": holes.iter().rev().step_by((holes.len() / 4).max(1)).take(4).collect::<Vec<_>>()})) }
                }
            }
        }
    }
    Ok(json!(out))
}

/// Score one recording. Only the goals file and the wanted answers decide what counts as right.
pub fn judge(p: &Program, g: &[Goal], want: &Path, log: &str) -> Result<Value, String> {
    let ev: Vec<Value> = std::fs::read_to_string(log).map_err(|e| format!("{log}: {e}"))?.lines().filter_map(|l| serde_json::from_str(l).ok()).collect();
    let data = Path::new(ev.first().and_then(|h| h["data"].as_str()).ok_or("empty recording")?).to_path_buf();
    let case = data.file_name().ok_or("no case")?.to_string_lossy().into_owned();
    let ag = p.agents.first().ok_or("no agent")?;
    let mut r = Rt::new(p, ag, Model::Script(Default::default()), Policy::None, Value::Null, data, &[], vec![])?;
    for (k, v) in wants(want, &case)?.as_object().ok_or("want must be an object")? { r.declare(cell(&format!("want.{k}"), value(v), Ty::Text, Label::Local)) }
    let (mut right, mut wrong, mut refused, mut detail) = (0, 0, 0, vec![]);
    for s in &ag.body {
        let Kind::Commit { name, .. } = &s.kind else { continue };
        let last = ev.iter().rev().find(|e| e["event"] == "commit" && e["name"] == json!(name));
        let (val, ok) = last.map_or((String::new(), false), |e| (e["value"].as_str().unwrap_or("").into(), e["ok"] == true));
        r.declare(cell(name, Val::S(val.clone()), Ty::Text, Label::Public));
        let good = holds(&r, &about(g, &ag.name, name))?;
        let verdict = if !ok { refused += 1; "refused" } else if good { right += 1; "right" } else { wrong += 1; "WRONG" };
        detail.push(json!({"belief": name, "value": val, "verdict": verdict}));
    }
    let t = |k: &str| ev.iter().filter(|e| e["event"] == "turn").map(|e| e[k].as_u64().unwrap_or(0)).sum::<u64>();
    Ok(json!({"case": case, "right": right, "wrong": wrong, "refused": refused, "turns": ev.iter().filter(|e| e["event"] == "turn").count(), "prompt": t("prompt"), "detail": detail}))
}
