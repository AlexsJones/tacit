**Reasoning:**

- The discount applies when payments dated ≤ invoice date + 30 days (and ≤ month\_end) sum to ≥ `full`.
- When the discount applies, `left` should be 0 (the invoice is fully settled at the reduced amount).
- The discount condition must be checked **before** `left` is computed, so I add a `let discount` line between `full` and `left`.
- The 2% is `2% of full` (rounded to the penny per the rules).

```tacit
let month_end = date_in("period.txt")
let month_start = first_of_month(month_end)
total owed for each customer in customers

each invoice in invoices where date <= month_end {
    let payments = bank where bank.invoice == invoice and bank.date <= month_end
    let rate = if currency == "GBP" then 1 else last(rates.pounds where rates.currency == currency and rates.date <= date)
    let full = round(amount * rate)
    let discount = if kind == 30 and sum(payments.amount where payments.date <= date + 30 days) >= full then 2% of full else 0
    let left = full - discount - sum(payments.amount)
    owed[customer] += left
}
give owed
```