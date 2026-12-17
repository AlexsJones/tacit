Looking at the program, `full` is the invoice amount in pounds. The 5% discount applies only to kind 10 invoices, so I need to adjust `full` before `left` is computed. The cleanest way is to modify the `full` line with an `if` expression — no new rule needed, and nothing else changes.

```tacit
let month_end = date_in("period.txt")
let month_start = first_of_month(month_end)
total owed for each customer in customers

each invoice in invoices where date <= month_end {
    let payments = bank where bank.invoice == invoice and bank.date <= month_end
    let rate = if currency == "GBP" then 1 else last(rates.pounds where rates.currency == currency and rates.date <= date)
    let full = if kind == 10 then round(amount * rate) - round(5% of round(amount * rate)) else round(amount * rate)
    let left = full - sum(payments.amount)
    owed[customer] += left
}
give owed
```

**Reasoning:** Kind 10 gets 5% off its pound amount. The discount `5% of round(amount * rate)` is rounded to the penny (as Tacit does automatically), then subtracted from the already-rounded `full`. All other invoices are unaffected. The `left` calculation and everything else remain identical.