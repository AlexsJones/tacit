**Reasoning:**

- The 7% discount applies only to kind 20 invoices, only to the portion of `full` above £3,000.
- The discount amount is `round(7% of (full - 3000))` when `full > 3000`, else 0.
- Subtract the discount from `full` before computing `left`, so `left = (full - discount) - sum(payments.amount)`.
- Everything else stays the same.

```tacit
let month_end = date_in("period.txt")
let month_start = first_of_month(month_end)
total owed for each customer in customers

each invoice in invoices where date <= month_end {
    let payments = bank where bank.invoice == invoice and bank.date <= month_end
    let rate = if currency == "GBP" then 1 else last(rates.pounds where rates.currency == currency and rates.date <= date)
    let full = round(amount * rate)
    let discount = if kind == 20 and full > 3000 then round(7% of (full - 3000)) else 0
    let left = (full - discount) - sum(payments.amount)
    owed[customer] += left
}
give owed
```