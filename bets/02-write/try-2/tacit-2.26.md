**Reasoning:**

- Track which kind-50 customers have been seen so far with a `total seen for each customer`.
- Before computing `full`, check if `kind == 50` and the customer already has a seen kind-50 invoice. If so, apply 50% off (rounded to the penny) to get `full`; otherwise `full` is unchanged.
- Increment `seen[customer]` after the check so the next kind-50 invoice for that customer also gets discounted.

```tacit
let month_end = date_in("period.txt")
let month_start = first_of_month(month_end)
total owed for each customer in customers
total seen for each customer in customers

each invoice in invoices where date <= month_end {
    let payments = bank where bank.invoice == invoice and bank.date <= month_end
    let rate = if currency == "GBP" then 1 else last(rates.pounds where rates.currency == currency and rates.date <= date)
    let full = round(amount * rate)
    rule kind50:  when kind == 50 and seen[customer] > 0   full = round(full * 50%)
    rule mark:  when kind == 50   seen[customer] += 1
    let left = full - sum(payments.amount)
    owed[customer] += left
}
give owed
```