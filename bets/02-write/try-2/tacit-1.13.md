Looking at this, I need to add a 10% discount for invoices dated 121–180 days before month end. The discount applies to `full` (the amount in pounds) before computing `left`. I'll insert a `let` line that adjusts `full` based on the day difference.

```tacit
let month_end = date_in("period.txt")
let month_start = first_of_month(month_end)
total owed for each customer in customers

each invoice in invoices where date <= month_end {
    let payments = bank where bank.invoice == invoice and bank.date <= month_end
    let rate = if currency == "GBP" then 1 else last(rates.pounds where rates.currency == currency and rates.date <= date)
    let full = round(amount * rate)
    let days_ago = month_end - date
    let full = if days_ago >= 121 and days_ago <= 180 then full - round(10% of full) else full
    let left = full - sum(payments.amount)
    owed[customer] += left
}
give owed
```

**Reasoning:**
- `month_end - date` gives the number of days between the invoice date and month end.
- If that's between 121 and 180 (inclusive), subtract 10% of `full` (rounded to the penny) from `full`.
- Everything else—payment filtering, rate lookup, `left` calculation, accumulation—stays exactly the same.