**Reasoning:**

- The rule applies to kind 10 invoices where `full < 100` (the amount in pounds).
- `ceil(full)` rounds up to the next whole pound.
- The rule must run **before** `left` is computed, so `left` uses the adjusted `full`.
- A `let` with `if` is the cleanest way to conditionally adjust `full` without disturbing anything else.

```tacit
let month_end = date_in("period.txt")
let month_start = first_of_month(month_end)
total owed for each customer in customers

each invoice in invoices where date <= month_end {
    let payments = bank where bank.invoice == invoice and bank.date <= month_end
    let rate = if currency == "GBP" then 1 else last(rates.pounds where rates.currency == currency and rates.date <= date)
    let full = round(amount * rate)
    let full = if kind == 10 and full < 100 then ceil(full) else full
    let left = full - sum(payments.amount)
    owed[customer] += left
}
give owed
```