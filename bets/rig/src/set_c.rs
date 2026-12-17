//! The twenty rules of set C, for the repeat with three tries. Written out and checked before any model saw them.
use crate::{books::*, set_a::Rule};
fn of(b: &Book, w: usize) -> impl Iterator<Item = &Invoice> { b.due().filter(move |i| i.who == w) }
fn month(d: i64) -> (i64, i64) { let c = civil(d); (c.0, c.1) }
pub const RULES: [Rule; 20] = [
    // These seven need a customer's other invoices or payments.
    Rule { id: "3.13", says: "If a customer has exactly one invoice that is not fully paid, and less than £200 is left on it, what is left on it is written off.",
        right: |b| b.each(|i| if b.left(i) > 0 && b.left(i) < 20_000 && of(b, i.who).filter(|j| b.left(j) > 0).count() == 1 { 0 } else { b.left(i) }),
        tacit: ("rule a: when left > 0 n[customer] += 1; spent[customer] += left", "each customer in customers {\n rule r: when n[customer] == 1 and spent[customer] < 200 owed[customer] -= spent[customer]\n}") },
    Rule { id: "2.36", says: "An invoice of kind 10 has 15% of its amount in pounds added, if the customer has no other invoice dated in the same calendar month.",
        right: |b| b.each(|i| b.left(i) + if i.kind == 10 && of(b, i.who).filter(|j| month(j.day) == month(i.day)).count() == 1 { share(b.pounds(i), 1500) } else { 0 }),
        tacit: ("rule r: when kind == 10 and count(invoices where invoices.customer == customer and invoices.date <= month_end and first_of_month(invoices.date) == first_of_month(date)) == 1 left += 15% of full", "") },
    Rule { id: "3.19", says: "If a customer has an invoice of kind 40, and their balance is more than £8,000, 1% of their balance is taken off it.",
        right: |b| b.then(|w, x| if x > 800_000 && of(b, w).any(|i| i.kind == 40) { x - share(x, 100) } else { x }),
        tacit: ("rule a: when kind == 40 n[customer] += 1", "each customer in customers {\n rule r: when n[customer] > 0 and owed[customer] > 8000 owed[customer] -= 1% of owed[customer]\n}") },
    Rule { id: "1.6", says: "If a customer's balance is more than £5,000 before this rule, each of their invoices dated in this month gets 2% off its amount in pounds.",
        right: |b| b.then(|w, x| if x > 500_000 { x - of(b, w).filter(|i| i.day >= b.start).map(|i| share(b.pounds(i), 200)).sum::<i64>() } else { x }),
        tacit: ("rule a: when date >= month_start extra[customer] += 2% of full", "each customer in customers {\n rule r: when owed[customer] > 5000 owed[customer] -= extra[customer]\n}") },
    Rule { id: "3.2", says: "If a customer has any invoice of kind 10, £25 is added to their balance, once.", right: |b| b.then(|w, x| if of(b, w).any(|i| i.kind == 10) { x + 2500 } else { x }),
        tacit: ("", "each customer in customers {\n rule r: when any(invoices where invoices.customer == customer and invoices.kind == 10 and invoices.date <= month_end) owed[customer] += 25\n}") },
    Rule { id: "3.22", says: "If a customer has no invoice of kind 20, £50 is added to their balance.", right: |b| b.then(|w, x| if of(b, w).any(|i| i.kind == 20) { x } else { x + 5000 }),
        tacit: ("", "each customer in customers {\n rule r: when count(invoices where invoices.customer == customer and invoices.kind == 20 and invoices.date <= month_end) == 0 owed[customer] += 50\n}") },
    Rule { id: "3.17", says: "If a customer has more than two invoices in GBP that are not fully paid, £10 is added to each of those invoices.",
        right: |b| b.then(|w, x| { let n = of(b, w).filter(|i| i.cur == "GBP" && b.left(i) > 0).count() as i64; if n > 2 { x + 1000 * n } else { x } }),
        tacit: ("rule a: when currency == \"GBP\" and left > 0 n[customer] += 1", "each customer in customers {\n rule r: when n[customer] > 2 owed[customer] += 10 * n[customer]\n}") },
    // These thirteen do not.
    Rule { id: "4.12", says: "An invoice dated in December, of any year, gets 6% off its amount in pounds.", right: |b| b.each(|i| b.left(i) - if civil(i.day).1 == 12 { share(b.pounds(i), 600) } else { 0 }), tacit: ("rule r: when month(date) == 12 left -= 6% of full", "") },
    Rule { id: "4.29", says: "An invoice of kind 20 dated in March, June, September or November gets 5% off its amount in pounds.", right: |b| b.each(|i| b.left(i) - if i.kind == 20 && [3, 6, 9, 11].contains(&civil(i.day).1) { share(b.pounds(i), 500) } else { 0 }), tacit: ("rule r: when kind == 20 and month(date) in [3, 6, 9, 11] left -= 5% of full", "") },
    Rule { id: "3.16", says: "If a customer's balance is from £10,000 to £20,000, both included, £150 is taken off it.", right: |b| b.then(|_, x| if (1_000_000..=2_000_000).contains(&x) { x - 15_000 } else { x }), tacit: ("", "each customer in customers {\n rule r: when 10000 <= owed[customer] <= 20000 owed[customer] -= 150\n}") },
    Rule { id: "4.33", says: "Nothing is owed for an invoice of kind 30 dated on a Saturday or a Sunday. It and its payments are left out.", right: |b| b.each(|i| if i.kind == 30 && [0, 6].contains(&((i.day + 4) % 7)) { 0 } else { b.left(i) }), tacit: ("rule r: when kind == 30 and weekday(date) in [\"Saturday\", \"Sunday\"] skip", "") },
    Rule { id: "3.28", says: "An invoice dated in a month that has fewer than 30 days has £20 added to it.", right: |b| b.each(|i| { let (y, m) = month(i.day); b.left(i) + if long(y, m) < 30 { 2000 } else { 0 } }), tacit: ("rule r: when day(last_of_month(date)) < 30 left += 20", "") },
    Rule { id: "3.39", says: "An invoice of kind 40 dated in the last 7 days of a calendar month gets 3% off its amount in pounds.", right: |b| b.each(|i| { let (y, m, d) = civil(i.day); b.left(i) - if i.kind == 40 && d > long(y, m) - 7 { share(b.pounds(i), 300) } else { 0 } }), tacit: ("rule r: when kind == 40 and last_of_month(date) - date < 7 left -= 3% of full", "") },
    Rule { id: "3.35", says: "A customer's balance is never more than £15,000. If it would be, it is £15,000.", right: |b| b.then(|_, x| x.min(1_500_000)), tacit: ("", "each customer in customers {\n rule r: when owed[customer] > 15000 owed[customer] = 15000\n}") },
    Rule { id: "2.19", says: "If a customer's balance is more than £5,000, the part of it above £5,000 is reduced by 4%.", right: |b| b.then(|_, x| x - share((x - 500_000).max(0), 400)), tacit: ("", "each customer in customers {\n rule r: when owed[customer] > 5000 owed[customer] -= 4% of (owed[customer] - 5000)\n}") },
    Rule { id: "2.12", says: "An invoice in EUR is turned into pounds at the rate that holds on the month end, not the one that holds on the invoice's date.", right: |b| b.each(|i| if i.cur == "EUR" { div(i.amount * b.rate("EUR", b.end), 10_000) - b.paid(i).iter().map(|p| p.1).sum::<i64>() } else { b.left(i) }), tacit: ("rule r: when currency == \"EUR\" left += round(amount * last(rates.pounds where rates.currency == \"EUR\" and rates.date <= month_end)) - full", "") },
    Rule { id: "3.7", says: "If a customer's balance is more than zero and less than £100, it becomes £100.", right: |b| b.then(|_, x| if x > 0 && x < 10_000 { 10_000 } else { x }), tacit: ("", "each customer in customers {\n rule r: when 0 < owed[customer] < 100 owed[customer] = 100\n}") },
    Rule { id: "4.10", says: "An invoice whose amount in pounds is more than £5,000 has £30 added to it.", right: |b| b.each(|i| b.left(i) + if b.pounds(i) > 500_000 { 3000 } else { 0 }), tacit: ("rule r: when full > 5000 left += 30", "") },
    Rule { id: "3.21", says: "An invoice dated on the 29th, 30th or 31st of a month has £12 added to it.", right: |b| b.each(|i| b.left(i) + if civil(i.day).2 >= 29 { 1200 } else { 0 }), tacit: ("rule r: when day(date) >= 29 left += 12", "") },
    Rule { id: "4.35", says: "An invoice that has had no payment has £25 added to it.", right: |b| b.each(|i| b.left(i) + if b.paid(i).is_empty() { 2500 } else { 0 }), tacit: ("rule r: when count(payments) == 0 left += 25", "") },
];
