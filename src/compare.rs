//! Two versions of a language, side by side: which is which, what changed, and what is left when one word is taken away.
use crate::{reach::rests_on, syntax::*};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

fn sha(kind: &str, text: &str) -> String { let mut h = Sha256::new(); h.update(format!("{kind}:{}:", text.len())); h.update(text); format!("{:x}", h.finalize()) }
/// Every part by its own fingerprint, taken from the program as read and not from the file, so spacing and comments do not count.
fn parts(p: &Program) -> Vec<(String, String, String)> {
    let none = Program { tools: vec![], contexts: vec![], agents: vec![], tests: vec![], goals: vec![], aims: vec![] };
    let mut v = vec![];
    for t in &p.tools { let s = show_tool(t); v.push((if t.twin.is_some() { "word" } else { "tool" }.to_string(), t.name.clone(), s)) }
    // A goal has a fingerprint of its own, so the way to it can change while the goal provably does not.
    for a in &p.aims { v.push(("goal".into(), a.name.clone(), show_aim(a))) }
    for c in &p.contexts { v.push(("context".into(), c.name.clone(), show(&Program { contexts: vec![c.clone()], ..none.clone() }))) }
    // Which words a waypoint is offered follows from the words themselves.
    for a in &p.agents { let mut a = a.clone(); bare(&mut a.body, p); v.push(("agent".into(), a.name.clone(), show(&Program { agents: vec![a], ..none.clone() }))) }
    for t in &p.tests { v.push(("test".into(), t.name.clone(), show(&Program { tests: vec![t.clone()], ..none.clone() }))) }
    v
}
fn bare(b: &mut [Stmt], p: &Program) { each(b, &mut |q| q.using.retain(|u| !p.tools.iter().any(|t| t.twin.is_some() && t.name == *u))) }
fn each(b: &mut [Stmt], f: &mut dyn FnMut(&mut Point)) { for s in b { match &mut s.kind { Kind::Reach { points, .. } => points.iter_mut().for_each(&mut *f), Kind::For { body, .. } => each(body, f), Kind::If { then, other, .. } => { each(then, f); each(other, f) } _ => {} } } }
pub fn identity(p: &Program) -> (String, Vec<(String, String, String)>) {
    let mut v: Vec<_> = parts(p).into_iter().map(|(k, n, s)| { let h = sha(&k, &s); (k, n, h) }).collect();
    v.sort();
    (sha("tacit", &json!(v).to_string()), v)
}
pub fn compare(a: &Program, b: &Program) -> Value {
    let (x, y) = (parts(a), parts(b));
    let find = |v: &[(String, String, String)], k: &str, n: &str| v.iter().find(|p| p.0 == k && p.1 == n).map(|p| p.2.clone());
    let brief = |p: &Program, k: &str, n: &str| if k == "word" || k == "tool" { p.tools.iter().find(|t| t.name == n).map_or(String::new(), |t| t.says.clone()) } else { String::new() };
    let mut out = vec![];
    for (k, n, s) in &x { match find(&y, k, n) { None => out.push(json!({"change": "removed", "kind": k, "name": n, "says": brief(a, k, n)})), Some(t) if t != *s => {
        let (p, q) = (a.tools.iter().find(|t| t.name == *n), b.tools.iter().find(|t| t.name == *n));
        let what: Vec<&str> = match (p, q) { (Some(p), Some(q)) => [("what it says", p.says != q.says), ("what it takes", json!(p.params.iter().map(|x| &x.0).collect::<Vec<_>>()) != json!(q.params.iter().map(|x| &x.0).collect::<Vec<_>>())), ("its code", match (&p.body, &q.body) { (Body::Python(c), Body::Python(d)) => c != d, _ => true }), ("its second version", p.twin != q.twin)].iter().filter(|x| x.1).map(|x| x.0).collect(), _ => vec![] };
        out.push(json!({"change": "changed", "kind": k, "name": n, "what": what, "says": brief(b, k, n)})) } _ => {} } }
    for (k, n, _) in &y { if find(&x, k, n).is_none() { out.push(json!({"change": "added", "kind": k, "name": n, "says": brief(b, k, n), "uses": b.tools.iter().filter(|t| t.twin.is_some() && t.name != *n && rests_on(&b.tools, &t.name).contains(n)).map(|t| t.name.clone()).collect::<Vec<_>>()})) } }
    json!({"from": identity(a).0, "to": identity(b).0, "same": identity(a).0 == identity(b).0, "changes": out})
}
/// The same language with one word missing, and everything built from it.
pub fn without(p: &Program, word: &str) -> Result<(Program, Vec<String>), String> {
    if !p.tools.iter().any(|t| t.twin.is_some() && t.name == word) { return Err(format!("there is no word `{word}`")) }
    let gone = rests_on(&p.tools, word);
    let mut p = p.clone();
    p.tools.retain(|t| !gone.contains(&t.name));
    for a in &mut p.agents { each(&mut a.body, &mut |q| { q.using.retain(|u| !gone.contains(u)); if q.by.as_ref().is_some_and(|b| matches!(b, Expr::Call(f, _) if gone.contains(f))) { q.by = None } }) }
    Ok((p, gone))
}
