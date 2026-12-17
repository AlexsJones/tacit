**Reasoning:**

- After the invoice loop, iterate over each customer.
- If `owed[customer]` is negative, leave it alone.
- Otherwise, round it down to the nearest whole pound with `floor(...)`.

```tacit
let month_end = date_in("period.txt")
let month_start = first_of_month(month_end)
total owed for each customer in customers

each invoice in invoices where date <= month_end {
    let payments = bank where bank.invoice == invoice and bank.date <= month_end
    let rate = if currency == "GBP" then 1 else last(rates.pounds where rates.currency == currency and rates.date <= date)
    let full = round(amount * rate)
    let left = full - sum(payments.amount)
    owed[customer] += left
}

each customer in customers {
    rule: when owed[customer] >= 0   owed[customer] = floor(owed[customer])
}

give owed
```