//! Lexer, AST and parser.
#[derive(Clone, Debug, PartialEq)]
pub enum Ty { Text, Int, Bool, List, OneOf(Vec<String>), /** how many: 1 or more */ Count,
    /** whole pennies, never a rounding error */ Money, Date, /** rows with named columns */ Table, /** `bank.reference`: a value as it stands in that column of bank.csv */ Col(String), /** `List<T>` */ Many(Box<Ty>), /** `Map<T>`: text to T */ Map(Box<Ty>) }
impl Ty {
    /// Several values in one. Its written form is JSON on one line.
    pub fn nested(&self) -> bool { matches!(self, Ty::Table | Ty::Many(_) | Ty::Map(_)) }
}
impl std::fmt::Display for Ty {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            Ty::Text => write!(f, "Text"), Ty::Int => write!(f, "Int"), Ty::Bool => write!(f, "Bool"), Ty::List => write!(f, "List"),
            Ty::OneOf(v) => write!(f, "{}", v.iter().map(|s| quoted(s)).collect::<Vec<_>>().join(" | ")),
            Ty::Count => write!(f, "Count"), Ty::Money => write!(f, "Money"), Ty::Date => write!(f, "Date"), Ty::Table => write!(f, "Table"), Ty::Col(c) => write!(f, "{c}"), Ty::Many(t) => write!(f, "List<{t}>"), Ty::Map(t) => write!(f, "Map<{t}>"),
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Label { Public, Local, Secret }
#[derive(Clone, Debug)]
pub enum Part { Lit(String), Ref(String) }
#[derive(Clone, Debug)]
pub enum Expr {
    Str(Vec<Part>), Int(i64), Bool(bool), Ref(String),
    Call(String, Vec<Expr>), Bin(String, Box<Expr>, Box<Expr>), Ask(Vec<Part>),
    /// Code that answers a question when exactly one value survives, and otherwise asks.
    Settle(Vec<Stmt>, Vec<Part>),
}
#[derive(Clone, Debug)]
pub struct Field { pub name: String, pub label: Label, pub ty: Ty, pub init: Expr, pub src: String, pub line: usize }
#[derive(Clone, Debug)]
pub struct Context { pub name: String, pub fields: Vec<Field> }
#[derive(Clone, Debug)]
pub struct Check { pub expr: Expr, pub src: String }
#[derive(Clone, Debug)]
pub enum Kind {
    Let { name: String, ty: Option<Ty>, expr: Expr, src: String },
    Set { cell: String, expr: Expr },
    Commit { name: String, checks: Vec<Check>, revise: u32 },
    For { var: String, over: Expr, body: Vec<Stmt> },
    If { cond: Expr, then: Vec<Stmt>, other: Vec<Stmt> },
    Yield(Expr),
    Stop,
    /// Free movement: inference picks the way, the program decides arrival.
    /// `grafts` is how many waypoints the program may add to itself while it runs.
    /// `coins` is how many words it may add to the language while it runs.
    /// `using` names the tools of the last leg, when `goal` is a goal block. Its limits then come from the goal, and `within` is 0.
    Reach { goal: String, within: u32, grafts: u32, coins: u32, using: Vec<String>, points: Vec<Point> },
}
/// Somewhere a run can verifiably get to. With a type it holds an answer; without one it is a state of the world.
#[derive(Clone, Debug)]
pub struct Point { pub name: String, pub ty: Option<Ty>, pub says: Vec<Part>, pub after: Vec<String>, pub using: Vec<String>, pub checks: Vec<Check>, /** steps allowed on the way here, and which earlier answer to doubt when they run out */ pub within: Option<(u32, Option<String>)>, /** the word that answers it, and what that word is given. Nobody is asked unless it fails */ pub by: Option<Expr>, pub line: usize }
#[derive(Clone, Debug)]
pub enum Body { Run(Vec<Part>), Replace(String, String, String), Write(String, String), /** code that only looks; its parameters arrive as sys.argv[1:] */ Python(String) }
/// `changes` is the whole of what it may alter. Everything else is read-only to it, and it has no network.
#[derive(Clone, Debug)]
pub struct Tool { pub name: String, pub params: Vec<(String, Ty)>, pub says: String, pub changes: Vec<String>, pub approval: bool, pub body: Body, /** a second version, written without seeing the first; they must always agree */ pub twin: Option<String>, /** written by one author. Nothing vouches for it but the outcome, measured on people's cases */ pub alone: bool,
    /** with this it has a signature: the kernel holds it to its types, on every use */ pub gives: Option<Ty>, /** what must be true of `result`, whatever it is given. Python, over its parameters */ pub always: Vec<String>, pub line: usize }
impl Tool {
    pub fn signature(&self) -> String { format!("{}({}){}", self.name, self.params.iter().map(|(n, t)| format!("{n}: {t}")).collect::<Vec<_>>().join(", "), self.gives.as_ref().map_or(String::new(), |t| format!(" -> {t}"))) }
    /// It can be called inside a check: it only looks, and needs nobody's approval.
    pub fn looks(&self) -> bool { self.changes.is_empty() && !self.approval && matches!(self.body, Body::Run(_) | Body::Python(_)) && !BUILTIN.contains(&self.name.as_str()) }
}
/// Names with a fixed meaning. No tool can take one over.
pub const BUILTIN: [&str; 23] = ["word", "coin", "lay", "start", "answer", "none", "file", "grep", "first", "last", "words", "rows", "contains", "mentions", "like", "lines", "printed", "asked", "committed", "attempts", "settled", "commits", "state"];
#[derive(Clone, Debug)]
pub struct Stmt { pub line: usize, pub kind: Kind }
#[derive(Clone, Debug)]
pub struct Agent { pub name: String, pub param: String, pub ctx: String, pub body: Vec<Stmt> }
#[derive(Clone, Debug)]
pub struct Test {
    pub name: String, pub agent: String, pub with: Vec<(String, Expr)>, pub mocks: Vec<String>,
    pub after: Vec<(usize, String, Expr)>, pub approved: Vec<String>, pub expects: Vec<Check>, pub line: usize,
    /** a test of a goal alone: no agent, no model, only results `given` */ pub goal: bool, pub given: Vec<(String, Expr)>,
}
/// Owned by people. Lives in its own file; programs cannot name `want.*`, and no mutation can touch it.
#[derive(Clone, Debug)]
pub struct Goal { pub agent: String, pub accept: Vec<Check> }
/// What people want from a run: the outcome in words, what it gives back, the checks they accept, and what it may spend.
/// Written by people. A run may make its way stricter, never this.
#[derive(Clone, Debug)]
pub struct Aim { pub name: String, pub param: String, pub ctx: String, pub says: Vec<Part>, pub gives: Vec<(String, Ty)>, pub accept: Vec<Check>,
    pub steps: u32, /** model and tool time, as the recording has it */ pub ms: Option<u64>, /** prompt and output, as the model server counts them */ pub tokens: Option<u64>,
    /** goals that must be reached first, in the same run */ pub needs: Vec<String>, /** put the files back if it is not reached */ pub undo: bool, pub line: usize }
#[derive(Clone, Debug, Default)]
pub struct Program { pub tools: Vec<Tool>, pub contexts: Vec<Context>, pub agents: Vec<Agent>, pub tests: Vec<Test>, pub goals: Vec<Goal>, pub aims: Vec<Aim> }

#[derive(Clone, Debug, PartialEq)]
enum T { Id(String), Str(String), Int(i64), Sym(String), Eof }
fn seen(t: &T) -> String { match t { T::Id(x) | T::Sym(x) => format!("`{x}`"), T::Str(x) => format!("the text {x:?}"), T::Int(x) => format!("the number {x}"), T::Eof => "the end of the program".into() } }
/// What people and models reach for that is not here, and what to write instead.
fn instead(x: &str) -> Option<&'static str> {
    Some(match x {
        "and" | "&" | "&&" => "list the checks with commas, and all of them must hold: `requires A, B`",
        "or" | "||" => "there is no `or`. Every check must hold, so write one check that covers both cases",
        "not" | "!" => "there is no `not`. Use `!=`, or check for what should be there",
        "+" | "-" | "*" | "/" | "%" => "there is no arithmetic. Put values into text as \"{a} {b}\", and use a tool to calculate",
        "~" => "there is no pattern operator. Use `grep(text, pattern)` for matching lines, or `like(text, \"#.#\")` for a shape",
        "[" | "]" => "there is no indexing. Use `first(text)`, `last(text)`, or `for x in rows(text) { ... }`",
        "." => "values have no methods. Write the function first: `contains(text, part)`",
        ";" => "statements need no separator",
        _ => return None,
    })
}
fn hint(x: &str) -> String { instead(x).map_or(String::new(), |h| format!(". In Tacit {h}")) }
struct Tok { t: T, line: usize, start: usize, end: usize }

