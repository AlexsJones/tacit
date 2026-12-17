**Reasoning:**

- After the invoice loop, iterate over each customer.
- Check if any invoice for that customer falls within the 90-day window: `date >= month_end - 90 days` and `date <= month_end`.
- If none found, add £150 to their owed balance.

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
    let recent = invoices where invoices.customer == customer and invoices.date >= month_end - 90 days and invoices.date <= month_end
    rule: when count(recent) == 0   owed[customer] += 150
}

give owed
```