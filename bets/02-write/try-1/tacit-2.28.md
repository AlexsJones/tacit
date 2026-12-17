Looking at this, I need to add a 2% surcharge on invoices where `full` is between £0.01 and £49.99 inclusive. The surcharge increases what's owed, so I'll adjust `left` before adding to `owed[customer]`.

The surcharge is `round(2% of full)` = `round(full * 0.02)`. I'll add a `let surcharge` line and modify the final accumulation to include it when the condition holds.

```tacit
let month_end = date_in("period.txt")
let month_start = first_of_month(month_end)
total owed for each customer in customers

each invoice in invoices where date <= month_end {
    let payments = bank where bank.invoice == invoice and bank.date <= month_end
    let rate = if currency == "GBP" then 1 else last(rates.pounds where rates.currency == currency and rates.date <= date)
    let full = round(amount * rate)
    let surcharge = if full >= 0.01 and full <= 49.99 then round(2% of full) else 0
    let left = full + surcharge - sum(payments.amount)
    owed[customer] += left
}
give owed
```