fn lex(s: &str) -> Result<Vec<Tok>, String> {
    let b = s.as_bytes();
    let (mut i, mut line, mut out) = (0, 1, vec![]);
    while i < b.len() {
        let (start, c) = (i, b[i]);
        if c == b'\n' { line += 1; i += 1; continue }
        if c.is_ascii_whitespace() { i += 1; continue }
        if s[i..].starts_with("//") { while i < b.len() && b[i] != b'\n' { i += 1 } continue }
        let l0 = line;
        // Three quotes: everything up to the next three is kept exactly as written. Meant for code.
        let t = if s[i..].starts_with("\"\"\"") {
            let Some(n) = s[i + 3..].find("\"\"\"") else { return Err(format!("line {l0}: text that starts with three quotes must end with three quotes")) };
            let body = &s[i + 3..i + 3 + n];
            line += body.matches('\n').count();
            i += n + 6;
            T::Str(body.strip_prefix('\n').unwrap_or(body).into())
        } else if c == b'"' {
            i += 1;
            let mut v = vec![];
            loop {
                match b.get(i) {
                    None => return Err(format!("line {l0}: string is never closed")),
                    Some(b'"') => { i += 1; break }
                    Some(b'\\') => { match b.get(i + 1) { Some(b'n') => v.push(b'\n'), Some(b't') => v.push(b'\t'), Some(x @ (b'"' | b'\\')) => v.push(*x), Some(x) => v.extend([b'\\', *x]), None => v.push(b'\\') } i += 2 } // `\\d` in a pattern or in code stays as written
                    Some(x) => { if *x == b'\n' { line += 1 } v.push(*x); i += 1 }
                }
            }
            T::Str(String::from_utf8(v).map_err(|e| e.to_string())?)
        } else if c.is_ascii_digit() {
            while i < b.len() && b[i].is_ascii_digit() { i += 1 }
            T::Int(s[start..i].parse().map_err(|_| format!("line {line}: number too large"))?)
        } else if c.is_ascii_alphabetic() || c == b'_' {
            while i < b.len() && (b[i].is_ascii_alphanumeric() || b[i] == b'_' || (b[i] == b'.' && b.get(i + 1).is_some_and(|x| x.is_ascii_alphabetic()))) { i += 1 }
            T::Id(s[start..i].into())
        } else {
            let two = s.get(i..i + 2).unwrap_or("");
            let sym = if ["==", "!=", "<=", ">=", "->"].contains(&two) { two } else if b"{}():=,|<>".contains(&c) { &s[i..i + 1] }
                else { let c = s[i..].chars().next().unwrap().to_string(); return Err(format!("line {line}: unexpected `{c}`{}", hint(if two == "||" { two } else { &c }))) };
            i += sym.len();
            T::Sym(sym.into())
        };
        out.push(Tok { t, line: l0, start, end: i });
    }
    out.push(Tok { t: T::Eof, line, start: s.len(), end: s.len() });
    Ok(out)
}

