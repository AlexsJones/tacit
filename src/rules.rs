//! Words written in Tacit itself. Rows of tables, worked through from top to bottom, one rule to a line.
//! Nothing here knows about invoices: tables are the .csv files that are there, and numbers are exact.
use serde_json::{json, Map, Value};
use std::{collections::HashMap, path::Path, sync::Arc};

#[path = "swarm.rs"] pub mod swarm;

pub type Res<T> = Result<T, String>;
const ONE: i128 = 1_000_000_000;

// ---------------------------------------------------------------- values
#[derive(Debug)]
pub struct Table { pub cols: Vec<String>, pub rows: Vec<Vec<V>>, /** how many of the columns are the file's own */ pub own: usize }
#[derive(Clone, Debug)]
pub enum V { /** nine decimal places, exact */ Num(i128), Text(String), /** days since 1970 */ Date(i64), Bool(bool), List(Vec<V>), Rows(Arc<Table>, Vec<usize>), Row(Arc<Table>, usize), Nothing }

fn civil(z: i64) -> (i64, i64, i64) {
    let z = z + 719_468; let era = z.div_euclid(146_097); let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365; let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153; let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (yoe + era * 400 + (m <= 2) as i64, m, doy - (153 * mp + 2) / 5 + 1)
}
fn days(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y }; let era = y.div_euclid(400); let yoe = y.rem_euclid(400);
    era * 146_097 + yoe * 365 + yoe / 4 - yoe / 100 + (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1 - 719_468
}
/// The same day `n` months on, or the last day of that month if it is shorter.
fn months_on(d: i64, n: i64) -> i64 {
    let (y, m, day) = civil(d); let k = y * 12 + m - 1 + n; let (y, m) = (k.div_euclid(12), k.rem_euclid(12) + 1);
    let long = days(if m == 12 { y + 1 } else { y }, if m == 12 { 1 } else { m + 1 }, 1) - days(y, m, 1); days(y, m, day.min(long))
}
fn iso(s: &str) -> Option<i64> {
    let b = s.as_bytes(); if b.len() != 10 || b[4] != b'-' || b[7] != b'-' { return None }
    let (y, m, d): (i64, i64, i64) = (s[..4].parse().ok()?, s[5..7].parse().ok()?, s[8..].parse().ok()?);
    let z = days(y, m, d); (civil(z) == (y, m, d)).then_some(z)
}
const MONTHS: [&str; 12] = ["january", "february", "march", "april", "may", "june", "july", "august", "september", "october", "november", "december"];
/// The first date in a text, written 2026-02-28 or 28 February 2026.
fn date_in(s: &str) -> Option<i64> {
    let w: Vec<&str> = s.split(|c: char| !(c.is_alphanumeric() || c == '-')).filter(|w| !w.is_empty()).collect();
    (0..w.len()).find_map(|i| iso(w[i]).or_else(|| {
        let (d, m, y) = (w[i].parse().ok()?, MONTHS.iter().position(|m| w.get(i + 1).is_some_and(|x| x.to_lowercase() == *m))? as i64 + 1, w.get(i + 2)?.parse().ok()?);
        Some(days(y, m, d))
    }))
}
fn number(s: &str) -> Option<i128> {
    let (neg, t) = match s.strip_prefix('-') { Some(t) => (true, t), None => (false, s) };
    let (a, b) = t.split_once('.').unwrap_or((t, ""));
    if a.is_empty() || a.len() > 18 || b.len() > 9 || !a.bytes().chain(b.bytes()).all(|c| c.is_ascii_digit()) || (t.contains('.') && b.is_empty()) { return None }
    let n = a.parse::<i128>().ok()? * ONE + format!("{b:0<9}").parse::<i128>().ok()?; Some(if neg { -n } else { n })
}
/// Division that rounds halves away from zero, as people do with money.
fn div(a: i128, b: i128) -> i128 { let (q, r) = (a / b, a % b); if r.abs() * 2 >= b.abs() { q + if (a < 0) == (b < 0) { 1 } else { -1 } } else { q } }
fn places(n: i128, p: u32) -> i128 { let u = ONE / 10i128.pow(p.min(9)); div(n, u) * u }
fn times(a: i128, b: i128) -> Res<i128> { a.checked_mul(b).map(|x| div(x, ONE)).ok_or("a number became too large".into()) }
pub fn money(n: i128) -> String { let c = div(n, ONE / 100); format!("{}{}.{:02}", if c < 0 { "-" } else { "" }, c.abs() / 100, c.abs() % 100) }
fn plain(n: i128) -> String {
    let (a, b) = (n.abs() / ONE, n.abs() % ONE); let f = format!("{b:09}"); let f = f.trim_end_matches('0');
    format!("{}{a}{}", if n < 0 { "-" } else { "" }, if f.is_empty() { String::new() } else { format!(".{f:0<2}") })
}
impl V {
    pub fn show(&self) -> String {
        match self {
            V::Num(n) => plain(*n), V::Text(s) => s.clone(), V::Date(d) => { let (y, m, d) = civil(*d); format!("{y:04}-{m:02}-{d:02}") } V::Bool(b) => b.to_string(), V::Nothing => "none".into(),
            V::List(l) => format!("[{}]", l.iter().map(V::show).collect::<Vec<_>>().join(", ")), V::Rows(_, r) => format!("{} rows", r.len()), V::Row(t, i) => format!("({})", t.rows[*i][..t.own].iter().map(V::show).collect::<Vec<_>>().join(", ")),
        }
    }
    fn kind(&self) -> &'static str { match self { V::Num(_) => "a number", V::Text(_) => "text", V::Date(_) => "a date", V::Bool(_) => "true or false", V::List(_) => "several values", V::Rows(..) => "a table", V::Row(..) => "a row", V::Nothing => "none" } }
    fn from(v: &Value) -> V { match v { Value::Array(a) => V::List(a.iter().map(V::from).collect()), Value::Bool(b) => V::Bool(*b), Value::String(s) => V::cell(s), Value::Null => V::Nothing, x => number(&x.to_string()).map_or(V::Nothing, V::Num) } }
    fn cell(s: &str) -> V { iso(s).map(V::Date).unwrap_or_else(|| V::Text(s.into())) }
}
pub fn csv(s: &str) -> Table {
    let (mut rows, mut row, mut cell, mut quoted) = (vec![], vec![], String::new(), false); let mut c = s.chars().peekable();
    while let Some(x) = c.next() {
        match x {
            '"' if quoted && c.peek() == Some(&'"') => { cell.push('"'); c.next(); } '"' => quoted = !quoted,
            ',' if !quoted => row.push(std::mem::take(&mut cell)), '\r' if !quoted => {}
            '\n' if !quoted => { row.push(std::mem::take(&mut cell)); rows.push(std::mem::take(&mut row)) } x => cell.push(x),
        }
    }
    if !cell.is_empty() || !row.is_empty() { row.push(cell); rows.push(row) }
    rows.retain(|r: &Vec<String>| r.iter().any(|c| !c.is_empty())); if rows.is_empty() { return Table { cols: vec![], rows: vec![], own: 0 } }
    let cols = rows.remove(0);
    // A column is a column of numbers, or of dates, only if every value in it is one.
    let is = |i: usize, f: &dyn Fn(&str) -> bool| rows.iter().filter_map(|r| r.get(i)).filter(|c| !c.is_empty()).all(|c| f(c));
    let kinds: Vec<u8> = (0..cols.len()).map(|i| if is(i, &|c| number(c).is_some()) { 1 } else if is(i, &|c| iso(c).is_some()) { 2 } else { 0 }).collect();
    let rows = rows.iter().map(|r| kinds.iter().enumerate().map(|(i, k)| { let c = r.get(i).map_or("", |c| c.as_str()); if c.is_empty() { V::Nothing } else { match k { 1 => V::Num(number(c).unwrap()), 2 => V::Date(iso(c).unwrap()), _ => V::Text(c.into()) } } }).collect()).collect();
    Table { own: cols.len(), cols, rows }
}

