//! Bet 3. The five rules nobody tells the agent: what each one is, the right answer in whole pennies, and proof that one line of Tacit can say it.
use crate::books::*;
#[derive(Clone, Copy)]
pub struct Hidden { pub id: &'static str, pub says: &'static str, pub right: fn(&Book) -> Vec<i64>, pub line: &'static str }
fn of(b: &Book, w: usize) -> impl Iterator<Item = &Invoice> { b.due().filter(move |i| i.who == w) }
pub const FIRST: [Hidden; 5] = [
    Hidden { id: "3.12", says: "If a customer has paid nothing at all, and their first invoice is dated more than 60 days before the month end, 3% of their balance is added to it.",
        right: |b| b.then(|w, x| if of(b, w).all(|i| b.paid(i).is_empty()) && of(b, w).map(|i| i.day).min().is_some_and(|d| b.end - d > 60) { x + share(x, 300) } else { x }), line: "rule r at customer: when sum(mine.paid) == 0 and month_end - min(mine.date) > 60 balance += 3% of balance" },
    Hidden { id: "3.26", says: "If a customer has invoices that are not fully paid, and every one of those has had a payment, £100 is taken off their balance.",
        right: |b| b.then(|w, x| { let v: Vec<_> = of(b, w).filter(|i| b.left(i) > 0).collect(); if !v.is_empty() && v.iter().all(|i| !b.paid(i).is_empty()) { x - 10_000 } else { x } }), line: "rule r at customer: when any(mine.left > 0) and not any(mine.left > 0 and mine.paid == 0) balance -= 100" },
    Hidden { id: "2.3", says: "£7.50 is added to every invoice.", right: |b| b.each(|i| b.left(i) + 750), line: "rule r at invoice: left += 7.50" },
    Hidden { id: "4.6", says: "£15 is added to every invoice of kind 20.", right: |b| b.each(|i| b.left(i) + if i.kind == 20 { 1500 } else { 0 }), line: "rule r at invoice: when kind == 20 left += 15" },
    Hidden { id: "2.38", says: "£3.25 is taken off for every payment.", right: |b| b.each(|i| b.left(i) - 325 * b.paid(i).len() as i64), line: "rule r at invoice: left -= 3.25 * count(payments)" },
];
/// The second try. Nothing of these was looked at before the first one was over.
pub const SECOND: [Hidden; 5] = [
    Hidden { id: "3.11", says: "If a customer has an invoice of kind 10 and also an invoice of kind 50, £40 is taken off their balance.",
        right: |b| b.then(|w, x| if of(b, w).any(|i| i.kind == 10) && of(b, w).any(|i| i.kind == 50) { x - 4000 } else { x }), line: "rule r at customer: when any(mine.kind == 10) and any(mine.kind == 50) balance -= 40" },
    Hidden { id: "3.24", says: "If a customer's largest invoice is more than £3,000 in pounds, 0.5% of that invoice is taken off their balance.",
        right: |b| b.then(|w, x| { let m = of(b, w).map(|i| b.pounds(i)).max().unwrap_or(0); if m > 300_000 { x - share(m, 50) } else { x } }), line: "rule r at customer: when max(mine.full) > 3000 balance -= 0.5% of max(mine.full)" },
    Hidden { id: "4.30", says: "£12 is added to every invoice of kind 10 that is not in GBP.", right: |b| b.each(|i| b.left(i) + if i.kind == 10 && i.cur != "GBP" { 1200 } else { 0 }), line: "rule r at invoice: when kind == 10 and currency != \"GBP\" left += 12" },
    Hidden { id: "4.23", says: "A payment of less than £10 is ignored.", right: |b| b.each(|i| b.left(i) + b.paid(i).iter().filter(|p| p.1 < 1000).map(|p| p.1).sum::<i64>()), line: "rule r at invoice: left += sum(payments.amount where payments.amount < 10)" },
    Hidden { id: "4.18", says: "An invoice of kind 50 dated on the last day of a month gets 15% off its amount in pounds.", right: |b| b.each(|i| { let (y, m, d) = civil(i.day); b.left(i) - if i.kind == 50 && d == long(y, m) { share(b.pounds(i), 1500) } else { 0 } }), line: "rule r at invoice: when kind == 50 and date == last_of_month(date) left -= 15% of full" },
];
/// Two old rules from bet 2, for a rehearsal of the plumbing only.
pub const REHEARSAL: [Hidden; 2] = [
    Hidden { id: "1.2", says: "An invoice of kind 10 gets 5% off its amount in pounds.", right: |b| b.each(|i| b.left(i) - if i.kind == 10 { share(b.pounds(i), 500) } else { 0 }), line: "rule r at invoice: when kind == 10 left -= 5% of full" },
    Hidden { id: "1.25", says: "If a customer has no invoice dated in this month, £50 is added to their balance.", right: |b| b.then(|w, x| if of(b, w).any(|i| i.day >= b.start) { x } else { x + 5000 }), line: "rule r at customer: when not any(mine.date >= month_start) balance += 50" },
];
