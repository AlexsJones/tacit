//! Random books for the bets, and the right answer for each rule, worked out here in whole pennies without using Tacit.
use std::{fs, path::Path};
pub struct Rng(pub u64);
impl Rng {
    pub fn next(&mut self) -> u64 { self.0 = self.0.wrapping_add(0x9E3779B97F4A7C15); let mut z = self.0; z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9); z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB); z ^ (z >> 31) }
    pub fn to(&mut self, a: i64, b: i64) -> i64 { a + (self.next() % (b - a + 1) as u64) as i64 }
    pub fn one<'a, T>(&mut self, v: &'a [T]) -> &'a T { &v[self.to(0, v.len() as i64 - 1) as usize] }
    pub fn p(&mut self, percent: i64) -> bool { self.to(1, 100) <= percent }
}
pub fn civil(z: i64) -> (i64, i64, i64) { let mut y = 1970; let mut d = z; loop { let n = if leap(y) { 366 } else { 365 }; if d < n { break } d -= n; y += 1 } let mut m = 1; while d >= long(y, m) { d -= long(y, m); m += 1 } (y, m, d + 1) }
fn leap(y: i64) -> bool { y % 4 == 0 && (y % 100 != 0 || y % 400 == 0) }
pub fn long(y: i64, m: i64) -> i64 { [31, if leap(y) { 29 } else { 28 }, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31][m as usize - 1] }
pub fn date(y: i64, m: i64, d: i64) -> i64 { (1970..y).map(|y| if leap(y) { 366 } else { 365 }).sum::<i64>() + (1..m).map(|m| long(y, m)).sum::<i64>() + d - 1 }
pub fn iso(z: i64) -> String { let (y, m, d) = civil(z); format!("{y}-{m:02}-{d:02}") }
pub fn cash(p: i64) -> String { format!("{}{}.{:02}", if p < 0 { "-" } else { "" }, p.abs() / 100, p.abs() % 100) }
/// Division that rounds halves away from zero.
pub fn div(a: i64, b: i64) -> i64 { let (q, r) = (a / b, a % b); if r.abs() * 2 >= b { q + a.signum() } else { q } }
/// `x` hundredths of a percent of an amount, to the penny.
pub fn share(p: i64, x: i64) -> i64 { div(p * x, 10_000) }
#[derive(Clone)]
pub struct Invoice { pub n: String, pub who: usize, pub day: i64, pub kind: i64, pub cur: &'static str, pub amount: i64, pub paid: Vec<(i64, i64)> }
pub struct Book { pub start: i64, pub end: i64, pub people: Vec<&'static str>, pub invoices: Vec<Invoice>, /** day, currency, ten-thousandths of a pound */ pub rates: Vec<(i64, &'static str, i64)> }
pub const PEOPLE: [&str; 12] = ["Ash & Co", "Birch Ltd", "Cedar Foods", "Dunmore Travel", "Elm Bakery", "Fox & Finch", "Gable Homes", "Hollis Print", "Ivory Coast Tea", "Juniper & Sons", "Kestrel Cycles", "Larch Optics"];
/// How many of the 12 customers are in one month's books: 6, unless CUSTOMERS in the environment says more. With 12 every customer is there every month, so a rule has twice the examples. No counted test has used it.
/// Writes a file so that nobody ever reads half of it: several swarms on one company write the same books at the same time.
pub fn put(p: &Path, s: &str) { let t = p.with_extension(format!("tmp{}", std::process::id())); fs::write(&t, s).unwrap(); fs::rename(&t, p).unwrap() }
/// What sets companies with the same number apart: for how many customers a rule is in force, and how many customers there are. Their books must not lie in the same folder, or two runs at the same time write over each other.
pub fn world() -> String { let s = std::env::var("SPARSE").ok().and_then(|x| x.parse::<usize>().ok()).filter(|k| *k > 0).map_or(String::new(), |k| format!("-s{k}")); if customers() == 6 { s } else { format!("{s}-c{}", customers()) } }
pub fn customers() -> usize { std::env::var("CUSTOMERS").ok().and_then(|x| x.parse().ok()).map_or(6, |n: usize| n.clamp(6, PEOPLE.len())) }
pub fn make(seed: u64) -> Book {
    let mut r = Rng(seed.wrapping_mul(7919) + 13); let (y, m) = (r.to(2024, 2026), r.to(1, 12)); let start = date(y, m, 1); let end = start + long(y, m) - 1;
    let n = customers(); let mut people: Vec<&'static str> = vec![]; while people.len() < n { let p = *r.one(&PEOPLE); if !people.contains(&p) { people.push(p) } } people.sort();
    let mut rates = vec![]; let (mut eur, mut usd) = (r.to(8300, 8700), r.to(6800, 7900));
    let mut d = civil(start - 260); while date(d.0, d.1, 1) <= end { for i in 0..4 { eur = (eur + r.to(-230, 230)).clamp(7900, 9100); usd = (usd + r.to(-230, 230)).clamp(6300, 8200); rates.push((date(d.0, d.1, 1) + 7 * i, "EUR", eur)); rates.push((date(d.0, d.1, 1) + 7 * i, "USD", usd)) } d = if d.1 == 12 { (d.0 + 1, 1, 1) } else { (d.0, d.1 + 1, 1) } }
    let mut invoices: Vec<Invoice> = vec![]; let mut num = r.to(1000, 7000); let quiet = r.to(0, 5) as usize;
    for who in 0..n {
        // Some customers buy often, some have been quiet for a while, and one may have nothing but old invoices.
        for _ in 0..r.to(1, 7) {
            let day = if who == quiet { end - r.to(80, 230) } else { match r.to(1, 12) { 1..=5 => r.to(start, end), 6 => start + r.to(0, 3), 7 => end - r.to(0, 1), 8 | 9 => end - r.to(30, 100), 10 => end - r.to(85, 230), 11 => { let (y, m, _) = civil(end - r.to(0, 200)); date(y, m, *r.one(&[1, 1, 13, 15, 16])) } _ => end + r.to(1, 10) } };
            let cur = *r.one(&["GBP", "GBP", "GBP", "EUR", "USD"]); let kind = *r.one(&[10, 20, 30, 40, 50, 50]);
            let amount = match r.to(1, 20) { 1 | 2 => r.to(1, 499), 3 | 4 => r.to(500, 4999), 5 => r.to(5000, 9999), 6 => *r.one(&[4999, 5000, 10_000, 50_000, 200_000, 300_000, 1_000_000]), 7 | 8 => r.to(900_000, 1_700_000), 9 | 10 => r.to(45_000, 260_000), _ => r.to(100, 4000) * 100 };
            num += r.to(1, 9); invoices.push(Invoice { n: format!("INV-{num}"), who, day, kind, cur, amount, paid: vec![] });
        }
    }
    for i in 0..invoices.len() {
        let full = Book { start, end, people: vec![], invoices: vec![], rates: rates.clone() }.pounds(&invoices[i]); if invoices[i].who % 3 == 2 && r.p(60) || r.p(35) { continue }
        let mut left = full; for _ in 0..r.to(1, 3) {
            let d = invoices[i].day + match r.to(1, 6) { 1 => 0, 2 => r.to(1, 9), 3 => r.to(28, 32), _ => r.to(5, 90) }; if d > end + 15 { continue }
            let p = match r.to(1, 5) { 1 | 2 => left, 3 => full + r.to(1, 3000), _ => full * r.to(10, 70) / 100 }; if p > 0 && left > 0 { invoices[i].paid.push((d, p)); left -= p }
        }
        invoices[i].paid.sort();
    }
    for i in (1..invoices.len()).rev() { let j = r.to(0, i as i64) as usize; invoices.swap(i, j) }
    invoices.sort_by_key(|i| i.day); Book { start, end, people, invoices, rates }
}
impl Book {
    pub fn rate(&self, cur: &str, day: i64) -> i64 { if cur == "GBP" { 10_000 } else { self.rates.iter().rev().find(|r| r.1 == cur && r.0 <= day).unwrap().2 } }
    pub fn pounds(&self, i: &Invoice) -> i64 { div(i.amount * self.rate(i.cur, i.day), 10_000) }
    pub fn due(&self) -> impl Iterator<Item = &Invoice> { self.invoices.iter().filter(|i| i.day <= self.end) }
    pub fn paid(&self, i: &Invoice) -> Vec<(i64, i64)> { i.paid.iter().filter(|p| p.0 <= self.end).cloned().collect() }
    pub fn left(&self, i: &Invoice) -> i64 { self.pounds(i) - self.paid(i).iter().map(|p| p.1).sum::<i64>() }
    /// Each customer's balance, when each invoice counts for what `f` says.
    pub fn each(&self, f: impl Fn(&Invoice) -> i64) -> Vec<i64> { let mut o = vec![0; self.people.len()]; for i in self.due() { o[i.who] += f(i) } o }
    pub fn plain(&self) -> Vec<i64> { self.each(|i| self.left(i)) }
    /// Changes to each customer's balance.
    pub fn then(&self, f: impl Fn(usize, i64) -> i64) -> Vec<i64> { self.plain().into_iter().enumerate().map(|(w, b)| f(w, b)).collect() }
    pub fn write(&self, d: &Path) {
        fs::create_dir_all(d).unwrap(); let (y, m, day) = civil(self.end); let put = |f: &str, s: String| put(&d.join(f), &s);
        put("period.txt", format!("Month end: {day} {} {y}\n", ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"][m as usize - 1]));
        put("customers.csv", "customer\n".to_string() + &self.people.iter().map(|p| format!("{p}\n")).collect::<String>());
        put("invoices.csv", "invoice,customer,date,kind,currency,amount\n".to_string() + &self.invoices.iter().map(|i| format!("{},{},{},{},{},{}\n", i.n, self.people[i.who], iso(i.day), i.kind, i.cur, cash(i.amount))).collect::<String>());
        let mut b: Vec<(i64, &str, i64)> = self.invoices.iter().flat_map(|i| i.paid.iter().map(move |p| (p.0, i.n.as_str(), p.1))).collect(); b.sort();
        put("bank.csv", "date,invoice,amount\n".to_string() + &b.iter().map(|b| format!("{},{},{}\n", iso(b.0), b.1, cash(b.2))).collect::<String>());
        put("rates.csv", "date,currency,pounds\n".to_string() + &self.rates.iter().map(|r| format!("{},{},0.{:04}\n", iso(r.0), r.1, r.2)).collect::<String>());
    }
}