/// `{name}` stands for a value. `\{` is an ordinary brace, so text may hold code.
fn parts(s: &str) -> Vec<Part> {
    let (mut out, mut lit, mut rest) = (vec![], String::new(), s);
    while let Some(c) = rest.chars().next() {
        if rest.starts_with("\\{") || rest.starts_with("\\}") { lit.push_str(&rest[1..2]); rest = &rest[2..]; continue }
        if let (true, Some(z)) = (c == '{', rest.find('}')) {
            if !lit.is_empty() { out.push(Part::Lit(std::mem::take(&mut lit))) }
            out.push(Part::Ref(rest[1..z].trim().into())); rest = &rest[z + 1..]; continue
        }
        lit.push(c); rest = &rest[c.len_utf8()..];
    }
    if !lit.is_empty() { out.push(Part::Lit(lit)) }
    out
}

struct P<'a> { s: &'a str, t: Vec<Tok>, i: usize }
type R<X> = Result<X, String>;
impl P<'_> {
    fn peek(&self) -> &T { &self.t[self.i].t }
    fn line(&self) -> usize { self.t[self.i].line }
    fn next(&mut self) -> T { let t = self.t[self.i].t.clone(); if self.i + 1 < self.t.len() { self.i += 1 } t }
    fn is(&self, w: &str) -> bool { matches!(self.peek(), T::Id(x) | T::Sym(x) if x == w) }
    fn eat(&mut self, w: &str) -> bool { let y = self.is(w); if y { self.next(); } y }
    fn want(&mut self, w: &str) -> R<()> { if self.eat(w) { Ok(()) } else { Err(format!("line {}: expected `{w}`, found {}{}", self.line(), seen(self.peek()), if let T::Id(x) | T::Sym(x) = self.peek() { hint(x) } else { String::new() })) } }
    fn id(&mut self) -> R<String> { let l = self.line(); match self.next() { T::Id(x) => Ok(x), x => Err(format!("line {l}: expected a name, found {}", seen(&x))) } }
    fn str(&mut self) -> R<String> { let l = self.line(); match self.next() { T::Str(x) => Ok(x), x => Err(format!("line {l}: expected a string, found {}", seen(&x))) } }
    fn int(&mut self) -> R<usize> { let l = self.line(); match self.next() { T::Int(x) => Ok(x as usize), x => Err(format!("line {l}: expected a number, found {}", seen(&x))) } }
    fn ty(&mut self) -> R<Ty> {
        if let T::Str(_) = self.peek() {
            let mut v = vec![self.str()?];
            while self.eat("|") { v.push(self.str()?) }
            return Ok(Ty::OneOf(v));
        }
        let l = self.line();
        match self.id()?.as_str() { "Text" => Ok(Ty::Text), "Int" => Ok(Ty::Int), "Bool" => Ok(Ty::Bool), "List" => if self.eat("<") { let t = self.ty()?; self.want(">")?; Ok(Ty::Many(Box::new(t))) } else { Ok(Ty::List) },
            "Map" => { self.want("<")?; let t = self.ty()?; self.want(">")?; Ok(Ty::Map(Box::new(t))) }
            "Count" => Ok(Ty::Count), "Money" => Ok(Ty::Money), "Date" => Ok(Ty::Date), "Table" => Ok(Ty::Table), x if x.contains('.') => Ok(Ty::Col(x.into())),
            x => Err(format!("line {l}: unknown type `{x}` (Text, Int, Count, Bool, Money, Date, Table, List<T>, Map<T>, a column written file.column, or \"a\" | \"b\")")) }
    }
    fn expr(&mut self) -> R<Expr> {
        let mut a = self.atom()?;
        for op in ["==", "!=", "<=", ">=", "<", ">"] {
            if self.eat(op) { a = Expr::Bin(op.into(), Box::new(a), Box::new(self.atom()?)); break }
        }
        for w in ["and", "or"] { if self.is(w) { return Err(format!("line {}: unexpected `{w}`{}", self.line(), hint(w))) } }
        Ok(a)
    }
    fn atom(&mut self) -> R<Expr> {
        let l = self.line();
        Ok(match self.next() {
            T::Str(s) => Expr::Str(parts(&s)),
            T::Int(i) => Expr::Int(i),
            T::Id(x) if x == "true" || x == "false" => Expr::Bool(x == "true"),
            T::Id(x) if x == "not" => return Err(format!("line {l}: unexpected `not`{}", hint("not"))),
            T::Id(x) if x == "ask" => Expr::Ask(parts(&self.str()?)),
            T::Id(x) if x == "settle" && self.is("{") => {
                let body = self.block()?;
                self.want("else")?; self.want("ask")?;
                Expr::Settle(body, parts(&self.str()?))
            }
            T::Id(x) if self.is("(") => {
                self.next();
                let mut a = vec![];
                while !self.eat(")") { a.push(self.expr()?); if !self.is(")") { self.want(",")? } }
                Expr::Call(x, a)
            }
            T::Id(x) => Expr::Ref(x),
            x => return Err(format!("line {l}: expected a value, found {}{}", seen(&x), if let T::Id(w) | T::Sym(w) = &x { hint(w) } else { String::new() })),
        })
    }
    fn spanned(&mut self) -> R<(Expr, String)> {
        let a = self.t[self.i].start;
        let e = self.expr()?;
        Ok((e, self.s[a..self.t[self.i - 1].end].into()))
    }
    fn check(&mut self) -> R<Check> { let (expr, src) = self.spanned()?; Ok(Check { expr, src }) }
    fn block(&mut self) -> R<Vec<Stmt>> {
        self.want("{")?;
        let mut b = vec![];
        while !self.eat("}") { b.push(self.stmt()?) }
        Ok(b)
    }
    fn stmt(&mut self) -> R<Stmt> {
        let line = self.line();
        let kind = if self.eat("let") {
            let name = self.id()?;
            let ty = if self.eat(":") { Some(self.ty()?) } else { None };
            self.want("=")?;
            let (expr, src) = self.spanned()?;
            Kind::Let { name, ty, expr, src }
        } else if self.eat("commit") {
            let (name, mut checks, mut revise) = (self.id()?, vec![], 0);
            if self.eat("requires") { checks.push(self.check()?); while self.eat(",") { checks.push(self.check()?) } }
            if self.eat("else") { self.want("revise")?; revise = self.int()? as u32 }
            Kind::Commit { name, checks, revise }
        } else if self.eat("for") {
            let var = self.id()?; self.want("in")?;
            Kind::For { var, over: self.expr()?, body: self.block()? }
        } else if self.eat("if") {
            let (cond, then) = (self.expr()?, self.block()?);
            Kind::If { cond, then, other: if self.eat("else") { self.block()? } else { vec![] } }
        } else if self.eat("yield") { Kind::Yield(self.expr()?) }
        else if self.eat("stop") { Kind::Stop }
        else if self.eat("reach") {
            // `within` may be left out only when the goal is a goal block, which holds the limits.
            let goal = self.id()?; let within = if self.eat("within") { self.int()? as u32 } else { 0 }; let grafts = if self.eat("grafts") { self.int()? as u32 } else { 0 }; let coins = if self.eat("coins") { self.int()? as u32 } else { 0 };
            let using = if self.eat("using") { self.names()? } else { vec![] };
            self.want("{")?;
            let mut points = vec![];
            while !self.eat("}") { points.push(self.point()?) }
            Kind::Reach { goal, within, grafts, coins, using, points }
        }
        else { let cell = self.id()?; self.want("=")?; Kind::Set { cell, expr: self.expr()? } };
        Ok(Stmt { line, kind })
    }
    fn names(&mut self) -> R<Vec<String>> { let mut v = vec![self.id()?]; while self.eat(",") { v.push(self.id()?) } Ok(v) }
    fn point(&mut self) -> R<Point> {
        let line = self.line();
        self.want("waypoint")?;
        let name = self.id()?;
        // `paid(dates, bills) -> Map<Money>`: what it needs, and what it gives. The same as `paid: Map<Money> ... after dates, bills`.
        let mut after = vec![];
        if self.eat("(") { while !self.eat(")") { after.push(self.id()?); if !self.is(")") { self.want(",")? } } }
        let ty = if self.eat(":") || self.eat("->") { Some(self.ty()?) } else { None };
        let says = parts(&self.str()?);
        let (mut using, mut checks, mut within, mut by) = (vec![], vec![], None, None);
        loop {
            if self.eat("after") { after.extend(self.names()?) }
            else if self.eat("using") { using.extend(self.names()?) }
            else if self.eat("within") { let n = self.int()? as u32; within = Some((n, if self.eat("else") { Some(self.id()?) } else { None })) }
            else if self.eat("by") { let l = self.line(); match self.expr()? { e @ Expr::Call(..) => by = Some(e), e => return Err(format!("line {l}: after `by` comes a word and what it is given, like `by paid_in(dates)`, not `{}`", show_expr(&e))) } }
            else if self.eat("requires") { checks.push(self.check()?); while self.eat(",") { checks.push(self.check()?) } }
            else { break }
        }
        // What its word is given has to be there first.
        if let Some(Expr::Call(_, a)) = &by { for x in a { if let Expr::Ref(r) = x { if !r.contains('.') && !after.contains(r) { after.push(r.clone()) } } } }
        Ok(Point { name, ty, says, after, using, checks, within, by, line })
    }
    fn tool(&mut self, line: usize) -> R<Tool> {
        let name = self.id()?; self.want("(")?;
        let mut params = vec![];
        while !self.eat(")") { let n = self.id()?; self.want(":")?; params.push((n, self.ty()?)); if !self.is(")") { self.want(",")? } }
        let gives = if self.eat("->") { Some(self.ty()?) } else { None };
        let (says, mut changes, mut approval, mut always) = (self.str()?, vec![], false, vec![]);
        loop {
            if self.eat("changes") { changes.push(self.str()?); while self.eat(",") { changes.push(self.str()?) } }
            else if self.eat("needs") { self.want("approval")?; approval = true }
            else if self.eat("always") { always.push(self.str()?); while self.eat(",") { always.push(self.str()?) } }
            else { break }
        }
        self.want("=")?;
        let body = if let T::Str(_) = self.peek() { Body::Run(parts(&self.str()?)) } else if self.is("python") {
            self.id()?; Body::Python(self.str()?)
        } else {
            let l = self.line();
            let f = self.id()?; self.want("(")?; let path = self.str()?; self.want(",")?; let a = self.id()?;
            let b = match f.as_str() { "replace" => { self.want(",")?; Body::Replace(path, a, self.id()?) } "write" => Body::Write(path, a), _ => return Err(format!("line {l}: a tool is a command in quotes, replace(\"file\", old, new) or write(\"file\", text)")) };
            self.want(")")?; b
        };
        let alone = matches!(body, Body::Python(_)) && self.eat("alone");
        let twin = if let (true, Body::Python(c)) = (alone, &body) { Some(c.clone()) } else if matches!(body, Body::Python(_)) && self.eat("agrees") { self.want("python")?; Some(self.str()?) } else { None };
        Ok(Tool { name, params, says, changes, approval, body, twin, alone, gives, always, line })
    }
    /// `goal NAME(c: Context) "the outcome" { gives ... accept ... within ... needs ... if not reached undo }`
    fn aim(&mut self, line: usize) -> R<Aim> {
        let name = self.id()?; self.want("(")?; let param = self.id()?; self.want(":")?; let ctx = self.id()?; self.want(")")?;
        let says = parts(&self.str()?); self.want("{")?;
        let mut a = Aim { name, param, ctx, says, gives: vec![], accept: vec![], steps: 0, ms: None, tokens: None, needs: vec![], undo: false, line };
        while !self.eat("}") {
            let l = self.line();
            if self.eat("gives") { loop { let n = self.id()?; self.want(":")?; a.gives.push((n, self.ty()?)); if !self.eat(",") { break } } }
            else if self.eat("accept") { a.accept.push(self.check()?); while self.eat(",") { a.accept.push(self.check()?) } }
            else if self.eat("within") { loop {
                let n = self.int()? as u64;
                match self.id()?.as_str() { "steps" | "step" => a.steps = n as u32, "minutes" | "minute" => a.ms = Some(n * 60_000), "seconds" | "second" => a.ms = Some(n * 1000), "tokens" => a.tokens = Some(n),
                    x => return Err(format!("line {l}: a goal's limits are in steps, minutes, seconds or tokens, not `{x}`")) }
                if !self.eat(",") { break }
            } }
            else if self.eat("needs") { a.needs.extend(self.names()?) }
            else if self.eat("if") { self.want("not")?; self.want("reached")?; self.want("undo")?; a.undo = true }
            else { return Err(format!("line {l}: in a goal, expected `gives`, `accept`, `within`, `needs` or `if not reached undo`, found {}", seen(self.peek()))) }
        }
        Ok(a)
    }
}
/// A name in an expression, or in a value put into text, replaced by another. The goal's own name for the context becomes the agent's.
fn rename(e: &Expr, from: &str, to: &str) -> Expr {
    let r = |n: &str| if from == to { n.to_string() } else if n == from { to.to_string() } else if let Some(rest) = n.strip_prefix(&format!("{from}.")) { format!("{to}.{rest}") } else { n.to_string() };
    let ps = |p: &[Part]| p.iter().map(|x| match x { Part::Ref(n) => Part::Ref(r(n)), l => l.clone() }).collect::<Vec<_>>();
    match e {
        Expr::Ref(n) => Expr::Ref(r(n)), Expr::Str(p) => Expr::Str(ps(p)), Expr::Ask(p) => Expr::Ask(ps(p)),
        Expr::Call(f, a) => Expr::Call(f.clone(), a.iter().map(|x| rename(x, from, to)).collect()),
        Expr::Bin(o, a, b) => Expr::Bin(o.clone(), Box::new(rename(a, from, to)), Box::new(rename(b, from, to))),
        x => x.clone(),
    }
}
/// The goal's checks, in the agent's names.
pub fn accepted(a: &Aim, param: &str) -> Vec<Check> { a.accept.iter().map(|c| Check { expr: rename(&c.expr, &a.param, param), src: c.src.clone() }).collect() }
/// Every name a check mentions.
fn mentioned(e: &Expr) -> Vec<String> {
    let mut out = vec![];
    fn go(e: &Expr, out: &mut Vec<String>) { match e { Expr::Ref(r) => out.push(r.clone()), Expr::Str(p) | Expr::Ask(p) => for x in p { if let Part::Ref(r) = x { out.push(r.clone()) } }, Expr::Call(_, a) => a.iter().for_each(|x| go(x, out)), Expr::Bin(_, a, b) => { go(a, out); go(b, out) } _ => {} } }
    go(e, &mut out); out
}
/// The results of a goal that a check mentions.
pub fn results_in(a: &Aim, c: &Check) -> Vec<String> { let m = mentioned(&c.expr); a.gives.iter().map(|g| g.0.clone()).filter(|g| m.contains(g)).collect() }
/// Which result a check is applied to: the last of those it mentions to become known. On the way, that is the one that comes
/// after the others; with no way written, the last in the order the goal gives them. A failing check refuses that result.
pub fn lands_on(points: &[Point], on: &[String]) -> Option<String> {
    on.iter().find(|n| on.iter().all(|m| m == *n || crate::check::before(points, n).contains(m))).or(on.last()).cloned()
}
/// The way to a goal, as waypoints. Each result the goal gives is a waypoint the agent wrote, typed by the goal. Each check the goal
/// accepts is applied as soon as every result it mentions is known, on the waypoint of the last of them. The goal itself is the final
/// waypoint: it comes after every other, may use the tools named on `reach`, and holds when everything people accept holds.
pub fn route(a: &Aim, param: &str, using: &[String], own: &[Point]) -> Result<Vec<Point>, String> {
    let mut points = own.to_vec();
    if points.iter().any(|p| p.name == a.name) { return Err(format!("`{}` is the goal; a waypoint cannot take its name", a.name)) }
    for (g, ty) in &a.gives {
        let Some(p) = points.iter_mut().find(|p| p.name == *g) else { return Err(format!("the goal `{}` gives `{g}`, and no waypoint here asks for it", a.name)) };
        if let Some(t) = &p.ty { if t != ty { return Err(format!("the goal says `{g}` is {ty}, and the waypoint says {t}")) } }
        p.ty = Some(ty.clone());
    }
    let accept = accepted(a, param);
    for c in &accept {
        let on = results_in(a, c);
        let Some(last) = lands_on(&points, &on) else { continue };
        let p = points.iter_mut().find(|p| p.name == last).unwrap();
        // The check needs the others to be known first.
        for m in on.iter().filter(|m| **m != last) { if !p.after.contains(m) { p.after.push(m.clone()) } }
        p.checks.push(c.clone());
    }
    let says = a.says.iter().map(|x| match x { Part::Ref(n) => match rename(&Expr::Ref(n.clone()), &a.param, param) { Expr::Ref(m) => Part::Ref(m), _ => unreachable!() }, l => l.clone() }).collect();
    let after = points.iter().map(|p| p.name.clone()).collect();
    points.push(Point { name: a.name.clone(), ty: None, says, after, using: using.to_vec(), checks: accept, within: None, by: None, line: a.line });
    Ok(points)
}
/// Add a waypoint that has to be reached before another. Nothing already there is removed or weakened.
pub fn lay(points: &mut Vec<Point>, before: &str, mut p: Point) -> Result<(), String> {
    let at = points.iter().position(|q| q.name == before).ok_or(format!("no waypoint `{before}`"))?;
    for a in points[at].after.clone() { if !p.after.contains(&a) { p.after.push(a) } }
    points[at].after.push(p.name.clone());
    points.insert(at, p);
    Ok(())
}
/// One waypoint on its own, as a running program adds it.
pub fn parse_point(s: &str) -> Result<Point, String> {
    let mut p = P { s, t: lex(s)?, i: 0 };
    let x = p.point()?;
    if *p.peek() != T::Eof { return Err(format!("unexpected {} after the waypoint", seen(p.peek()))) }
    Ok(x)
}

