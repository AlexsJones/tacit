**Reasoning:**

- The discount applies only to EUR invoices where the rate is below 0.85.
- The discount is 2% of `full` (the amount in pounds), rounded to the penny.
- I need to compute the discount *before* `left`, so `left` reflects the reduced amount.
- I add a `let discount = ...` line between `full` and `left`, using 0 for non-EUR or rate ≥ 0.85.
- Then `left = full - discount - sum(payments.amount)`.

```tacit
let month_end = date_in("period.txt")
let month_start = first_of_month(month_end)
total owed for each customer in customers

each invoice in invoices where date <= month_end {
    let payments = bank where bank.invoice == invoice and bank.date <= month_end
    let rate = if currency == "GBP" then 1 else last(rates.pounds where rates.currency == currency and rates.date <= date)
    let full = round(amount * rate)
    let discount = if currency == "EUR" and rate < 0.85 then round(2% of full) else 0
    let left = full - discount - sum(payments.amount)
    owed[customer] += left
}
give owed
```