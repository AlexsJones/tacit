**Reasoning:**

- "Exactly one invoice dated in this month" → `count(invoices where invoices.customer == customer and invoices.date >= month_start and invoices.date <= month_end) == 1`
- "Fully paid" → that single invoice's `left == 0`
- "Taken off their balance" → `owed[customer] -= 10`
- The discount applies to the customer's total balance, so it goes in a separate `each customer` loop after the main invoice loop (which already accumulates `owed[customer]`).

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
    let mine = invoices where invoices.customer == customer and invoices.date >= month_start and invoices.date <= month_end
    if count(mine) == 1 {
        let inv = first(mine)
        let pays = bank where bank.invoice == inv and bank.date <= month_end
        let r = if inv.currency == "GBP" then 1 else last(rates.pounds where rates.currency == inv.currency and rates.date <= inv.date)
        let f = round(inv.amount * r)
        if f - sum(pays.amount) == 0 {
            owed[customer] -= 10
        }
    }
}

give owed
```