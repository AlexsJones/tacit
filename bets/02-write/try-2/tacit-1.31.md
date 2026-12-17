Looking at this, I need to:

1. Identify customers with invoices in more than one currency (dated ≤ month_end)
2. For those customers, add 1% of `full` to each invoice's `left`

The surcharge must be added **after** `left` is computed (since it depends on `full`), and I need to know which customers are multi-currency before the main loop.

```tacit
let month_end = date_in("period.txt")
let month_start = first_of_month(month_end)
total owed for each customer in customers

let multi = customers where count(invoices where invoices.customer == customer and invoices.date <= month_end where invoices.currency != first(invoices where invoices.customer == customer and invoices.date <= month_end).currency) > 0

each invoice in invoices where date <= month_end {
    let payments = bank where bank.invoice == invoice and bank.date <= month_end
    let rate = if currency == "GBP" then 1 else last(rates.pounds where rates.currency == currency and rates.date <= date)
    let full = round(amount * rate)
    let left = full - sum(payments.amount)
    if customer in multi then left += round(1% of full)
    owed[customer] += left
}
give owed
```

**Reasoning:**
- `multi` collects customers who have at least one invoice (≤ month_end) whose currency differs from their first invoice's currency — i.e., more than one currency.
- Inside the loop, after computing `left`, if the customer is multi-currency, 1% of `full` (rounded to the penny) is added to `left`.
- Everything else is unchanged.