Let me think through this:

- "No invoice dated in this month" means no invoice with `date >= month_start` and `date <= month_end` for that customer.
- After the main loop, I need to check each customer: if they have zero invoices in the current month, add £50 to their owed balance.
- I can use `count(invoices where invoices.customer == customer and invoices.date >= month_start and invoices.date <= month_end)` to check.
- This should go after the main loop but before `give owed`.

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
    let n = count(invoices where invoices.customer == customer and invoices.date >= month_start and invoices.date <= month_end)
    rule: when n == 0   owed[customer] += 50
}

give owed
```