pub fn parse(s: &str) -> Result<Program, String> {
    let mut p = P { s, t: lex(s)?, i: 0 };
    let mut g = Program::default();
    while *p.peek() != T::Eof {
        let line = p.line();
        if p.eat("context") {
            let name = p.id()?; p.want("{")?;
            let mut fields = vec![];
            while !p.eat("}") {
                let line = p.line();
                let label = if p.eat("secret") { Label::Secret } else if p.eat("local") { Label::Local } else { Label::Public };
                let name = p.id()?; p.want(":")?; let ty = p.ty()?; p.want("=")?;
                let (init, src) = p.spanned()?;
                fields.push(Field { name, label, ty, init, src, line });
            }
            g.contexts.push(Context { name, fields });
        } else if p.eat("tool") { let t = p.tool(line)?; g.tools.push(t);
        } else if p.eat("agent") {
            let name = p.id()?; p.want("(")?; let param = p.id()?; p.want(":")?; let ctx = p.id()?; p.want(")")?;
            let body = p.block()?;
            g.agents.push(Agent { name, param, ctx, body });
        } else if p.eat("test") {
            let name = p.str()?; p.want("for")?; let goal = p.eat("goal"); let agent = p.id()?; p.want("{")?;
            let mut t = Test { name, agent, with: vec![], mocks: vec![], after: vec![], approved: vec![], expects: vec![], line, goal, given: vec![] };
            while !p.eat("}") {
                if p.eat("with") { let c = p.id()?; p.want("=")?; t.with.push((c, p.expr()?)) }
                else if goal && p.eat("given") { loop { let c = p.id()?; p.want("=")?; t.given.push((c, p.expr()?)); if !p.eat(",") { break } } }
                else if p.eat("model") { t.mocks.push(p.str()?); while p.eat(",") { t.mocks.push(p.str()?) } }
                else if p.eat("approve") { t.approved.extend(p.names()?) }
                else if p.eat("after") { p.want("ask")?; let n = p.int()?; let c = p.id()?; p.want("=")?; t.after.push((n, c, p.expr()?)) }
                else { p.want("expect")?; t.expects.push(p.check()?) }
            }
            g.tests.push(t);
        } else if p.eat("goal") {
            // `goal for AGENT { accept ... }` is the older kind, kept in a file of its own for `evolve` and `judge`.
            if !p.eat("for") { g.aims.push(p.aim(line)?); continue }
            let agent = p.id()?; p.want("{")?;
            let mut accept = vec![];
            while !p.eat("}") { p.want("accept")?; accept.push(p.check()?) }
            g.goals.push(Goal { agent, accept });
        } else { return Err(format!("line {line}: expected `context`, `tool`, `goal`, `agent` or `test`, found {}", seen(p.peek()))) }
    }
    Ok(g)
}

