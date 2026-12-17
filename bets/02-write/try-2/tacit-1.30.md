Looking at this, I need to:

1. **Identify months with a Friday the 13th** — a 13th is a Friday when the 1st of that month is a Sunday.
2. **Add 0.25% surcharge** to `full` for invoices in such months, before computing `left`.

The surcharge is rounded to the penny (per the percentage rule), then added to `full`. Everything else stays the same.

```tacit
let month_end = date_in("period.txt")
let month_start = first_of_month(month_end)
total owed for each customer in customers

each invoice in invoices where date <= month_end {
    let payments = bank where bank.invoice == invoice and bank.date <= month_end
    let rate = if currency == "GBP" then 1 else last(rates.pounds where rates.currency == currency and rates.date <= date)
    let full = round(amount * rate)
    let surcharge = if weekday(first_of_month(date)) == "Sunday" then round(0.25% of full) else 0
    let left = full + surcharge - sum(payments.amount)
    owed[customer] += left
}
give owed
```

**Reasoning:** The 13th is a Friday iff the 1st is a Sunday (13 − 1 = 12 days = 1 week + 5 days, so Sunday + 5 = Friday). `weekday(first_of_month(date)) == "Sunday"` detects this. The surcharge `round(0.25% of full)` is rounded to the penny, then added to `full` before subtracting payments.