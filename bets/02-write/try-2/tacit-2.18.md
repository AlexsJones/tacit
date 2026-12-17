**Reasoning:**

- The surcharge applies only to non-GBP invoices: `if currency == "GBP" then 0 else 0.75% of amount`.
- It must be added to `full` before `left` is computed, so `left` (and therefore `owed`) reflects it.
- `0.75% of amount` is already rounded to the penny per the rules.

```tacit
let month_end = date_in("period.txt")
let month_start = first_of_month(month_end)
total owed for each customer in customers

each invoice in invoices where date <= month_end {
    let payments = bank where bank.invoice == invoice and bank.date <= month_end
    let rate = if currency == "GBP" then 1 else last(rates.pounds where rates.currency == currency and rates.date <= date)
    let surcharge = if currency == "GBP" then 0 else 0.75% of amount
    let full = round(amount * rate) + surcharge
    let left = full - sum(payments.amount)
    owed[customer] += left
}
give owed
```