pub fn parse_check(s: &str) -> Result<Check, String> {
    let mut p = P { s, t: lex(s)?, i: 0 };
    let c = p.check()?;
    if *p.peek() != T::Eof { return Err(format!("unexpected {} after the expression", seen(p.peek()))) }
    Ok(c)
}

// --- the text view of a program ---
fn quoted(l: &str) -> String { format!("\"{}\"", l.replace('\\', "\\\\").replace('"', "\\\"").replace('\n', "\\n").replace('\t', "\\t")) }
fn quote(p: &[Part]) -> String {
    let s: String = p.iter().map(|x| match x { Part::Lit(l) => { let q = quoted(l); q[1..q.len() - 1].replace('{', "\\{") } Part::Ref(r) => format!("{{{r}}}") }).collect();
    format!("\"{s}\"")
}
pub fn show_expr(e: &Expr) -> String {
    match e {
        Expr::Str(p) => quote(p), Expr::Ask(p) => format!("ask {}", quote(p)), Expr::Int(i) => i.to_string(), Expr::Bool(b) => b.to_string(), Expr::Ref(r) => r.clone(),
        Expr::Call(f, a) => format!("{f}({})", a.iter().map(show_expr).collect::<Vec<_>>().join(", ")),
        Expr::Bin(o, a, b) => format!("{} {o} {}", show_expr(a), show_expr(b)),
        Expr::Settle(b, q) => { let mut s = "settle {\n".to_string(); show_block(b, 2, &mut s); format!("{s}    }} else ask {}", quote(q)) }
    }
}
pub fn show_point(p: &Point) -> String {
    let list = |k: &str, v: &[String]| if v.is_empty() { String::new() } else { format!(" {k} {}", v.join(", ")) };
    format!("waypoint {}{} {}{}{}{}{}{}", p.name, p.ty.as_ref().map_or(String::new(), |t| format!(": {t}")), quote(&p.says), list("after", &p.after), list("using", &p.using), p.within.as_ref().map_or(String::new(), |(n, b)| format!(" within {n}{}", b.as_ref().map_or(String::new(), |b| format!(" else {b}")))), p.by.as_ref().map_or(String::new(), |b| format!(" by {}", show_expr(b))),
        if p.checks.is_empty() { String::new() } else { format!(" requires {}", p.checks.iter().map(|c| show_expr(&c.expr)).collect::<Vec<_>>().join(", ")) })
}
pub fn show_tool(t: &Tool) -> String {
    let lit = quoted;
    format!("tool {} {}{}{}{} = {}{}\n", t.signature(), lit(&t.says), if t.always.is_empty() { String::new() } else { format!(" always {}", t.always.iter().map(|c| lit(c)).collect::<Vec<_>>().join(", ")) },
        if t.changes.is_empty() { String::new() } else { format!(" changes {}", t.changes.iter().map(|c| lit(c)).collect::<Vec<_>>().join(", ")) }, if t.approval { " needs approval" } else { "" },
        match &t.body { Body::Run(p) => quote(p), Body::Python(c) => format!("python {}", lit(c)), Body::Replace(f, a, b) => format!("replace({}, {a}, {b})", lit(f)), Body::Write(f, a) => format!("write({}, {a})", lit(f)) }, if t.alone { " alone".into() } else { t.twin.as_ref().map_or(String::new(), |c| format!(" agrees python {}", lit(c))) })
}
/// A goal block, as people wrote it.
pub fn show_aim(a: &Aim) -> String {
    let mut o = format!("goal {}({}: {}) {} {{\n", a.name, a.param, a.ctx, quote(&a.says));
    if !a.gives.is_empty() { o += &format!("    gives {}\n", a.gives.iter().map(|(n, t)| format!("{n}: {t}")).collect::<Vec<_>>().join(", ")) }
    if !a.accept.is_empty() { o += &format!("    accept {}\n", a.accept.iter().map(|c| show_expr(&c.expr)).collect::<Vec<_>>().join(",\n           ")) }
    let mut lim = vec![format!("{} steps", a.steps)];
    if let Some(ms) = a.ms { lim.push(if ms % 60_000 == 0 { format!("{} minutes", ms / 60_000) } else { format!("{} seconds", ms / 1000) }) }
    if let Some(t) = a.tokens { lim.push(format!("{t} tokens")) }
    o += &format!("    within {}\n", lim.join(", "));
    if !a.needs.is_empty() { o += &format!("    needs {}\n", a.needs.join(", ")) }
    if a.undo { o += "    if not reached undo\n" }
    o + "}\n"
}
/// Tools, contexts, goal blocks and agents. Tests, and the goals that live in their own file, are not part of what evolves.
/// A goal block is printed so that the program still reads back, and no run can change it.
pub fn show(p: &Program) -> String {
    let mut o: String = p.tools.iter().map(show_tool).collect();
    for a in &p.aims { o += &show_aim(a) }
    for c in &p.contexts {
        o += &format!("context {} {{\n", c.name);
        for f in &c.fields { o += &format!("    {}{}: {} = {}\n", match f.label { Label::Public => "", Label::Local => "local ", Label::Secret => "secret " }, f.name, f.ty, show_expr(&f.init)) }
        o += "}\n";
    }
    for a in &p.agents {
        o += &format!("agent {}({}: {}) {{\n", a.name, a.param, a.ctx);
        show_block(&a.body, 1, &mut o);
        o += "}\n";
    }
    o
}
fn show_block(b: &[Stmt], depth: usize, o: &mut String) {
    let pad = "    ".repeat(depth);
    for s in b {
        *o += &pad;
        match &s.kind {
            Kind::Let { name, ty, expr, .. } => *o += &format!("let {name}{} = {}\n", ty.as_ref().map_or(String::new(), |t| format!(": {t}")), show_expr(expr)),
            Kind::Set { cell, expr } => *o += &format!("{cell} = {}\n", show_expr(expr)),
            Kind::Commit { name, checks, revise } => *o += &format!("commit {name}{}{}\n", if checks.is_empty() { String::new() } else { format!(" requires {}", checks.iter().map(|c| show_expr(&c.expr)).collect::<Vec<_>>().join(", ")) }, if *revise > 0 { format!(" else revise {revise}") } else { String::new() }),
            Kind::For { var, over, body } => { *o += &format!("for {var} in {} {{\n", show_expr(over)); show_block(body, depth + 1, o); *o += &format!("{pad}}}\n") }
            Kind::If { cond, then, other } => {
                *o += &format!("if {} {{\n", show_expr(cond)); show_block(then, depth + 1, o);
                if other.is_empty() { *o += &format!("{pad}}}\n") } else { *o += &format!("{pad}}} else {{\n"); show_block(other, depth + 1, o); *o += &format!("{pad}}}\n") }
            }
            Kind::Yield(e) => *o += &format!("yield {}\n", show_expr(e)),
            Kind::Stop => *o += "stop\n",
            Kind::Reach { goal, within, grafts, coins, using, points } => { *o += &format!("reach {goal}{}{}{}{} {{\n", if *within > 0 { format!(" within {within}") } else { String::new() }, if *grafts > 0 { format!(" grafts {grafts}") } else { String::new() }, if *coins > 0 { format!(" coins {coins}") } else { String::new() }, if using.is_empty() { String::new() } else { format!(" using {}", using.join(", ")) }); for p in points { *o += &format!("{pad}    {}\n", show_point(p)) } *o += &format!("{pad}}}\n") }
        }
    }
}