// ---------------------------------------------------------------- reading
#[derive(Clone, Debug, PartialEq)]
enum T { Num(i128), Text(String), Name(String), Sym(&'static str), End }
const SYMS: [&str; 26] = ["==", "!=", "<=", ">=", "+=", "-=", "*=", "&&", "||", "<", ">", "=", "+", "-", "*", "/", "%", "(", ")", "[", "]", "{", "}", ",", ";", ":"];
fn lex(s: &str) -> Res<Vec<(T, usize)>> {
    let c: Vec<char> = s.chars().collect(); let (mut i, mut line, mut out) = (0, 1, vec![]);
    while i < c.len() {
        let at = |s: &str| c[i..].iter().take(s.len()).collect::<String>() == s;
        if c[i] == '\n' { line += 1; i += 1 } else if c[i].is_whitespace() || c[i] == '£' { i += 1 }
        else if at("//") || c[i] == '#' { while i < c.len() && c[i] != '\n' { i += 1 } }
        else if c[i] == '"' || c[i] == '\'' {
            let q = c[i]; let mut t = String::new(); i += 1;
            while i < c.len() && c[i] != q && c[i] != '\n' { if c[i] == '\\' && i + 1 < c.len() { i += 1; t.push(if c[i] == 'n' { '\n' } else { c[i] }) } else { t.push(c[i]) } i += 1 }
            if c.get(i) != Some(&q) { return Err(format!("line {line}: this text has no closing quote")) } i += 1; out.push((T::Text(t), line))
        } else if c[i].is_ascii_digit() {
            let b = i; while i < c.len() && (c[i].is_ascii_digit() || c[i] == '.' && c.get(i + 1).is_some_and(|d| d.is_ascii_digit()) || c[i] == '_') { i += 1 }
            // 2026-02-28 is a date, with no quotes needed
            let d: String = c[b..(b + 10).min(c.len())].iter().collect(); if i == b + 4 && iso(&d).is_some() { i = b + 10; out.push((T::Text(d), line)); continue }
            let w: String = c[b..i].iter().filter(|c| **c != '_').collect(); out.push((T::Num(number(&w).ok_or(format!("line {line}: `{w}` is not a number"))?), line))
        } else if c[i].is_alphabetic() || c[i] == '_' { let b = i; while i < c.len() && (c[i].is_alphanumeric() || c[i] == '_') { i += 1 } out.push((T::Name(c[b..i].iter().collect()), line)) }
        else if c[i] == '.' { out.push((T::Sym("."), line)); i += 1 }
        else if let Some(s) = SYMS.iter().find(|s| at(s)) { i += s.len(); out.push((T::Sym(s), line)) }
        else { return Err(format!("line {line}: `{}` has no meaning here", c[i])) }
    }
    out.push((T::End, line)); Ok(out)
}
#[derive(Clone, Debug)]
enum E { Num(i128), Text(String), Name(String), Dot(Box<E>, String), At(Box<E>, Box<E>), List(Vec<E>), Call(String, Vec<E>), Where(Box<E>, Box<E>), Bin(&'static str, Box<E>, Box<E>), Not(Box<E>), Neg(Box<E>), /** N% of X, to the penny */ Share(Box<E>, Box<E>), If(Box<E>, Box<E>, Box<E>) }
#[derive(Clone, Debug)]
enum A { Skip, Set(String, Option<E>, &'static str, E) }
#[derive(Clone, Debug)]
enum S { Let(String, E), /** an amount that is always kept to the penny, whatever is done to it */ Money(String, E), Rule { name: Option<String>, when: Option<E>, then: Vec<A>, or: Vec<A> }, Total(String, String, String), Each { noun: String, table: E, when: Option<E>, body: Vec<(S, usize)> }, Give(E), /** a place in a program where the rules that name it are run, in their order */ Waypoint(String, Vec<(S, usize)>), /** a rule that says where it belongs, so its line can stand anywhere */ At(String, Box<S>) }
pub struct Program { body: Vec<(S, usize)> }
struct P { t: Vec<(T, usize)>, i: usize, n: usize, /** words that a swarm program defines itself */ words: Vec<String> }
const WORDS: [&str; 18] = ["let", "rule", "when", "then", "else", "if", "skip", "each", "in", "where", "and", "or", "not", "of", "total", "give", "for", "is"];
impl P {
    fn peek(&self) -> &T { &self.t[self.i].0 }
    fn line(&self) -> usize { self.t[self.i].1 }
    fn is(&self, w: &str) -> bool { match self.peek() { T::Name(n) => n == w, T::Sym(s) => *s == w, _ => false } }
    fn eat(&mut self, w: &str) -> bool { let y = self.is(w); self.i += y as usize; y }
    fn err<X>(&self, m: String) -> Res<X> { Err(format!("line {}: {m}", self.line())) }
    fn seen(&self) -> String { match self.peek() { T::Num(n) => plain(*n), T::Text(s) => format!("\"{s}\""), T::Name(n) => n.clone(), T::Sym(s) => s.to_string(), T::End => "the end".into() } }
    fn want(&mut self, w: &str) -> Res<()> { if self.eat(w) { Ok(()) } else { self.err(format!("expected `{w}` here, and found `{}`", self.seen())) } }
    fn name(&mut self, what: &str) -> Res<String> { match self.peek().clone() { T::Name(n) if !WORDS.contains(&n.as_str()) => { self.i += 1; Ok(n) } _ => self.err(format!("expected {what} here, and found `{}`", self.seen())) } }
    fn body(&mut self, top: bool) -> Res<Vec<(S, usize)>> {
        let mut out = vec![];
        loop { while self.eat(";") {} if *self.peek() == T::End { return if top { Ok(out) } else { self.err("a `}` is missing".into()) } } if !top && self.eat("}") { return Ok(out) } let l = self.line(); out.push((self.stmt()?, l)) }
    }
    fn stmt(&mut self) -> Res<S> {
        if self.eat("let") { let n = self.name("a name")?; self.want("=")?; return Ok(S::Let(n, self.expr()?)) }
        if self.is("money") && matches!(self.t[self.i + 1].0, T::Name(_)) { self.i += 1; let n = self.name("a name")?; self.want("=")?; return Ok(S::Money(n, self.expr()?)) }
        if self.eat("give") { return Ok(S::Give(self.expr()?)) }
        if self.is("waypoint") && matches!(self.t[self.i + 1].0, T::Name(_)) { self.i += 1; return Ok(S::Waypoint(self.name("a name for the waypoint")?, vec![])) }
        if self.eat("total") { let n = self.name("a name")?; self.want("for")?; self.want("each")?; let c = self.name("a column")?; self.want("in")?; return Ok(S::Total(n, c, self.name("a table")?)) }
        if self.eat("each") { let noun = self.name("a name for one row")?; self.want("in")?; let table = self.or()?; let when = if self.eat("where") { Some(self.or()?) } else { None }; self.want("{")?; return Ok(S::Each { noun, table, when, body: self.body(false)? }) }
        // What can only mean one thing is accepted: a rule needs no name, and no `when` if a condition stands there.
        // `try` is a rule that seems to help and is not proven yet. It runs like any other.
        let trying = self.is("try") && matches!(self.t[self.i + 1].0, T::Name(_)); let named = trying || self.is("rule"); let mut place = None; let name = if named && { self.i += 1; true } { if self.eat(":") || self.is("when") { self.n += 1; Some(format!("rule_{}", self.n)) } else { let n = self.name("a name for the rule")?; if self.eat("at") { place = Some(self.name("the name of a waypoint")?) } self.want(":")?; Some(n) } } else { None };
        let when = if self.eat("when") || self.eat("if") { let c = self.or()?; let _ = self.eat("then") || self.eat(",") || self.eat(":"); Some(c) } else { None };
        let (i, mut when) = (self.i, when);
        let then = match self.acts() { Err(e) if named && when.is_none() => { self.i = i; let c = self.or().map_err(|_| e.clone())?; let _ = self.eat("then") || self.eat(",") || self.eat(":"); when = Some(c); self.acts().map_err(|_| e)? } x => x? }; let or = if when.is_some() && self.eat("else") { self.acts()? } else { vec![] }; let r = S::Rule { name, when, then, or }; Ok(match place { Some(w) => S::At(w, Box::new(r)), None => r })
    }
    fn acts(&mut self) -> Res<Vec<A>> {
        let brace = self.eat("{"); let mut out = vec![self.act()?];
        loop { let more = self.eat(";") || self.eat(","); if brace && self.eat("}") { return Ok(out) } if !brace && !more || !brace && matches!(self.peek(), T::End) { return Ok(out) } if !brace && (["let", "rule", "try", "when", "each", "give", "}"].iter().any(|w| self.is(w))) { return Ok(out) } out.push(self.act()?) }
    }
    fn act(&mut self) -> Res<A> {
        if self.eat("skip") { return Ok(A::Skip) }
        let n = self.name("`skip`, or a name to change")?; let at = if self.eat("[") { let e = self.expr()?; self.want("]")?; Some(e) } else { None };
        for op in ["=", "+=", "-=", "*="] { if self.eat(op) { return Ok(A::Set(n, at, op, self.expr()?)) } }
        self.err(format!("after `{n}` comes `=`, `+=`, `-=` or `*=`, and not `{}`", self.seen()))
    }
    fn expr(&mut self) -> Res<E> { let e = self.or()?; if self.eat("where") { return Ok(E::Where(Box::new(e), Box::new(self.or()?))) } Ok(e) }
    fn or(&mut self) -> Res<E> { let mut a = self.and()?; while self.eat("or") || self.eat("||") { a = E::Bin("or", Box::new(a), Box::new(self.and()?)) } Ok(a) }
    fn and(&mut self) -> Res<E> { let mut a = self.not()?; while self.eat("and") || self.eat("&&") { a = E::Bin("and", Box::new(a), Box::new(self.not()?)) } Ok(a) }
    fn not(&mut self) -> Res<E> { if self.eat("not") { Ok(E::Not(Box::new(self.not()?))) } else { self.cmp() } }
    fn cmp(&mut self) -> Res<E> {
        let mut a = self.sum()?; let mut all: Option<E> = None;
        loop {
            let op = if let Some(op) = ["==", "!=", "<=", ">=", "<", ">", "in"].into_iter().find(|o| self.is(o)) { self.i += 1; op } else if self.is("not") && self.t.get(self.i + 1).is_some_and(|t| t.0 == T::Name("in".into())) { self.i += 2; "not in" }
                else if self.eat("is") { if self.eat("not") { "!=" } else { "==" } } else { return Ok(all.unwrap_or(a)) };
            let b = self.sum()?; let c = E::Bin(op, Box::new(a), Box::new(b.clone())); all = Some(match all { Some(x) => E::Bin("and", Box::new(x), Box::new(c)), None => c }); a = b;
        }
    }
    fn sum(&mut self) -> Res<E> { let mut a = self.mul()?; loop { let op = if self.eat("+") { "+" } else if self.eat("-") { "-" } else { return Ok(a) }; a = E::Bin(op, Box::new(a), Box::new(self.mul()?)) } }
    fn mul(&mut self) -> Res<E> { let mut a = self.unary()?; loop { let op = if self.eat("*") { "*" } else if self.eat("/") { "/" } else { return Ok(a) }; a = E::Bin(op, Box::new(a), Box::new(self.unary()?)) } }
    fn unary(&mut self) -> Res<E> {
        if self.eat("-") { return Ok(E::Neg(Box::new(self.unary()?))) }
        let mut e = self.prime()?;
        loop {
            if self.eat(".") { let n = match self.peek().clone() { T::Name(n) => { self.i += 1; n } _ => return self.err("a column comes after `.`".into()) }; e = E::Dot(Box::new(e), n) }
            else if self.eat("[") { let i = self.expr()?; self.want("]")?; e = E::At(Box::new(e), Box::new(i)) }
            else if self.eat("%") { if self.eat("of") { return Ok(E::Share(Box::new(e), Box::new(self.unary()?))) } e = E::Bin("/", Box::new(e), Box::new(E::Num(100 * ONE))) }
            else if matches!(e, E::Num(_)) && (self.is("days") || self.is("day")) { self.i += 1 }
            else { return Ok(e) }
        }
    }
    fn list(&mut self, end: &str) -> Res<Vec<E>> { let mut v = vec![]; while !self.eat(end) { v.push(self.expr()?); if !self.eat(",") { self.want(end)?; break } } Ok(v) }
    fn prime(&mut self) -> Res<E> {
        if self.eat("(") { let e = self.expr()?; self.want(")")?; return Ok(e) }
        if self.eat("[") { return Ok(E::List(self.list("]")?)) }
        if self.eat("if") { let c = self.or()?; self.want("then")?; let a = self.expr()?; self.want("else")?; return Ok(E::If(Box::new(c), Box::new(a), Box::new(self.expr()?))) }
        match self.peek().clone() {
            T::Num(n) => { self.i += 1; Ok(E::Num(n)) } T::Text(s) => { self.i += 1; Ok(E::Text(s)) }
            T::Name(n) if !WORDS.contains(&n.as_str()) => {
                self.i += 1; if self.eat("(") { let a = self.list(")")?; if !CALLS.contains(&n.as_str()) && !swarm::CALLS.contains(&n.as_str()) && !self.words.contains(&n) { self.i -= 1; return self.err(format!("there is no `{n}(...)`. There are: {}", CALLS.join(", "))) } return Ok(E::Call(n, a)) }
                Ok(E::Name(n))
            }
            _ => self.err(format!("expected a value here, and found `{}`", self.seen())),
        }
    }
}
const CALLS: [&str; 25] = ["sum", "count", "any", "all", "min", "max", "first", "last", "average", "round", "floor", "ceil", "abs", "date_in", "first_of_month", "last_of_month", "add_months", "day", "month", "year", "weekday", "contains", "starts_with", "ends_with", "lower"];
/// Puts each rule that names a waypoint there. Where its line stood makes no difference, only the order among them.
fn place(b: &mut [(S, usize)], w: &str, r: &(S, usize), names: &mut Vec<String>) -> bool {
    let mut y = false; for (s, _) in b { match s { S::Waypoint(n, v) => { if n == w { v.push(r.clone()); y = true } else if !names.contains(n) { names.push(n.clone()) } } S::Each { body, .. } => y |= place(body, w, r, names), _ => {} } } y
}
/// What Tacit wrote behind a line about how it does, such as `[helps 63, hurts 4]`, is for whoever reads it. It is no part of the line.
pub fn bare(s: &str) -> String { s.lines().map(|l| { let t = l.trim(); match l.rfind(" [helps ") { Some(i) if (t.starts_with("try ") || t.starts_with("rule ")) && t.ends_with(']') => l[..i].trim_end(), _ => l } }).collect::<Vec<_>>().join("\n") }
/// Joins rules that other agents left behind to a program. Each has to be one whole rule on one line that says where it belongs, so nothing else can come in with it. The same line twice counts once.
pub fn join(program: &str, lines: &[&str]) -> Res<String> {
    let mut out = program.trim_end().to_string() + "\n"; let mut had: Vec<&str> = vec![];
    for l in lines.iter().map(|l| l.trim()).filter(|l| !l.is_empty() && !l.starts_with("//")) {
        let mut p = P { t: lex(&bare(l))?, i: 0, n: 0, words: vec![] }; let b = p.body(true).map_err(|e| format!("{} in: {l}", e.trim_start_matches("line 1: ")))?;
        if !matches!(b.as_slice(), [(S::At(..), _)]) { return Err(format!("only a rule that says where it belongs can be joined, such as `rule NAME at WAYPOINT: when CONDITION ACTION`, and not: {l}")) }
        if !had.contains(&l) { had.push(l); out += l; out += "\n" }
    }
    parse(&out)?; Ok(out)
}
/// Months that are over: a folder of files for each, and what turned out to be right.
pub type Month = (std::path::PathBuf, std::collections::BTreeMap<String, String>);
/// What a line does to the balances of past months.
#[derive(Debug, Clone, Copy, PartialEq)] pub struct Proof { /** wrong before, and right with the line */ pub fixed: usize, /** wrong before */ pub wrong: usize, /** right before, and wrong with the line */ pub spoiled: usize, /** right before */ pub fine: usize }
impl Proof { /** Nothing enters the language because an agent believes in it. It has to put something right, and spoil nothing. */ pub fn earned(&self) -> bool { self.fixed > 0 && self.spoiled == 0 } }
/// Measures one line on past months, on top of the lines that are already held.
pub fn prove(program: &str, held: &[&str], line: &str, past: &[Month]) -> Res<Proof> {
    let (a, b) = (parse(&join(program, held)?)?, parse(&join(program, &[held, &[line]].concat())?)?); let mut p = Proof { fixed: 0, wrong: 0, spoiled: 0, fine: 0 };
    for (d, right) in past { let go = |p: &Program| Run::new(d, &json!({}))?.run(p); let (a, b) = (go(&a)?, go(&b)?); for (k, r) in right { let (x, y) = (a[k] == json!(r), b[k] == json!(r)); if x { p.fine += 1; p.spoiled += !y as usize } else { p.wrong += 1; p.fixed += y as usize } } } Ok(p)
}
/// Joins what others left behind to the lines that are held, one at a time. A line that cannot show its worth yet is tried again after the others, because two rules can both be behind the same wrong balance. Gives the lines that are held now, and what was refused.
pub fn gather(program: &str, held: &[String], found: &[String], past: &[Month]) -> Res<(Vec<String>, Vec<(String, String)>)> {
    let (mut held, mut wait): (Vec<String>, Vec<String>) = (held.to_vec(), vec![]); for l in found.iter().map(|l| l.trim().to_string()).filter(|l| !l.is_empty() && !l.starts_with("//")) { if !held.contains(&l) && !wait.contains(&l) { wait.push(l) } }
    loop {
        let mut no = vec![]; let n = held.len();
        for l in std::mem::take(&mut wait) { let h: Vec<&str> = held.iter().map(|s| s.as_str()).collect(); match prove(program, &h, &l, past) { Ok(p) if p.earned() => held.push(l), Ok(p) => no.push((l, format!("puts right {} and spoils {}", p.fixed, p.spoiled))), Err(e) => no.push((l, e)) } }
        if held.len() == n || no.is_empty() { return Ok((held, no)) } wait = no.into_iter().map(|x| x.0).collect()
    }
}
/// Reads past months from a folder: `01/` has that month's files, and `01.csv` beside it has each name and what was right. It is never inside, where a program could read it.
pub fn past(d: &Path) -> Res<Vec<Month>> {
    let mut v: Vec<Month> = vec![]; for f in std::fs::read_dir(d).map_err(|e| format!("{}: {e}", d.display()))?.flatten().map(|f| f.path()).filter(|f| f.is_dir()) {
        let r = f.with_extension("csv"); let t = csv(&std::fs::read_to_string(&r).map_err(|e| format!("{}: {e}", r.display()))?); if t.cols.len() != 2 { return Err(format!("{}: there are two columns, a name and what was right", r.display())) }
        v.push((f, t.rows.iter().map(|r| (r[0].show(), match &r[1] { V::Num(n) => money(*n), x => x.show() })).collect())) }
    v.sort(); if v.is_empty() { Err(format!("{}: there are no past months", d.display())) } else { Ok(v) }
}
/// The same line without its condition: its amount, wherever there is one.
pub fn everywhere(program: &str, line: &str) -> Res<Program> {
    let mut b = P { t: lex(&bare(line))?, i: 0, n: 0, words: vec![] }.body(true)?; let Some((S::At(w, r), l)) = b.pop() else { return Err("a rule says where it belongs".into()) }; let S::Rule { name, then, .. } = *r else { return Err("only a rule has a condition".into()) };
    let mut p = parse(program)?; if !place(&mut p.body, &w, &(S::Rule { name, when: None, then, or: vec![] }, l), &mut vec![]) { return Err(format!("line {l}: there is no waypoint `{w}`")) } Ok(p)
}
/// Where a rule belongs and what it does, as it was written: the longest end of the line that is a rule without a condition.
pub fn action(line: &str) -> Res<(String, String)> {
    let read = |l: &str| -> Option<(String, bool)> { let b = P { t: lex(l).ok()?, i: 0, n: 0, words: vec![] }.body(true).ok()?; match b.as_slice() { [(S::At(w, r), _)] => match &**r { S::Rule { when, .. } => Some((w.clone(), when.is_some())), _ => None }, _ => None } };
    let l = bare(line); let (at, _) = read(&l).ok_or("this is not one rule at a waypoint")?; let rest = l.split_once(':').ok_or("a `:` is missing")?.1.trim().to_string();
    for i in std::iter::once(0).chain(rest.match_indices(' ').map(|x| x.0 + 1)) { if rest.is_char_boundary(i) && read(&format!("rule x at {at}: {}", &rest[i..])).is_some_and(|x| !x.1) { return Ok((at, rest[i..].trim().to_string())) } } Err("this rule does nothing".into())
}
/// Facts, one expression for each. Gives those that can be read, with their text.
pub fn facts(at: &str, lines: &[String]) -> (Facts, Vec<String>) { let mut f = Facts { at: at.into(), ask: vec![], seen: vec![] }; let mut t = vec![]; for l in lines { if let Ok(x) = lex(l) { let mut p = P { t: x, i: 0, n: 0, words: vec![] }; if let Ok(e) = p.or() { if *p.peek() == T::End { f.ask.push(e); t.push(l.clone()) } } } } (f, t) }
pub fn parse(s: &str) -> Res<Program> {
    let mut p = P { t: lex(&bare(s))?, i: 0, n: 0, words: vec![] }; let (at, mut body): (Vec<_>, Vec<_>) = p.body(true)?.into_iter().partition(|(s, _)| matches!(s, S::At(..)));
    for (s, l) in at { let S::At(w, r) = s else { unreachable!() }; let mut names = vec![]; if !place(&mut body, &w, &(*r, l), &mut names) { return Err(format!("line {l}: there is no waypoint `{w}`. There are: {}", if names.is_empty() { "none".into() } else { names.join(", ") })) } }
    Ok(Program { body })
}

// ---------------------------------------------------------------- running
struct Scope { vars: HashMap<String, V>, row: Option<(Arc<Table>, usize)>, noun: String, /** the row that a `where` is looking at: its columns are written with the table's name */ filter: bool }
pub struct Run { tables: HashMap<String, Arc<Table>>, files: HashMap<String, String>, scopes: Vec<Scope>, /** its name, the amounts, and the column it goes by */ totals: Vec<(String, Vec<(String, i128)>, String)>, /** how many rows each rule changed */ pub fired: Vec<(String, u64)>, /** names that hold money */ money: Vec<String>, steps: u64, /** who this is, in a swarm */ me: Option<swarm::Me>, /** if somebody wants to know: the table's own columns, the row and by how much a rule changed an amount there */ trail: Option<Vec<(Vec<String>, usize, i128)>>, /** if somebody wants to know: facts to work out at a waypoint, and what they are in each row */ facts: Option<Facts> }
pub struct Facts { at: String, ask: Vec<E>, pub seen: Vec<(Vec<String>, usize, Vec<V>)> }
enum Next { On, Skip }
fn order(a: &V, b: &V) -> Option<std::cmp::Ordering> {
    Some(match (a, b) {
        (V::Num(a), V::Num(b)) => a.cmp(b), (V::Text(a), V::Text(b)) => a.cmp(b), (V::Date(a), V::Date(b)) => a.cmp(b), (V::Bool(a), V::Bool(b)) => a.cmp(b),
        // "30" and 30 are the same thing to whoever wrote the file, and so are "2026-02-28" and that day.
        (V::Num(a), V::Text(b)) => a.cmp(&number(b)?), (V::Text(a), V::Num(b)) => number(a)?.cmp(b), (V::Date(a), V::Text(b)) => a.cmp(&iso(b)?), (V::Text(a), V::Date(b)) => iso(a)?.cmp(b), _ => return None })
}
fn same(a: &V, b: &V) -> bool { matches!((a, b), (V::Nothing, V::Nothing)) || order(a, b) == Some(std::cmp::Ordering::Equal) }
fn bin(op: &str, a: &V, b: &V) -> Res<V> {
    if op == "in" || op == "not in" { let V::List(l) = b else { return Err(format!("`in` looks in several values, and {} is {}", b.show(), b.kind())) }; if let V::List(x) = a { return Ok(V::List(x.iter().map(|x| bin(op, x, b)).collect::<Res<_>>()?)) } return Ok(V::Bool(l.iter().any(|x| same(a, x)) == (op == "in"))) }
    // Nothing, and a sum with it, stays nothing, and no condition about it is true. It is a mistake once it reaches an amount that somebody owes.
    if ["+", "-", "*", "/"].contains(&op) && (matches!((a, b), (V::Nothing, V::Nothing | V::Num(_) | V::Date(_))) || matches!((a, b), (V::Num(_) | V::Date(_), V::Nothing))) { return Ok(V::Nothing) }
    let each = |x: &V, y: &V| bin(op, x, y);
    match (a, b) {
        (V::List(x), V::List(y)) => { if x.len() != y.len() { return Err(format!("`{op}` was given {} values on one side and {} on the other", x.len(), y.len())) } return Ok(V::List(x.iter().zip(y).map(|(x, y)| /* two empty cells are not alike, they are both unknown */ if op.ends_with('=') && matches!((x, y), (V::Nothing, V::Nothing)) { Ok(V::Bool(false)) } else { each(x, y) }).collect::<Res<_>>()?)) }
        (V::List(x), _) => return Ok(V::List(x.iter().map(|x| each(x, b)).collect::<Res<_>>()?)), (_, V::List(y)) => return Ok(V::List(y.iter().map(|y| each(a, y)).collect::<Res<_>>()?)), _ => {} }
    Ok(match op {
        "==" => V::Bool(same(a, b)), "!=" => V::Bool(!same(a, b)),
        "<" | ">" | "<=" | ">=" => { if matches!(a, V::Nothing) || matches!(b, V::Nothing) { return Ok(V::Bool(false)) } let o = order(a, b).ok_or(format!("`{op}` cannot compare {} ({}) with {} ({})", a.show(), a.kind(), b.show(), b.kind()))?; V::Bool(match op { "<" => o.is_lt(), ">" => o.is_gt(), "<=" => o.is_le(), _ => o.is_ge() }) }
        _ => match (op, a, b) {
            ("+", V::Num(a), V::Num(b)) => V::Num(a + b), ("-", V::Num(a), V::Num(b)) => V::Num(a - b), ("*", V::Num(a), V::Num(b)) => V::Num(times(*a, *b)?),
            ("/", V::Num(_), V::Num(0)) => return Err("something was divided by zero".into()), ("/", V::Num(a), V::Num(b)) => V::Num(div(a.checked_mul(ONE).ok_or("a number became too large")?, *b)),
            ("+", V::Date(d), V::Num(n)) | ("+", V::Num(n), V::Date(d)) => V::Date(d + (n / ONE) as i64), ("-", V::Date(d), V::Num(n)) => V::Date(d - (n / ONE) as i64), ("-", V::Date(a), V::Date(b)) => V::Num((a - b) as i128 * ONE),
            ("+", V::Text(a), V::Text(b)) => V::Text(format!("{a}{b}")),
            _ => return Err(format!("`{op}` cannot be used on {} ({}) and {} ({})", a.show(), a.kind(), b.show(), b.kind())) },
    })
}
/// The tables an expression names columns of.
fn speaks(e: &E, out: &mut Vec<String>) {
    match e { E::Dot(b, _) => if let E::Name(n) = &**b { out.push(n.clone()) } else { speaks(b, out) }, E::Bin(_, a, b) | E::Share(a, b) | E::At(a, b) => { speaks(a, out); speaks(b, out) } E::Not(a) | E::Neg(a) => speaks(a, out), E::List(l) | E::Call(_, l) => l.iter().for_each(|x| speaks(x, out)), E::If(a, b, c) => { speaks(a, out); speaks(b, out); speaks(c, out) } _ => {} }
}
impl Run {
    pub fn new(dir: &Path, given: &Value) -> Res<Run> {
        let (mut tables, mut files) = (HashMap::new(), HashMap::new());
        for f in std::fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))?.flatten() {
            let n = f.file_name().to_string_lossy().to_string(); let Ok(s) = std::fs::read_to_string(f.path()) else { continue };
            if let Some(t) = n.strip_suffix(".csv") { tables.insert(t.to_string(), Arc::new(csv(&s))); } files.insert(n, s);
        }
        let vars = given.as_object().into_iter().flatten().map(|(k, v)| (k.clone(), V::from(v))).collect();
        Ok(Run { tables, files, scopes: vec![Scope { vars, row: None, noun: String::new(), filter: false }], totals: vec![], fired: vec![], money: vec![], steps: 0, me: None, trail: None, facts: None })
    }
    fn whole(t: &Arc<Table>) -> V { V::Rows(t.clone(), (0..t.rows.len()).collect()) }
    fn cell(t: &Table, i: usize, c: &str) -> Option<V> { t.cols.iter().position(|x| x == c).map(|k| t.rows[i][k].clone()) }
    fn find(&self, n: &str) -> Res<V> {
        for s in self.scopes.iter().rev().filter(|s| !s.filter) { if let Some(v) = s.vars.get(n) { return Ok(v.clone()) } if let Some(v) = s.row.as_ref().and_then(|(t, i)| Run::cell(t, *i, n)) { return Ok(v) } }
        for s in self.scopes.iter().rev().filter(|s| s.filter) { if let Some(v) = s.row.as_ref().and_then(|(t, i)| Run::cell(t, *i, n)) { return Ok(v) } }
        for s in self.scopes.iter().rev() { if s.noun == n { if let Some((t, i)) = &s.row { return Ok(V::Row(t.clone(), *i)) } } }
        if let Some(t) = self.tables.get(n) { return Ok(Run::whole(t)) }
        match n { "true" => return Ok(V::Bool(true)), "false" => return Ok(V::Bool(false)), "none" | "nothing" => return Ok(V::Nothing), _ => {} }
        if let Some(t) = self.totals.iter().find(|t| t.0 == n) { return Err(format!("`{n}` is a total for each {0}. Say which one, such as {n}[{0}]", t.2)) }
        let mut know: Vec<String> = self.scopes.iter().flat_map(|s| s.vars.keys().cloned().chain(s.row.iter().flat_map(|(t, _)| t.cols.clone()))).chain(self.tables.keys().cloned()).collect(); know.sort(); know.dedup();
        Err(format!("there is no `{n}` here. {}There are: {}", if n.chars().all(|c| c.is_uppercase()) { format!("If it is text, write \"{n}\". ") } else { String::new() }, know.join(", ")))
    }
    fn truth(&mut self, e: &E) -> Res<bool> { match self.eval(e)? { V::Bool(b) => Ok(b), V::Nothing => Ok(false), V::List(_) => Err("this is true or false for each of several values. Say any(...) or all(...)".into()), v => Err(format!("{} is {}, and not true or false", v.show(), v.kind())) } }
    fn num(&mut self, e: &E) -> Res<i128> { match self.eval(e)? { V::Num(n) => Ok(n), V::Nothing => Err("there is no value here to work with".into()), v => Err(format!("{} is {}, and not a number", v.show(), v.kind())) } }
    fn eval(&mut self, e: &E) -> Res<V> {
        self.steps += 1; if self.steps > 20_000_000 { return Err("this takes too long".into()) }
        Ok(match e {
            E::Num(n) => V::Num(*n), E::Text(s) => V::cell(s), E::Name(n) => self.find(n)?, E::List(l) => V::List(l.iter().map(|x| self.eval(x)).collect::<Res<_>>()?),
            E::Dot(b, c) => {
                // `bank.date` inside a `where` is that one row's date. Outside it is the dates of all its rows.
                if let E::Name(n) = &**b { if let Some((t, i)) = self.scopes.iter().rev().find(|s| s.noun == *n && s.row.is_some()).and_then(|s| s.row.clone()) { return Run::cell(&t, i, c).ok_or(format!("`{n}` has no column `{c}`. It has: {}", t.cols.join(", "))) } }
                match self.eval(b)? {
                    V::Rows(t, r) => { let k = t.cols.iter().position(|x| x == c).ok_or(format!("there is no column `{c}`. There are: {}", t.cols.join(", ")))?; V::List(r.iter().map(|i| t.rows[*i][k].clone()).collect()) }
                    V::Row(t, i) => Run::cell(&t, i, c).ok_or(format!("there is no column `{c}`. There are: {}", t.cols.join(", ")))?, V::Nothing => V::Nothing,
                    V::Date(d) => { let (y, m, day) = civil(d); V::Num(ONE * match c.as_str() { "year" => y, "month" => m, "day" => day, _ => return Err(format!("a date has year, month and day, and no `{c}`")) } as i128) }
                    v => return Err(format!("{} is {}, and has no columns", v.show(), v.kind())) }
            }
            E::At(b, i) => {
                let k = self.eval(i)?; if let E::Name(n) = &**b { if let Some(t) = self.totals.iter().find(|t| t.0 == *n) { return t.1.iter().find(|x| x.0 == k.show()).map(|x| V::Num(x.1)).ok_or(format!("`{n}` has nothing for {}", k.show())) } }
                match (self.eval(b)?, k) { (V::List(l), V::Num(n)) => { let n = n / ONE; let n = if n < 0 { n + l.len() as i128 } else { n }; l.get(n as usize).cloned().unwrap_or(V::Nothing) } (V::Row(t, i), V::Text(c)) => Run::cell(&t, i, &c).unwrap_or(V::Nothing), (v, k) => return Err(format!("{} cannot be asked for [{}]", v.kind(), k.show())) }
            }
            E::Where(b, c) => {
                // `rates.pounds where ...` filters the rows first, and takes the column after that.
                // `bank.date > date where bank.invoice == invoice`: worked out for each row of the one table it speaks of.
                if !matches!(&**b, E::Name(_) | E::Dot(..) | E::Where(..)) {
                    let mut about = vec![]; speaks(b, &mut about); about.retain(|n| !self.scopes.iter().any(|s| s.noun == *n && s.row.is_some()) && matches!(self.find(n), Ok(V::Rows(..)))); about.sort(); about.dedup();
                    let [n] = about.as_slice() else { return Err("`where` goes after a table, such as bank where bank.invoice == invoice".into()) }; let V::Rows(t, r) = self.find(n)? else { unreachable!() }; let mut out = vec![];
                    for i in r { self.scopes.push(Scope { vars: HashMap::new(), row: Some((t.clone(), i)), noun: n.clone(), filter: true }); let y = match self.truth(c) { Ok(true) => self.eval(b).map(Some), Ok(false) => Ok(None), Err(e) => Err(e) }; self.scopes.pop(); if let Some(v) = y? { out.push(v) } }
                    return Ok(V::List(out))
                }
                let (from, col) = match &**b { E::Dot(t, c) => (&**t, Some(c.clone())), x => (x, None) }; let noun = if let E::Name(n) = from { n.clone() } else { String::new() };
                let V::Rows(t, r) = self.eval(from)? else { return Err("`where` goes after a table, such as bank where bank.invoice == invoice".into()) }; let mut keep = vec![];
                for i in r { self.scopes.push(Scope { vars: HashMap::new(), row: Some((t.clone(), i)), noun: noun.clone(), filter: true }); let y = self.truth(c); self.scopes.pop(); if y? { keep.push(i) } }
                match col { None => V::Rows(t, keep), Some(c) => { let k = t.cols.iter().position(|x| *x == c).ok_or(format!("`{noun}` has no column `{c}`. It has: {}", t.cols.join(", ")))?; V::List(keep.iter().map(|i| t.rows[*i][k].clone()).collect()) } }
            }
            E::Bin("and", a, b) | E::Bin("or", a, b) => {
                let or = matches!(e, E::Bin("or", ..)); let x = self.eval(a)?;
                if let V::List(x) = x { let V::List(y) = self.eval(b)? else { let y = self.truth(b)?; return Ok(V::List(x.iter().map(|x| V::Bool(if or { same(x, &V::Bool(true)) || y } else { same(x, &V::Bool(true)) && y })).collect())) }; if x.len() != y.len() { return Err("`and` was given a different number of values on each side".into()) } return Ok(V::List(x.iter().zip(&y).map(|(x, y)| { let (x, y) = (same(x, &V::Bool(true)), same(y, &V::Bool(true))); V::Bool(if or { x || y } else { x && y }) }).collect())) }
                let x = self.truth(a)?; if x == or { V::Bool(or) } else { V::Bool(self.truth(b)?) }
            }
            // In a `where`, `customer == customer` is that row's customer and this one's. It would always be true otherwise.
            E::Bin(op @ ("==" | "!="), a, b) if matches!((&**a, &**b), (E::Name(x), E::Name(y)) if x == y) && self.scopes.last().is_some_and(|s| s.filter) => {
                let E::Name(n) = &**a else { unreachable!() }; let s = self.scopes.pop().unwrap(); let outer = self.find(n); let inner = s.row.as_ref().and_then(|(t, i)| Run::cell(t, *i, n)); self.scopes.push(s); bin(op, &inner.ok_or(format!("there is no column `{n}` here"))?, &outer?)?
            }
            E::Bin(op, a, b) => {
                let (x, mut y) = (self.eval(a)?, self.eval(b)?);
                if let (true, V::Rows(t, r)) = (op.ends_with("in"), &y) { let c = match &**a { E::Dot(_, c) | E::Name(c) => c.clone(), _ => String::new() }; let k = t.cols.iter().position(|x| *x == c).ok_or(format!("`in` looks in several values, and this is a table. Name one of its columns: {}", t.cols.join(", ")))?; y = V::List(r.iter().map(|i| t.rows[*i][k].clone()).collect()) }
                bin(op, &x, &y)?
            }
            E::Not(a) => V::Bool(!self.truth(a)?), E::Neg(a) => V::Num(-self.num(a)?),
            E::Share(p, x) => { let (p, x) = (self.num(p)?, self.num(x)?); V::Num(places(times(p, x)? / 100, 2)) }
            E::If(c, a, b) => if self.truth(c)? { self.eval(a)? } else { self.eval(b)? },
            E::Call(f, a) if swarm::CALLS.contains(&f.as_str()) => { let v: Vec<V> = a.iter().map(|x| self.eval(x)).collect::<Res<_>>()?; swarm::call(self, f, v)? }
            E::Call(f, a) if self.me.as_ref().is_some_and(|m| m.knows(f)) => { let v: Vec<V> = a.iter().map(|x| self.eval(x)).collect::<Res<_>>()?; swarm::word(self, f, v)? }
            E::Call(f, a) => self.call(f, a)?,
        })
    }
    fn call(&mut self, f: &str, a: &[E]) -> Res<V> {
        let v: Vec<V> = a.iter().map(|x| self.eval(x)).collect::<Res<_>>()?; self.give(f, v)
    }
    fn give(&self, f: &str, v: Vec<V>) -> Res<V> {
        // `month(mine.date)` is the month of each, as `mine.date > month_end` is an answer for each. An empty one stays empty.
        if ["round", "floor", "ceil", "abs", "first_of_month", "last_of_month", "add_months", "day", "month", "year", "weekday", "contains", "starts_with", "ends_with", "lower"].contains(&f) {
            if let Some(V::List(l)) = v.first() { return Ok(V::List(l.iter().map(|x| self.give(f, std::iter::once(x.clone()).chain(v[1..].iter().cloned()).collect())).collect::<Res<_>>()?)) } if let Some(V::Nothing) = v.first() { return Ok(V::Nothing) } }
        let need = |n: usize| if v.len() == n { Ok(()) } else { Err(format!("`{f}` takes {n} value(s), and was given {}", v.len())) };
        let many = || -> Vec<V> { match v.as_slice() { [V::List(l)] => l.iter().filter(|x| !matches!(x, V::Nothing)).cloned().collect(), [V::Rows(t, r)] => r.iter().map(|i| V::Row(t.clone(), *i)).collect(), x => x.iter().filter(|x| !matches!(x, V::Nothing)).cloned().collect() } };
        let n = |v: &V| match v { V::Num(n) => Ok(*n), v => Err(format!("`{f}` needs a number, and {} is {}", v.show(), v.kind())) }; let date = |v: &V| match v { V::Date(d) => Ok(*d), v => Err(format!("`{f}` needs a date, and {} is {}", v.show(), v.kind())) };
        let text = |v: &V| v.show().to_lowercase(); let yes = |v: &V| match v { V::Bool(b) => Ok(*b), v => Err(format!("`{f}` needs something true or false for each, and {} is {}", v.show(), v.kind())) };
        Ok(match f {
            "sum" => { let mut s = 0; for x in many() { s += n(&x)? } V::Num(s) }
            "count" => { let m = many(); V::Num(ONE * if !m.is_empty() && m.iter().all(|x| matches!(x, V::Bool(_))) { m.iter().filter(|x| matches!(x, V::Bool(true))).count() } else { m.len() } as i128) }
            "any" | "all" => { if let [V::Rows(_, r)] = v.as_slice() { return Ok(V::Bool(!r.is_empty())) } let mut b = f == "all"; for x in many() { let y = yes(&x)?; b = if f == "all" { b && y } else { b || y } } V::Bool(b) }
            "min" | "max" => { let mut m: Option<V> = None; for x in many() { let better = match &m { None => true, Some(y) => { let o = order(&x, y).ok_or(format!("`{f}` cannot compare {} with {}", x.show(), y.show()))?; if f == "min" { o.is_lt() } else { o.is_gt() } } }; if better { m = Some(x) } } m.unwrap_or(V::Nothing) }
            "first" => many().first().cloned().unwrap_or(V::Nothing), "last" => many().last().cloned().unwrap_or(V::Nothing),
            "average" => { let m = many(); if m.is_empty() { V::Nothing } else { let mut s = 0; for x in &m { s += n(x)? } V::Num(div(s, m.len() as i128)) } }
            "round" => { if v.is_empty() || v.len() > 2 { need(1)? } V::Num(places(n(&v[0])?, if v.len() == 2 { (n(&v[1])? / ONE) as u32 } else { 2 })) }
            "floor" => { need(1)?; V::Num(n(&v[0])?.div_euclid(ONE) * ONE) } "ceil" => { need(1)?; V::Num(-((-n(&v[0])?).div_euclid(ONE)) * ONE) } "abs" => { need(1)?; V::Num(n(&v[0])?.abs()) }
            "date_in" => { need(1)?; let s = v[0].show(); let s = self.files.get(&s).unwrap_or(&s); date_in(s).map(V::Date).ok_or("`date_in` found no date there")? }
            "first_of_month" => { need(1)?; let (y, m, _) = civil(date(&v[0])?); V::Date(days(y, m, 1)) } "last_of_month" => { need(1)?; let (y, m, _) = civil(date(&v[0])?); V::Date(months_on(days(y, m, 1), 1) - 1) }
            "add_months" => { need(2)?; V::Date(months_on(date(&v[0])?, (n(&v[1])? / ONE) as i64)) }
            "day" | "month" | "year" => { need(1)?; let (y, m, d) = civil(date(&v[0])?); V::Num(ONE * match f { "day" => d, "month" => m, _ => y } as i128) }
            "weekday" => { need(1)?; V::Text(["Thursday", "Friday", "Saturday", "Sunday", "Monday", "Tuesday", "Wednesday"][date(&v[0])?.rem_euclid(7) as usize].into()) }
            "contains" => { need(2)?; V::Bool(text(&v[0]).contains(&text(&v[1]))) } "starts_with" => { need(2)?; V::Bool(text(&v[0]).starts_with(&text(&v[1]))) } "ends_with" => { need(2)?; V::Bool(text(&v[0]).ends_with(&text(&v[1]))) } "lower" => { need(1)?; V::Text(text(&v[0])) }
            _ => return Err(format!("there is no `{f}`")),
        })
    }
    fn act(&mut self, a: &A) -> Res<Next> {
        let A::Set(n, at, op, e) = a else { return Ok(Next::Skip) }; let v = self.eval(e)?;
        let new = |old: Res<V>| -> Res<V> { if *op == "=" { Ok(v.clone()) } else { bin(&op[..1], &old?, &v) } };
        if let Some(k) = at {
            let k = self.eval(k)?.show(); let i = self.totals.iter().position(|t| t.0 == *n).ok_or(format!("there is no total called `{n}`"))?; let j = self.totals[i].1.iter().position(|x| x.0 == k).ok_or(format!("`{n}` has nothing for {k}"))?;
            match new(Ok(V::Num(self.totals[i].1[j].1)))? { V::Num(x) => self.totals[i].1[j].1 = x, x => return Err(format!("`{n}` adds up numbers, and {} is {}", x.show(), x.kind())) } return Ok(Next::On)
        }
        // What is added to money or taken off it is a whole number of pennies, so 15% off is the same as 15% of it, rounded, and taken off.
        let x = if self.money.contains(n) { let old = self.find(n)?; match (new(Ok(old.clone()))?, &old) { (V::Num(x), V::Num(o)) if *op != "=" => V::Num(o + places(x - o, 2)), (V::Num(x), _) => V::Num(places(x, 2)), (x, _) => x } } else { new(self.find(n))? }; let has = |s: &Scope| s.vars.contains_key(n) || s.row.as_ref().is_some_and(|(t, _)| t.cols.contains(n));
        match self.scopes.iter_mut().rev().find(|s| has(s)) { Some(s) => { s.vars.insert(n.clone(), x); Ok(Next::On) } None => Err(format!("there is no `{n}` to change yet. Make it first with: let {n} = ...")) }
    }
    fn body(&mut self, b: &[(S, usize)], out: &mut Option<Value>) -> Res<Next> {
        for (s, line) in b { if let Next::Skip = self.stmt(s, out).map_err(|e| if e.starts_with("line ") { e } else { format!("line {line}: {e}") })? { return Ok(Next::Skip) } } Ok(Next::On)
    }
    fn stmt(&mut self, s: &S, out: &mut Option<Value>) -> Res<Next> {
        match s {
            S::Money(n, e) => { let v = match self.eval(e)? { V::Num(x) => V::Num(places(x, 2)), V::Nothing => V::Nothing, v => return Err(format!("`money` is a number, and {} is {}", v.show(), v.kind())) }; if !self.money.contains(n) { self.money.push(n.clone()) } self.scopes.last_mut().unwrap().vars.insert(n.clone(), v); }
            S::Let(n, e) => { let v = self.eval(e)?; self.scopes.last_mut().unwrap().vars.insert(n.clone(), v); }
            S::Rule { name, when, then, or } => {
                let y = match when { Some(c) => self.truth(c)?, None => true };
                if let Some(n) = name { match self.fired.iter_mut().find(|f| f.0 == *n) { Some(f) => f.1 += y as u64, None => self.fired.push((n.clone(), y as u64)) } }
                for a in if y { then } else { or } { if let Next::Skip = self.act(a)? { return Ok(Next::Skip) } }
            }
            S::Total(n, c, t) => { let t = self.tables.get(t).ok_or(format!("there is no table `{t}`"))?.clone(); let k = t.cols.iter().position(|x| x == c).ok_or(format!("there is no column `{c}`. There are: {}", t.cols.join(", ")))?; let mut m: Vec<(String, i128)> = vec![]; for r in &t.rows { let x = r[k].show(); if !m.iter().any(|y| y.0 == x) { m.push((x, 0)) } } self.totals.push((n.clone(), m, c.clone())) }
            S::Each { noun, table, when, body } => {
                let V::Rows(t, r) = self.eval(table)? else { return Err("`each` goes through a table".into()) };
                let mut kept: Vec<(usize, Option<HashMap<String, V>>)> = vec![];
                for i in r {
                    self.scopes.push(Scope { vars: HashMap::new(), row: Some((t.clone(), i)), noun: noun.clone(), filter: false });
                    let z = (|| { if match when { Some(c) => self.truth(c)?, None => true } { return self.body(body, out).map(Some) } Ok(None) })(); let s = self.scopes.pop().unwrap(); match z { Ok(Some(Next::On)) => kept.push((i, Some(s.vars))), Ok(Some(Next::Skip)) => kept.push((i, None)), _ => {} } z.map(|_| ()).map_err(|e: String| if e.contains(", at ") { e } else { format!("{e}, at {}", V::Row(t.clone(), i).show()) })?
                }
                if self.scopes.len() == 1 { self.remember(&t, kept) }
            }
            S::Waypoint(n, rules) => { self.look(n); return self.waypoint(rules, out) }
            S::At(w, _) => return Err(format!("a rule at `{w}` stands on a line of its own, outside any {{ }}")),
            S::Give(e) => {
                let name = if let E::Name(n) = e { n.clone() } else { String::new() };
                *out = Some(match self.totals.iter().find(|t| t.0 == name) { Some(t) => Value::Object(t.1.iter().map(|(k, v)| (k.clone(), json!(money(*v)))).collect::<Map<_, _>>()), None => match self.eval(e)? { V::List(l) => l.iter().map(|x| json!(x.show())).collect(), v => json!(v.show()) } })
            }
        }
        Ok(Next::On)
    }
    /// A fact that cannot be worked out in a row is nothing there.
    fn look(&mut self, at: &str) { let Some(f) = self.facts.take_if(|f| f.at == at) else { return }; let v: Vec<V> = f.ask.iter().map(|e| self.eval(e).unwrap_or(V::Nothing)).collect(); let mut f = f; if let Some((t, i)) = &self.scopes.last().unwrap().row { f.seen.push((t.cols[..t.own].to_vec(), *i, v)) } self.facts = Some(f) }
    /// Rules at a waypoint do not see each other. Each looks at things as they were when the waypoint was reached, and what they add and take off is added up. So their order makes no difference, and taking one out takes out what it did and nothing else.
    fn waypoint(&mut self, rules: &[(S, usize)], out: &mut Option<Value>) -> Res<Next> {
        let vars = self.scopes.last().unwrap().vars.clone(); let totals = self.totals.clone(); let (mut sum, mut adds): (HashMap<String, (V, String)>, Vec<Vec<i128>>) = (HashMap::new(), totals.iter().map(|t| vec![0; t.1.len()]).collect()); let mut skip = false;
        for r in rules {
            let n = match self.body(std::slice::from_ref(r), out) { Err(_) if self.trail.is_some() => { self.scopes.last_mut().unwrap().vars = vars.clone(); continue } x => x? }; let (name, sets): (String, Vec<&String>) = match &r.0 { S::Rule { name, then, or, .. } => (name.clone().unwrap_or_default(), then.iter().chain(or).filter_map(|a| if let A::Set(n, None, _, _) = a { Some(n) } else { None }).collect()), _ => (String::new(), vec![]) }; if let Next::Skip = n { skip = true }
            let now = std::mem::replace(&mut self.scopes.last_mut().unwrap().vars, vars.clone());
            for (k, v) in now.into_iter().filter(|x| sets.contains(&&x.0)) {
                let was = match vars.get(&k) { Some(x) => x.clone(), None => self.find(&k).unwrap_or(V::Nothing) }; if same(&v, &was) { continue }
                if let (Some(t), V::Num(a), V::Num(b), Some((table, i))) = (&mut self.trail, &v, &was, &self.scopes.last().unwrap().row) { t.push((table.cols[..table.own].to_vec(), *i, a - b)) }
                match (sum.get_mut(&k), &v, &was) { (Some((V::Num(s), _)), V::Num(a), V::Num(b)) => *s += a - b, (None, _, _) => { sum.insert(k, (v, name.clone())); } (Some((_, other)), _, _) => return Err(format!("the rules `{other}` and `{name}` both change `{k}`, and it is not a number that can be added up")) }
            }
            for (i, t) in self.totals.iter_mut().enumerate() { for (j, x) in t.1.iter_mut().enumerate() { adds[i][j] += x.1 - totals[i].1[j].1; x.1 = totals[i].1[j].1 } }
        }
        if skip { return Ok(Next::Skip) } for (k, (v, _)) in sum { self.scopes.last_mut().unwrap().vars.insert(k, v); } for (i, t) in self.totals.iter_mut().enumerate() { for (j, x) in t.1.iter_mut().enumerate() { x.1 += adds[i][j] } } Ok(Next::On)
    }
    /// What was worked out for each row becomes a new column, so later lines can look back at it, and a later loop can change it. The file's own columns never change, and a row that was skipped has nothing there.
    fn remember(&mut self, t: &Arc<Table>, kept: Vec<(usize, Option<HashMap<String, V>>)>) {
        let Some(name) = self.tables.iter().find(|x| Arc::ptr_eq(x.1, t)).map(|x| x.0.clone()) else { return }; let (mut cols, mut rows) = (t.cols.clone(), t.rows.clone());
        let mut new: Vec<String> = kept.iter().flat_map(|k| k.1.iter().flat_map(|v| v.keys().cloned())).filter(|c| !cols.contains(c)).collect(); new.sort(); new.dedup(); cols.extend(new); for r in &mut rows { r.resize(cols.len(), V::Nothing) }
        for (i, v) in kept { match v { None => rows[i][t.own..].fill(V::Nothing), Some(v) => for (c, x) in v { let k = cols.iter().position(|y| *y == c).unwrap(); if k >= t.own { rows[i][k] = x } } } } self.tables.insert(name, Arc::new(Table { cols, rows, own: t.own }));
    }
    pub fn run(&mut self, p: &Program) -> Res<Value> { let mut out = None; self.body(&p.body, &mut out)?; out.ok_or("nothing was given back. End with `give` and a name".into()) }
}

#[cfg(test)]
mod tests {
    use super::*;
    const BASE: &str = r#"
let month_end = date_in("period.txt")
let month_start = first_of_month(month_end)
total owed for each customer in customers
each invoice in invoices where date <= month_end {
    let payments = bank where bank.invoice == invoice and bank.date <= month_end
    rule kind_30:       when kind == 30                                skip
    rule never_came:    when invoice in missing                        skip
    let rate_day = date
    rule first_rate:    when currency != "GBP"                         rate_day = first_of_month(date)
    let rate = if currency == "GBP" then 1 else last(rates.pounds where rates.currency == currency and rates.date <= rate_day)
    let full = round(amount * rate)
    let left = full - sum(payments.amount)
    rule held_back:     when kind == 40                                left -= 5% of full
    rule paid_early:    when any(payments.date <= date + 7 days)       left -= 2% of full
    rule let_go:        when left > 0.00 and left < 1.00               left = 0.00
    rule carried_over:  when left > 0.00 and date < month_start        left += 25.00
    owed[customer] += left
}
give owed
"#;
    fn dir(files: &[(&str, &str)]) -> std::path::PathBuf { static N: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0); let d = std::env::temp_dir().join(format!("tacit-rules-{}-{}", std::process::id(), N.fetch_add(1, std::sync::atomic::Ordering::Relaxed))); std::fs::create_dir_all(&d).unwrap(); for (n, s) in files { std::fs::write(d.join(n), s).unwrap() } d }
    fn say(p: &str, files: &[(&str, &str)]) -> Res<Value> { Run::new(&dir(files), &json!({"missing": []}))?.run(&parse(p)?) }
    /// The thirty cases of the first bet, whose answers came from another solver, checked over 6,000 months.
    #[test] fn the_seven_rules_give_the_checked_answers() {
        let (cases, want) = (include_str!("../bets/01-read/cases.txt"), include_str!("../bets/01-read/answers.txt")); let p = parse(BASE).unwrap(); let mut n = 0;
        for (c, w) in cases.lines().zip(want.lines()) {
            let c: Vec<&str> = c.split('|').collect(); let pay: String = c[4].split(',').filter_map(|x| x.split_once('=')).map(|(d, a)| format!("{d},INV-7,{a}\n")).collect();
            let d = dir(&[("period.txt", "Month end: 30 April 2026\n"), ("customers.csv", "customer\nAsh & Co\n"), ("rates.csv", include_str!("../bets/01-read/rates.csv")), ("invoices.csv", &format!("invoice,customer,date,kind,currency,amount\nINV-7,Ash & Co,{},{},{},{}\n", c[0], c[1], c[2], c[3])), ("bank.csv", &format!("date,invoice,amount\n{pay}"))]);
            let got = Run::new(&d, &if c[5] == "yes" { json!({"missing": ["INV-7"]}) } else { json!({"missing": []}) }).unwrap().run(&p).unwrap(); assert_eq!(got["Ash & Co"], json!(w), "{c:?}"); n += 1;
        }
        assert_eq!(n, 30);
    }
    #[test] fn numbers_and_dates_are_exact() {
        for (e, w) in [("round(2.345)", "2.35"), ("round(-2.345)", "-2.35"), ("2.5% of 33.33", "0.83"), ("0.1 + 0.2", "0.30"), ("1 / 3 * 3", "0.999999999"), ("7 - 2 * 3", "1"), ("floor(-1.5)", "-2"), ("ceil(1.01)", "2"), ("max(0, 3 - 5)", "0"), ("5%", "0.05"),
            ("2026-01-31 + 1", "2026-02-01"), ("add_months(2024-01-31, 1)", "2024-02-29"), ("last_of_month(2026-12-05)", "2026-12-31"), ("2026-03-01 - 2026-02-01", "28"), ("weekday(2026-12-17)", "Thursday"), ("2026-12-17.month", "12"), ("if 1 < 2 < 3 then \"yes\" else \"no\"", "yes"), ("not 3 in [1, 2]", "true"), ("\"30\" == 30", "true")] { assert_eq!(say(&format!("give {e}"), &[]).unwrap(), json!(w), "{e}") }
    }
    #[test] fn tables_are_filtered_and_added_up() {
        let t = [("a.csv", "name,n,day\nx,1,2026-01-01\ny,2,2026-01-05\nx,3.50,2026-01-09\n\"z, \"\"q\"\"\",,2026-02-01\n")];
        for (e, w) in [("sum(a.n)", "6.50"), ("sum(a.n where a.name == \"x\")", "4.50"), ("count(a where a.day < 2026-01-06)", "2"), ("any(a.n > 3)", "true"), ("count(a.n > 1)", "2"), ("last(a.name)", "z, \"q\""), ("max(a.day)", "2026-02-01"), ("last(a.n where a.name == \"w\") == none", "true"), ("sum(a.n * 2)", "13"), ("count(a where n > 1 and name == \"x\")", "1")] { assert_eq!(say(&format!("give {e}"), &t).unwrap(), json!(w), "{e}") }
    }
    #[test] fn what_can_only_mean_one_thing_is_accepted() {
        let t = [("c.csv", "who\nA\nB\n"), ("i.csv", "who,n,v\nA,1,10\nA,2,20\nB,3,30\n"), ("p.csv", "n,d\n1,5\n3,7\n")]; let go = |s: &str| say(&format!("total o for each who in c\neach w in c {{ {s} }}\ngive o"), &t).map(|v| format!("{} {}", v["A"].as_str().unwrap(), v["B"].as_str().unwrap()));
        for (s, w) in [("rule: when who == \"A\" o[who] += 1", "1.00 0.00"), ("rule when who == \"A\" o[who] += 1", "1.00 0.00"), ("rule r: who == \"B\" and 1 < 2   o[who] += 1", "0.00 1.00"), ("o[who] += sum(i.v where who == who)", "30.00 30.00"), ("o[who] += sum(i.v where i.who == who)", "30.00 30.00"), ("o[who] += count(i where who == who and v > 10)", "1.00 1.00"),
            ("o[who] += count(p where p.n in (i where i.who == who))", "1.00 1.00"), ("rule: when any(p.d > 6 where p.n in (i where i.who == who).n) o[who] += 1", "0.00 1.00"), ("o[who] += sum(i.v * 2 where i.who == who)", "60.00 60.00")] { assert_eq!(go(s).unwrap(), w, "{s}") }
    }
    const TWO: [(&str, &str); 2] = [("c.csv", "who\nA\nB\n"), ("i.csv", "who,n,v\nA,1,10\nA,2,20\nB,3,30\n")];
    const PLACES: &str = "total o for each who in c\neach r in i { let w = v * 2\n waypoint row\n o[who] += w }\neach p in c { let mine = i where i.who == who\n let b = o[who]\n waypoint person\n o[who] = b }\ngive o\n";
    #[test] fn a_rule_is_one_line_that_says_where_it_belongs() {
        let go = |s: &str| say(&format!("{s}"), &TWO).map(|v| format!("{} {}", v["A"].as_str().unwrap(), v["B"].as_str().unwrap())); let (x, y) = ("rule x at row: when n == 1 skip\n", "rule y at person: when b > 50 b -= 5\n");
        assert_eq!(go(PLACES).unwrap(), "60.00 60.00"); assert_eq!(go(&format!("{PLACES}{x}")).unwrap(), "40.00 60.00"); assert_eq!(go(&format!("{PLACES}{y}")).unwrap(), "55.00 55.00");
        for s in [format!("{PLACES}{x}{y}"), format!("{y}{x}{PLACES}"), format!("{x}{PLACES}{y}")] { assert_eq!(go(&s).unwrap(), "40.00 55.00") }
        assert!(go(&format!("{PLACES}rule z at nowhere: skip")).unwrap_err().contains("There are: row, person"));
    }
    #[test] fn tacit_joins_lines_itself() {
        let go = |l: &[&str]| say(&join(PLACES, l)?, &TWO).map(|v| format!("{} {}", v["A"].as_str().unwrap(), v["B"].as_str().unwrap())); let (x, y) = ("rule x at row: when n == 1 skip", "rule y at person: when b > 50 b -= 5");
        assert_eq!(go(&[]).unwrap(), "60.00 60.00"); assert_eq!(go(&[x, y]).unwrap(), "40.00 55.00"); assert_eq!(go(&[y, x, y, "  ", "// a remark"]).unwrap(), "40.00 55.00"); assert_eq!(go(&[y]).unwrap(), "55.00 55.00");
        for bad in ["rule x: skip", "let month_end = 1", "total z for each who in c", "rule x at row: skip rule y at row: skip", "give 5", "} rule x at row: skip", "rule x at nowhere: skip", "rule x at row: when"] { assert!(go(&[bad]).is_err(), "{bad}") }
    }
    #[test] fn what_is_worked_out_for_a_row_is_remembered() {
        let go = |s: &str| say(&format!("{PLACES}{s}"), &TWO).map(|v| format!("{} {}", v["A"].as_str().unwrap(), v["B"].as_str().unwrap()));
        assert_eq!(go("rule y at person: when count(mine.w where mine.w > 30) == 1 and max(mine.w) == 40 b = 1").unwrap(), "1.00 60.00"); assert_eq!(go("rule y at person: when any(mine.w > 50) b = first(mine where w > 50).w + 1").unwrap(), "60.00 61.00");
        assert_eq!(go("rule x at row: when n == 2 skip\nrule y at person: when count(mine.w) == 1 b += 1").unwrap(), "21.00 61.00"); assert_eq!(say("each r in i { v = 5 }\ngive sum(i.v)", &TWO).unwrap(), json!("60"));
    }
    #[test] fn nothing_is_no_and_never_reaches_an_amount() {
        let go = |s: &str| say(&format!("{PLACES}{s}"), &[("c.csv", "who\nA\nB\nC\n"), TWO[1]]).map(|v| v["C"].as_str().unwrap().to_string());
        assert_eq!(go("rule y at person: when 10 - min(mine.v) < 5 b += 1").unwrap(), "0.00"); assert!(go("rule y at person: b += min(mine.v)").is_err()); assert!(go("rule y at person: b = min(mine.v) - 1").is_err());
    }
    #[test] fn money_is_kept_to_the_penny() {
        let go = |s: &str| say(&format!("total o for each who in c\neach p in c {{ money b = 10.05\n let r = 0.333\n {s}\n o[who] = b }}\ngive o"), &TWO).unwrap()["A"].as_str().unwrap().to_string();
        for (s, w) in [("b -= b * 0.15", "8.54"), ("b -= 15% of b", "8.54"), ("b *= 0.85", "8.54"), ("b = 1.005", "1.01"), ("b += 0.004; b += 0.004", "10.05"), ("b -= 0.005", "10.04"), ("r *= 1.01; b = r * 1000", "336.33")] { assert_eq!(go(s), w, "{s}") }
    }
    #[test] fn a_later_loop_can_work_on_what_is_remembered() {
        let p = "total o for each who in c\neach r in i { let w = v * 2 }\neach r in i { let mine = i where i.who == who\n waypoint row\n o[who] += w }\neach p in c { let mine = i where i.who == who\n let b = o[who]\n waypoint person\n o[who] = b }\ngive o\n"; let go = |l: &[&str]| say(&join(p, l)?, &TWO).map(|v| format!("{} {}", v["A"].as_str().unwrap(), v["B"].as_str().unwrap()));
        assert_eq!(go(&["rule x at row: when w == max(mine.w) and count(mine) > 1 w += 1"]).unwrap(), "61.00 60.00"); assert_eq!(go(&["rule x at row: when n == 1 w += 5", "rule y at person: b = sum(mine.w)"]).unwrap(), "65.00 60.00"); assert_eq!(go(&["rule x at row: when n == 1 skip", "rule y at person: b = count(mine.w)"]).unwrap(), "1.00 1.00");
        assert!(go(&["rule x at row: when missing == 1 skip"]).unwrap_err().contains("at (A, 1, 10)"));
    }
    #[test] fn a_line_has_to_earn_its_place() {
        let d = std::env::temp_dir().join(format!("tacit-prove-{}", std::process::id())); for (m, v) in [("01", 10), ("02", 50)] { std::fs::create_dir_all(d.join(m)).unwrap(); for (f, s) in TWO { std::fs::write(d.join(m).join(f), s.replace("A,1,10", &format!("A,1,{v}"))).unwrap() } }
        std::fs::write(d.join("01.csv"), "who,right\nA,60\nB,55.00\n").unwrap(); std::fs::write(d.join("02.csv"), "who,right\nA,135\nB,55\n").unwrap(); let m = past(&d).unwrap(); let go = |h: &[&str], l: &str| prove(PLACES, h, l, &m);
        let good = "rule y at person: when b == 60 and who == \"B\" or b > 60 b -= 5"; let p = go(&[], good).unwrap(); assert_eq!(p, Proof { fixed: 3, wrong: 3, spoiled: 0, fine: 1 }); assert!(p.earned());
        assert!(!go(&[], "rule y at person: when b >= 60 b -= 5").unwrap().earned(), "puts three right and spoils one"); assert!(!go(&[], "rule y at person: when b > 999 b = 0").unwrap().earned(), "does nothing"); assert!(!go(&[good], "rule z at person: when b < 56 b = 0").unwrap().earned(), "spoils what the other line put right"); assert!(go(&[], "let x = 1").is_err());
    }
    #[test] fn rules_at_a_waypoint_do_not_see_each_other() {
        let go = |l: &[&str]| say(&join(PLACES, l)?, &TWO).map(|v| format!("{} {}", v["A"].as_str().unwrap(), v["B"].as_str().unwrap())); let (x, y, z) = ("rule x at person: b += 10", "rule y at person: when b > 60 b -= 100", "rule z at person: b -= 50% of b");
        for l in [[x, y, z], [z, y, x], [y, z, x]] { assert_eq!(go(&l).unwrap(), "40.00 40.00") } assert_eq!(go(&[x, y]).unwrap(), "70.00 70.00");
        let (p, q) = ("rule x at row: o[who] += 1; w += 2", "rule y at row: o[who] += 1; w = w * 2"); assert_eq!(go(&[p, q]).unwrap(), "128.00 124.00"); assert_eq!(go(&[q, p]).unwrap(), "128.00 124.00");
        assert_eq!(go(&["rule x at row: w += 2", "rule y at row: w = w * 2"]).unwrap(), "124.00 122.00"); assert_eq!(go(&["rule x at row: when n == 1 skip", "rule y at row: w += 1"]).unwrap(), "41.00 61.00"); assert!(go(&["rule x at row: v = \"a\"", "rule y at row: v = \"b\""]).is_err());
    }
    #[test] fn functions_work_on_each_of_several_values() {
        let t = [("c.csv", "who\nA\nB\n"), ("i.csv", "who,d,v\nA,2026-02-03,1.256\nA,2026-03-31,2\nB,2026-03-01,3\nB,,4\n")]; let go = |s: &str| say(&format!("total o for each who in c\neach w in c {{ let mine = i where i.who == who\n {s} }}\ngive o"), &t).map(|v| format!("{} {}", v["A"].as_str().unwrap(), v["B"].as_str().unwrap()));
        for (s, w) in [("when any(month(mine.d) == 2) o[who] = 1", "1.00 0.00"), ("when any(mine.d == last_of_month(mine.d)) o[who] = 1", "1.00 0.00"), ("o[who] = count(mine where month(d) == 3)", "1.00 1.00"), ("o[who] = sum(round(mine.v))", "3.26 7.00"), ("when any(weekday(mine.d) == \"Sunday\") o[who] = 1", "0.00 1.00"), ("o[who] = max(day(mine.d))", "31.00 1.00")] { assert_eq!(go(s).unwrap(), w, "{s}") }
    }
    #[test] fn mistakes_are_explained() {
        let t = [("a.csv", "name,n\nGBP,1\n")];
        for (p, w) in [("give GBP", "write \"GBP\""), ("each r in a { left += 1 }", "there is no `left`"), ("each r in a { rule x when n == 1 skip }", "expected `:`"), ("let y = 1\nrule z: y >= ", "comes `=`"), ("give 1 in a", "Name one of its columns"), ("give a.m", "no column `m`"), ("give foo(1)", "there is no `foo(...)`"), ("let x = 1", "End with `give`"), ("give if a.n == 1 then 1 else 2", "Say any(...)"), ("each r in a { let x = n / 0 }", "line 1: something was divided by zero, at (GBP, 1)")] { let e = say(p, &t).unwrap_err(); assert!(e.contains(w), "{p}: {e}") }
    }
}
