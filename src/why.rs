//! How a run got where it did, worked out from the recording alone. No model is asked, so nothing here is a guess.
//! An answer is followed back to what its checks tested and what was in view; a change to the world, to the turn that made it.
use crate::{check::refs, run::clip, syntax::*};
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Default, Clone)]
struct Made { turn: usize, leg: usize, from: Vec<(String, String)>, cause: Vec<(String, String)>, value: String }
#[derive(Default, Clone)]
struct Turn { tool: String, args: Value, leg: usize, read: Option<String>, refused: Vec<String>, dead: bool, ok: Option<bool>, forks: Value }

fn points(b: &[Stmt], out: &mut Vec<Point>) { for s in b { match &s.kind { Kind::Reach { points: p, .. } => out.extend(p.clone()), Kind::For { body, .. } => points(body, out), Kind::If { then, other, .. } => { points(then, out); points(other, out) } _ => {} } } }
fn pairs(v: &Value) -> Vec<(String, String)> { v.as_object().into_iter().flatten().map(|(k, h)| (k.clone(), h.as_str().unwrap_or("").into())).collect() }
fn bare(k: &str) -> &str { k.split('@').next().unwrap_or(k) }
fn say(k: &str) -> String { k.replace('@', " v") }

pub struct Story { pub text: String, pub json: Value }
pub fn why(p: &Program, log: &[Value], goal: Option<&str>) -> Result<Story, String> {
    let mut pts = vec![];
    for a in &p.agents { points(&a.body, &mut pts) }
    let (mut made, mut turns, mut leg): (BTreeMap<String, Made>, Vec<Turn>, usize) = (BTreeMap::new(), vec![Turn::default()], 0);
    let (mut last, mut then): (BTreeMap<String, String>, BTreeMap<String, BTreeMap<String, String>>) = Default::default();
    let mut worked: BTreeMap<String, String> = BTreeMap::new();
    let (mut arrived, mut back): (Vec<(String, String)>, Vec<String>) = (vec![], vec![]);
    for e in log {
        let s = |k: &str| e[k].as_str().unwrap_or("").to_string();
        let t = turns.len() - 1;
        match &*s("event") {
            "turn" => turns.push(Turn { tool: s("tool"), args: e["args"].clone(), leg, forks: e["forks"].clone(), ..Turn::default() }),
            "read" => turns[t].read = Some(format!("{}@{}", s("name"), e["version"])),
            "act" => if t > 0 && turns[t].ok.is_none() { turns[t].ok = Some(e["ok"] == true) },
            "value" => {
                let k = format!("{}@{}", s("name"), e["version"]);
                then.insert(k.clone(), last.clone());
                last.insert(s("name"), k.clone());
                made.insert(k, Made { turn: t, leg, from: pairs(&e["seen"]), cause: pairs(&e["cause"]), value: s("value") });
            }
            "commit" if e["ok"] != true => turns[t].refused = e["failed"].as_array().into_iter().flatten().chain(e["stale"].as_array().into_iter().flatten()).map(|x| x.as_str().unwrap_or("").into()).collect(),
            "arrive" => { if let Some(w) = s("by").strip_prefix("computed by ") { if let Some(k) = last.get(&s("name")) { worked.insert(k.clone(), w.into()); } } leg += 1; arrived.push((s("name"), last.get(&s("name")).cloned().unwrap_or_default())) }
            "back" => { leg += 1; back.push(format!("after turn {t}, {} gave up on {}", s("from"), if e["to"].is_null() { "that attempt".into() } else { format!("{} = {:?}", s("to"), clip(&made.get(last.get(&s("to")).unwrap_or(&String::new())).map_or(String::new(), |m| m.value.clone()), 40)) }));
                for x in turns.iter_mut().filter(|x| x.leg + 1 == leg) { x.dead = true } }
            _ => {}
        }
    }
    let end = match goal { Some(g) => arrived.iter().rev().find(|a| a.0 == g).ok_or(format!("the run never reached `{g}`"))?, None => arrived.last().ok_or("the run never reached a waypoint")? }.1.clone();
    let reached_goal = arrived.last().is_some_and(|a| a.1 == end);
    let (mut o, mut todo, mut done, mut path, mut links) = (String::new(), vec![end.clone()], BTreeSet::new(), BTreeSet::new(), vec![]);
    while !todo.is_empty() {
        // Latest first, so it reads from the end back to the beginning.
        todo.sort_by_key(|k| made.get(k).map_or(0, |m| m.turn));
        let k = todo.pop().unwrap();
        if !done.insert(k.clone()) { continue }
        let Some(m) = made.get(&k) else { continue };
        let point = pts.iter().find(|p| p.name == bare(&k));
        if m.turn == 0 && point.is_none() && !k.contains('#') { continue }
        let t = &turns[m.turn];
        path.insert(m.turn);
        let mut follow: Vec<(String, &str)> = vec![];
        // A value that had to be looked up was in view only because of the turn that looked.
        let mut looks = BTreeSet::new();
        for (d, how) in m.from.iter().chain(&m.cause) { if how.contains("opened") || how.contains("searched") { for (i, x) in turns.iter().enumerate().take(m.turn) { if x.read.as_deref() == Some(d) && x.leg == m.leg { looks.insert(i); } } } }
        if let Some(p) = point {
            o += &if let Some(w) = worked.get(&k) { format!("{} = {:?}\n  worked out by the word `{w}`, with no model, and accepted because\n", p.name, clip(&m.value, 70)) } else if p.ty.is_some() { format!("{} = {:?}\n  turn {}: claimed, and accepted because\n", p.name, clip(&m.value, 70), m.turn) } else { format!("{}\n  became true after turn {}, because\n", p.name, m.turn) };
            for c in &p.checks {
                let mut on = vec![];
                refs(&c.expr, &mut on);
                let mut on: Vec<String> = on.into_iter().filter(|r| *r != p.name).filter_map(|r| then[&k].get(&r).cloned()).collect();
                if let Expr::Call(f, a) = &c.expr { if f == "printed" { let tools: Vec<String> = a[..a.len() - 1].iter().map(|t| format!("{}#", show_expr(t).trim_matches('"'))).collect(); on.extend(m.from.iter().map(|x| x.0.clone()).filter(|d| tools.iter().any(|t| d.starts_with(t)) && made.get(d).is_some_and(|x| x.value.contains(&m.value)))) } }
                on.dedup();
                o += &format!("    {}{}\n", show_expr(&c.expr), if on.is_empty() { String::new() } else { format!("   [{}]", on.iter().map(|d| format!("{}{}", say(d), if p.ty.is_some() && !m.from.iter().any(|f| f.0 == *d) { ", which the model had not read" } else { "" })).collect::<Vec<_>>().join(", ")) });
                follow.extend(on.into_iter().map(|d| (d, "checked against")));
            }
            for a in &p.after { if let Some(d) = then[&k].get(a) { follow.push((d.clone(), "had to come first")) } }
            let view: Vec<String> = m.from.iter().filter(|(d, _)| !follow.iter().any(|f| f.0 == *d)).map(|(d, h)| format!("{} ({h})", say(d))).collect();
            if !view.is_empty() { o += &format!("  also in view: {}\n", view.join(", ")) }
            follow.extend(m.from.iter().filter(|(d, _)| pts.iter().any(|p| p.name == bare(d)) || d.contains('#')).map(|(d, _)| (d.clone(), "in view")));
        } else {
            let how = if t.tool.is_empty() { "outside the run".into() } else { format!("{} {}", t.tool, clip(&t.args.to_string(), 150)) };
            o += &format!("{}\n  turn {}: {how}\n", if k.contains('#') { format!("{} printed {:?}", say(&k), clip(&m.value, 70)) } else { format!("{} changed", say(&k)) }, m.turn);
            let acted: Vec<String> = m.cause.iter().filter(|(d, _)| !d.contains('#')).map(|(d, h)| format!("{} ({h})", say(d))).collect();
            if !acted.is_empty() { o += &format!("  having: {}\n", acted.join(", ")) }
            follow.extend(m.cause.iter().map(|(d, _)| (d.clone(), "known when acting")));
        }
        if !looks.is_empty() { o += &format!("  looked up on turn {}\n", looks.iter().map(|i| i.to_string()).collect::<Vec<_>>().join(", ")); path.extend(looks) }
        if let Some(f) = t.forks.as_array().and_then(|f| f.first()) { o += &format!("  nearly chose: {:?} ({:.0}%) instead of {:?} ({:.0}%){}\n", f["or"].as_str().unwrap_or(""), f["or_p"].as_f64().unwrap_or(0.0) * 100.0, f["took"].as_str().unwrap_or(""), f["p"].as_f64().unwrap_or(0.0) * 100.0, f["after"].as_str().filter(|a| !a.trim().is_empty()).map_or(String::new(), |a| format!(", after {a:?}"))) }
        for (d, how) in follow { links.push(json!({"from": d, "to": k, "how": how})); if made.contains_key(&d) { todo.push(d) } }
    }
    path.remove(&0);
    let off: Vec<(usize, String)> = turns.iter().enumerate().skip(1).filter(|(i, _)| !path.contains(i)).map(|(i, t)| (i, if !t.refused.is_empty() { format!("{} {} was refused: {}", t.tool, clip(&t.args["value"].to_string(), 40), clip(&t.refused.join("; "), 90)) } else if t.dead { format!("{} was undone", t.tool) } else if let Some(r) = &t.read { format!("{} {}", t.tool, say(r)) } else { format!("{} {}", t.tool, clip(&t.args.to_string(), 60)) })).collect();
    let list = |v: Vec<usize>| v.iter().map(|i| i.to_string()).collect::<Vec<_>>().join(", ");
    let mut head = format!("How {} was reached, from the recording alone\n\n", bare(&end));
    if !reached_goal { head = format!("The run went on after this. {head}") }
    o += &format!("\nOn the path: turn {}. Nothing above rests on the other {}.\n", list(path.iter().copied().collect()), off.len());
    for (i, w) in off.iter().take(12) { o += &format!("  turn {i}: {w}\n") }
    if off.len() > 12 { o += &format!("  and {} more\n", off.len() - 12) }
    for b in &back { o += &format!("Went back {b}\n") }
    o += "\nThis shows what each step rested on. It does not show why the model preferred it.\n";
    Ok(Story { text: head + &o, json: json!({"goal": end, "path": path, "off": off.iter().map(|x| x.0).collect::<Vec<_>>(), "links": links}) })
}