#[cfg(test)]
mod reading {
    use super::*;
    const P: &str = "context C { a: Text = file(\"a.txt\") }\nagent g(c: C) { let x: Text = ask \"?\" commit x requires CHECK }";
    /// A model that has never seen Tacit should learn what to write from the refusal alone.
    #[test]
    fn a_refusal_says_what_to_write_instead() {
        for (wrong, says) in [("contains(c.a, x) and lines(x) == 1", "`requires A, B`"), ("contains(c.a, x) && lines(x) == 1", "`requires A, B`"), ("contains(c.a, x) or x == \"y\"", "there is no `or`"), ("not contains(c.a, x)", "there is no `not`"),
            ("lines(x) + 1 == 2", "there is no arithmetic"), ("x ~ \"a\"", "no pattern operator"), ("c.a.includes(x)", "no methods"), ("contains(c.a, x)[0]", "no indexing")] {
            let e = match parse(&P.replace("CHECK", wrong)) { Err(e) => e, Ok(p) => crate::check::check(&p).iter().map(|d| format!("{} {}", d.msg, d.fix)).collect::<Vec<_>>().join(" ") };
            assert!(e.contains(says), "{wrong}: {e}");
            assert!(!e.contains("Id(") && !e.contains("Sym("), "{e}");
        }
    }
    /// What is printed reads back as the same program, whatever characters are in it.
    #[test]
    fn awkward_text_survives_being_printed() {
        // A brace that is not a value: code in a question, beside a real value.
        let src = "context C { a: Text = \"x\" }\nagent g(c: C) { reach w within 2 { waypoint w: Text \"Use d = \\{'k': 1\\} and c:\\\\dir on {c.a} \\{\" requires w != \"\" } }";
        let p = parse(src).unwrap(); let once = show(&p); assert_eq!(show(&parse(&once).unwrap()), once, "{once}"); assert!(once.contains("\\{'k': 1}") && once.contains("{c.a}"), "{once}");
        let odd = "tab\there \\d \\\\ quote\\\" newline\\n";
        let p = parse(&format!("context C {{ a: Text = file(\"a.txt\") }}\nagent g(c: C) {{ let x: \"{odd}\" | \"b\" = ask \"{odd}\" commit x requires contains(c.a, \"{odd}\") }}")).unwrap();
        let q = parse(&show(&p)).unwrap();
        assert_eq!(show(&q), show(&p));
        let ty = |p: &Program| match &p.agents[0].body[0].kind { Kind::Let { ty: Some(Ty::OneOf(v)), .. } => v[0].clone(), _ => panic!() };
        assert_eq!(ty(&q), ty(&p)); assert_eq!(ty(&p), "tab\there \\d \\ quote\" newline\n");
    }
}
