Looking at this, I need to add a discount based on full 30-day periods from invoice date to month end, capped at 5%, applied to `full` (the amount in pounds), then compute `left` from the discounted amount.

- `days = month_end - date` gives days elapsed
- `full_periods = floor(days / 30)` counts complete 30-day stretches
- `disc_pct = min(full_periods * 0.25, 5)` — the discount percentage
- `disc = round(full * disc_pct / 100)` — rounded to the penny
- `left = full - disc - sum(payments.amount)`

```tacit
let month_end = date_in("period.txt")
let month_start = first_of_month(month_end)
total owed for each customer in customers

each invoice in invoices where date <= month_end {
    let payments = bank where bank.invoice == invoice and bank.date <= month_end
    let rate = if currency == "GBP" then 1 else last(rates.pounds where rates.currency == currency and rates.date <= date)
    let full = round(amount * rate)
    let days = month_end - date
    let full_periods = floor(days / 30)
    let disc_pct = min(full_periods * 0.25, 5)
    let disc = round(full * disc_pct / 100)
    let left = full - disc - sum(payments.amount)
    owed[customer] += left
}
give owed
```