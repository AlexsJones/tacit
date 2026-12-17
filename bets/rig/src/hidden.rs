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
/// The third round, under the goal of 17 December 2026 that asks for proof first and allows DeepSeek. The next ones in the drawn order.
pub const THIRD: [Hidden; 5] = [
    Hidden { id: "3.15", says: "If a customer has any invoice dated in February, 2% of their balance is taken off it.",
        right: |b| b.then(|w, x| if of(b, w).any(|i| civil(i.day).1 == 2) { x - share(x, 200) } else { x }), line: "rule r at customer: when any(month(mine.date) == 2) balance -= 2% of balance" },
    Hidden { id: "3.34", says: "If any invoice of a customer is of the same kind as the one before it (their last one on an earlier day), £20 is taken off their balance, once.",
        right: |b| b.then(|w, x| { let v: Vec<_> = of(b, w).collect(); if v.iter().any(|i| v.iter().filter(|j| j.day < i.day).last().is_some_and(|j| j.kind == i.kind)) { x - 2000 } else { x } }),
        line: "rule r at customer: when any(mine where mine.kind == last(invoices.kind where invoices.customer == customer and invoices.date < mine.date)) balance -= 20" },
    Hidden { id: "3.25", says: "£20 is taken off every invoice of kind 10 dated in a year that can be divided by 5.", right: |b| b.each(|i| b.left(i) - if i.kind == 10 && civil(i.day).0 % 5 == 0 { 2000 } else { 0 }), line: "rule r at invoice: when kind == 10 and year(date) in [2020, 2025, 2030] left -= 20" },
    Hidden { id: "1.11", says: "An invoice dated on the last day of a month has 0.75% of its amount in pounds added.", right: |b| b.each(|i| { let (y, m, d) = civil(i.day); b.left(i) + if d == long(y, m) { share(b.pounds(i), 75) } else { 0 } }), line: "rule r at invoice: when date == last_of_month(date) left += 0.75% of full" },
    Hidden { id: "4.16", says: "£8 is added to every invoice in USD.", right: |b| b.each(|i| b.left(i) + if i.cur == "USD" { 800 } else { 0 }), line: "rule r at invoice: when currency == \"USD\" left += 8" },
];
/// The fourth round: the second and last try under that goal.
pub const FOURTH: [Hidden; 5] = [
    Hidden { id: "3.10", says: "If a customer has two or more invoices dated on the same day, £30 is taken off their balance, once.",
        right: |b| b.then(|w, x| { let v: Vec<_> = of(b, w).map(|i| i.day).collect(); if v.iter().any(|d| v.iter().filter(|e| *e == d).count() > 1) { x - 3000 } else { x } }),
        line: "rule r at customer: when any(mine where count(invoices where invoices.customer == customer and invoices.date == mine.date) > 1) balance -= 30" },
    Hidden { id: "3.30", says: "If a customer has exactly two invoices that are not fully paid, £25 is taken off their balance.", right: |b| b.then(|w, x| if of(b, w).filter(|i| b.left(i) > 0).count() == 2 { x - 2500 } else { x }), line: "rule r at customer: when count(mine.left > 0) == 2 balance -= 25" },
    Hidden { id: "2.32", says: "£10 is added to every invoice that is not in GBP and is under £200 in pounds.", right: |b| b.each(|i| b.left(i) + if i.cur != "GBP" && b.pounds(i) < 20_000 { 1000 } else { 0 }), line: "rule r at invoice: when currency != \"GBP\" and full < 200 left += 10" },
    Hidden { id: "3.43", says: "£8 is added to every invoice dated on the 1st or the 15th of a month.", right: |b| b.each(|i| b.left(i) + if [1, 15].contains(&civil(i.day).2) { 800 } else { 0 }), line: "rule r at invoice: when day(date) in [1, 15] left += 8" },
    Hidden { id: "2.25", says: "An invoice gets 0.5% off its amount in pounds if it was paid in full before the 15th of the month after its own.",
        right: |b| b.each(|i| { let (y, m, _) = civil(i.day); let by = if m == 12 { date(y + 1, 1, 15) } else { date(y, m + 1, 15) }; b.left(i) - if b.paid(i).iter().filter(|p| p.0 < by).map(|p| p.1).sum::<i64>() >= b.pounds(i) { share(b.pounds(i), 50) } else { 0 } }),
        line: "rule r at invoice: when sum(payments.amount where payments.date < add_months(first_of_month(date), 1) + 14) >= full left -= 0.5% of full" },
];
/// Two old rules from bet 2, for a rehearsal of the plumbing only.
pub const REHEARSAL: [Hidden; 2] = [
    Hidden { id: "1.2", says: "An invoice of kind 10 gets 5% off its amount in pounds.", right: |b| b.each(|i| b.left(i) - if i.kind == 10 { share(b.pounds(i), 500) } else { 0 }), line: "rule r at invoice: when kind == 10 left -= 5% of full" },
    Hidden { id: "1.25", says: "If a customer has no invoice dated in this month, £50 is added to their balance.", right: |b| b.then(|w, x| if of(b, w).any(|i| i.day >= b.start) { x } else { x + 5000 }), line: "rule r at customer: when not any(mine.date >= month_start) balance += 50" },
];
