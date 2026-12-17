**Reasoning:**

- The weekend surcharge is 1% of the amount in pounds, rounded to the penny.
- It applies only to invoices dated Saturday or Sunday (`weekday(date)` returns text like "Saturday").
- It should be added to `full` before computing `left`, so the surcharge is included in what the customer owes.
- A new rule between `full` and `left` does this cleanly without disturbing anything else.

```tacit
let month_end = date_in("period.txt")
let month_start = first_of_month(month_end)
total owed for each customer in customers

each invoice in invoices where date <= month_end {
    let payments = bank where bank.invoice == invoice and bank.date <= month_end
    let rate = if currency == "GBP" then 1 else last(rates.pounds where rates.currency == currency and rates.date <= date)
    let full = round(amount * rate)
    rule SURCHARGE:  when weekday(date) in ["Saturday", "Sunday"]   full += round(1% of full)
    let left = full - sum(payments.amount)
    owed[customer] += left
}
give owed
```