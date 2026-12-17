The cap applies to `full` before subtracting payments, so `left` can never exceed £10,000. I replace the `let full` line with a `min` against 10000.

```tacit
let month_end = date_in("period.txt")
let month_start = first_of_month(month_end)
total owed for each customer in customers

each invoice in invoices where date <= month_end {
    let payments = bank where bank.invoice == invoice and bank.date <= month_end
    let rate = if currency == "GBP" then 1 else last(rates.pounds where rates.currency == currency and rates.date <= date)
    let full = min(round(amount * rate), 10000)
    let left = full - sum(payments.amount)
    owed[customer] += left
}
give owed
```