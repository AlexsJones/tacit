Looking at this, I need to:

1. **Before the main loop**, find which (customer, year, month) combos have no payments in that calendar month (only counting payments ≤ month_end).
2. **Inside the loop**, after computing `full`, add 2% surcharge if the invoice's customer and month are in that set.

The surcharge is based on `full` (pounds), and `left` is then `full_with_surcharge - payments`.

```tacit
let month_end = date_in("period.txt")
let month_start = first_of_month(month_end)
total owed for each customer in customers

let no_pay = set()
each inv in invoices where inv.date <= month_end {
    let p = bank where bank.invoice == inv and bank.date <= month_end
    if count(p) == 0 then no_pay += [inv.customer, year(inv.date), month(inv.date)]
}

each invoice in invoices where date <= month_end {
    let payments = bank where bank.invoice == invoice and bank.date <= month_end
    let rate = if currency == "GBP" then 1 else last(rates.pounds where rates.currency == currency and rates.date <= date)
    let full = round(amount * rate)
    let full = if [customer, year(date), month(date)] in no_pay then full + round(2% of full) else full
    let left = full - sum(payments.amount)
    owed[customer] += left
}
give owed
```

**Reasoning:** The pre-pass collects every (customer, year, month) where *all* invoices of that customer in that month have zero payments (≤ month_end). In the main loop, if the current invoice's (customer, year, month) is in that set, 2% of `full` (rounded to the penny) is added to `full` before computing `left`. Everything else is unchanged.