**Reasoning:**

- The penalty applies per customer, so it must be a separate pass after the main loop (which already computed `owed[customer]`).
- For each customer, gather all their invoices (dated ≤ month_end) and all bank payments against those invoices (dated ≤ month_end).
- Check whether any such payment falls in the 60-day window: `month_end − 60 days` to `month_end` inclusive.
- If none does, add 3 % of each invoice's `full` (amount × rate, rounded) to that customer's owed — same rate logic as the main loop.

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
    let cust_invoices = invoices where invoices.customer == customer and invoices.date <= month_end
    let cust_payments = bank where bank.date <= month_end and any(cust_invoices where cust_invoices.invoice == bank.invoice)
    let recent = cust_payments where cust_payments.date >= month_end - 60 days
    if count(recent) == 0 then {
        each inv in cust_invoices {
            let r = if inv.currency == "GBP" then 1 else last(rates.pounds where rates.currency == inv.currency and rates.date <= inv.date)
            let f = round(inv.amount * r)
            owed[customer] += round(3% of f)
        }
    }
}

give owed
```