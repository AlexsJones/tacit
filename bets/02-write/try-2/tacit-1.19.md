**Reasoning:**

- After the main loop, iterate over each customer's invoices (already filtered to `date <= month_end`).
- For each invoice, recompute `full` and `left` the same way the main loop does.
- If `left <= 0` (fully paid), subtract £25 from `owed[customer]`.
- Since each customer is visited once in the outer loop, the £25 discount is applied at most once.

```tacit
let month_end = date_in("period.txt")
let month_start = first_of_month(month_end)
total owed for each customer in customers

each invoice in invoices where date <= month_end {
    let payments = bank where bank.invoice == invoice and bank.date <= month_end
    let rate = if currency == "GBP" then 1 else last(rates.pounds where rates.currency == currency and rates.date <= date)
    let full = round(amount * rate)
    let left = full - sum(payments.amount)
    owed[customer] += left
}

each customer in customers {
    each inv in invoices where invoices.customer == customer and invoices.date <= month_end {
        let pays = bank where bank.invoice == inv and bank.date <= month_end
        let r = if inv.currency == "GBP" then 1 else last(rates.pounds where rates.currency == inv.currency and rates.date <= inv.date)
        let f = round(inv.amount * r)
        let l = f - sum(pays.amount)
        if l <= 0 then owed[customer] -= 25
    }
}

give owed
```