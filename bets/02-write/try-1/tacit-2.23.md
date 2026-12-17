**Reasoning:**

- The discount applies to kind 30 invoices whose pound amount (`full`) is between 500 and 2000 inclusive.
- It must be applied before computing `left`, so `left` reflects the reduced amount.
- A single `rule` line with no `when` (applies to every row) and a conditional action handles it cleanly.

```tacit
let month_end = date_in("period.txt")
let month_start = first_of_month(month_end)
total owed for each customer in customers

each invoice in invoices where date <= month_end {
    let payments = bank where bank.invoice == invoice and bank.date <= month_end
    let rate = if currency == "GBP" then 1 else last(rates.pounds where rates.currency == currency and rates.date <= date)
    let full = round(amount * rate)
    rule DISCOUNT:  full >= 500 and full <= 2000 and kind == 30   full -= 20
    let left = full - sum(payments.amount)
    owed[customer] += left
}
give owed
```