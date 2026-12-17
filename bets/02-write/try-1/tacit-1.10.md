Looking at the rules:

- The discount applies when `day(date) == 1` (the 1st of any month).
- It's 0.5% off the amount **in pounds** (`full`), so `full` becomes `full - round(0.5% of full)`.
- `left` is then `full - sum(payments.amount)` as before.
- Everything else stays the same.

```tacit
let month_end = date_in("period.txt")
let month_start = first_of_month(month_end)
total owed for each customer in customers

each invoice in invoices where date <= month_end {
    let payments = bank where bank.invoice == invoice and bank.date <= month_end
    let rate = if currency == "GBP" then 1 else last(rates.pounds where rates.currency == currency and rates.date <= date)
    let full = round(amount * rate)
    let full = if day(date) == 1 then full - round(0.5% of full) else full
    let left = full - sum(payments.amount)
    owed[customer] += left
}
give owed
```