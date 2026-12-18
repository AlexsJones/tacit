//! Bet 4: lines that different agents found on their own, joined by Tacit. No model is asked anything.
use crate::{books, find::{over, run, start, Months, Say}, hidden::{Hidden, FIRST, FOURTH, SECOND, THIRD}, rules, shelf, want, HOME}; use serde_json::Value;
const PAST: u64 = 1100; const NEW: u64 = 1200;
/// Every line that an agent found exactly in bet 3, with the rule it is, and the round it is from.
fn found() -> Vec<(Hidden, String, usize)> {
    let own = ["2.3", "2.38", "3.26", "4.6", "3.11", "4.30", "3.25", "1.11", "4.16", "3.30", "2.32", "3.43", "2.25"]; let mut v = vec![];
    for (n, l) in [&FIRST[..], &SECOND[..], &THIRD[..], &FOURTH[..]].iter().enumerate() { for r in l.iter().filter(|r| own.contains(&r.id)) { let f = std::fs::read_to_string(format!("{HOME}/03-find/try-{}/{}-found.json", n + 1, r.id)).unwrap(); let f: Value = serde_json::from_str(&f).unwrap(); v.push((*r, f["line"].as_str().unwrap().to_string(), n + 1)) } } v
}
/// SPARSE=k in the environment: every rule is in force for k of the 12 customers only, as terms agreed with single customers are. Then more rules are more things to find, and not more rules in every balance. The customers of a rule are the same in the past and the new months of one company. It is off unless asked for, and no counted test has used it.
pub fn whose(from: u64, r: &Hidden) -> Option<Vec<&'static str>> { let k: usize = std::env::var("SPARSE").ok()?.parse().ok()?; if k == 0 || k >= books::PEOPLE.len() { return None } let mut seed = from / 200; for b in r.id.bytes() { seed = seed.wrapping_mul(131).wrapping_add(b as u64) } let mut rng = books::Rng(seed); let mut p: Vec<&'static str> = books::PEOPLE.to_vec(); for i in (1..p.len()).rev() { p.swap(i, rng.to(0, i as i64) as usize) } p.truncate(k); p.sort(); Some(p) }
/// What is right when several rules are in force: each adds and takes off what it did when it was the only one. Worked out without Tacit.
pub fn truth(from: u64, rules: &[Hidden]) -> Months {
    let (dir, books) = shelf(from); let who: Vec<Option<Vec<&'static str>>> = rules.iter().map(|r| whose(from, r)).collect(); let right = books.iter().map(|b| { let p = b.plain(); let mut t = p.clone(); for (r, who) in rules.iter().zip(&who) { for (i, x) in (r.right)(b).iter().enumerate() { if who.as_ref().is_none_or(|w| w.contains(&b.people[i])) { t[i] += x - p[i] } } } want(b, &t) }).collect(); Months { start: books.iter().map(|b| want(b, &b.plain())).collect(), right, dir, books }
}
/// Of the balances that `yes` picks out, how many are right.
fn part(out: &[Say], m: &Months, yes: impl Fn(usize, &str) -> bool) -> (usize, usize) { let (mut n, mut k) = (0, 0); for (i, r) in m.right.iter().enumerate() { for (p, x) in r.iter().filter(|x| yes(i, x.0)) { n += 1; k += (out[i].get(p) == Some(x)) as usize } } (k, n) }
fn p(x: (usize, usize)) -> f64 { if x.1 == 0 { 100.0 } else { 100.0 * x.0 as f64 / x.1 as f64 } }
pub fn join(seed: u64, pairs: usize, skip: usize) {
    let all = found(); let mut o: Vec<usize> = (0..all.len()).collect(); let mut r = books::Rng(seed); for i in (1..o.len()).rev() { o.swap(i, r.to(0, i as i64) as usize) } let mut pass = 0;
    for k in skip..skip + pairs {
        let (a, b) = (&all[o[2 * k]], &all[o[2 * k + 1]]); let (past, new) = (truth(PAST, &[a.0, b.0]), truth(NEW, &[a.0, b.0])); let who = |t: usize| if t < 3 { "Qwen" } else { "DeepSeek" };
        println!("PAIR {}\n   {} found, in round {}: {}\n   {} found, in round {}: {}", k + 1, who(a.2), a.2, a.1, who(b.2), b.2, b.1);
        let (held, no) = rules::gather(&start(), &[], &[a.1.clone(), b.1.clone()], &over(&past)).unwrap(); for (l, w) in &no { println!("   refused, {w}: {l}") }
        let say = |l: &[&str]| run(&rules::join(&start(), l).unwrap(), &new).unwrap(); let has = |l: &String| held.contains(l); let (both, no_a, no_b) = (say(&held.iter().map(|s| s.as_str()).collect::<Vec<_>>()), say(&held.iter().filter(|l| **l != a.1).map(|s| s.as_str()).collect::<Vec<_>>()), say(&held.iter().filter(|l| **l != b.1).map(|s| s.as_str()).collect::<Vec<_>>()));
        // Which balances does each rule change, when it is the only one?
        let hit = |r: &Hidden| -> Vec<Vec<bool>> { new.books.iter().map(|b| b.plain().iter().zip((r.right)(b)).map(|(x, y)| *x != y).collect()).collect() }; let (ha, hb) = (hit(&a.0), hit(&b.0)); let at = |h: &Vec<Vec<bool>>, i: usize, w: &str| h[i][new.books[i].people.iter().position(|p| *p == w).unwrap()];
        let (ka, kb, rest) = (part(&both, &new, |i, w| at(&ha, i, w)), part(&both, &new, |i, w| at(&hb, i, w)), part(&both, &new, |i, w| !at(&ha, i, w) && !at(&hb, i, w)));
        let (la, sb) = (part(&no_a, &new, |i, w| at(&ha, i, w)), part(&no_a, &new, |i, w| at(&hb, i, w) && !at(&ha, i, w))); let (lb, sa) = (part(&no_b, &new, |i, w| at(&hb, i, w)), part(&no_b, &new, |i, w| at(&ha, i, w) && !at(&hb, i, w)));
        let ok = has(&a.1) && has(&b.1) && p(ka) >= 80.0 && p(kb) >= 80.0 && p(la) < 20.0 && p(sb) >= 80.0 && p(lb) < 20.0 && p(sa) >= 80.0; pass += ok as usize;
        println!("   joined: {:.0}% of the {} balances the first rule changes are right, {:.0}% of the {} the second one changes, and {:.0}% of the {} others", p(ka), ka.1, p(kb), kb.1, p(rest), rest.1);
        println!("   first line taken out:  the first rule drops to {:.0}%, the second keeps {:.0}% of the {} it has to itself\n   second line taken out: the second rule drops to {:.0}%, the first keeps {:.0}% of the {} it has to itself\n   {}\n", p(la), p(sb), sb.1, p(lb), p(sa), sa.1, if ok { "PASS" } else { "no" });
    } println!("{pass} of {pairs} pairs")
}
/// Are the lines right on their own in the new program? And can each of them still be told apart?
pub fn check() { for (r, l, n) in found() { let m = truth(PAST, &[r]); let q = rules::prove(&start(), &[], &l, &over(&m)).unwrap(); println!("round {n}  {:5} alone puts right {} of {}, spoils {}   {l}", r.id, q.fixed, q.wrong, q.spoiled) } }
/// Beyond the bet: every line at once, and every set of `n` of them. Does each still earn its place when the others are also behind wrong balances?
pub fn crowd() {
    let all = found(); let rules: Vec<Hidden> = all.iter().map(|a| a.0).collect(); let lines: Vec<String> = all.iter().map(|a| a.1.clone()).collect(); let (past, new) = (truth(PAST, &rules), truth(NEW, &rules)); let right = |l: &[String]| part(&run(&rules::join(&start(), &l.iter().map(|s| s.as_str()).collect::<Vec<_>>()).unwrap(), &new).unwrap(), &new, |_, _| true);
    println!("all 13 rules in force. With no line: {:?} balances right. With all 13 lines simply joined: {:?}", right(&[]), right(&lines)); let (held, no) = rules::gather(&start(), &[], &lines, &over(&past)).unwrap(); println!("with proof first, one at a time: {} taken in, {} refused, {:?} right", held.len(), no.len(), right(&held));
    for n in [2usize, 3, 4] { let (mut sets, mut full, mut bad) = (0, 0, vec![]); for m in 0u32..1 << 13 { if m.count_ones() as usize != n { continue } let pick: Vec<usize> = (0..13).filter(|i| m >> i & 1 == 1).collect(); let past = truth(PAST, &pick.iter().map(|i| all[*i].0).collect::<Vec<_>>()); let (held, _) = rules::gather(&start(), &[], &pick.iter().map(|i| lines[*i].clone()).collect::<Vec<_>>(), &over(&past)).unwrap(); sets += 1; if held.len() == n { full += 1 } else { bad.push(pick.iter().map(|i| all[*i].0.id).collect::<Vec<_>>().join("+")) } if n == 4 && sets == 150 { break } }
        println!("sets of {n}: every line was taken in for {full} of {sets}{}", if bad.is_empty() { String::new() } else { format!(". Not for {}", bad[..bad.len().min(6)].join(", ")) }) }
}
