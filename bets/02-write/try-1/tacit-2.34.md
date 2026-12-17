The rule "a customer's balance is never below zero" means that after processing all invoices, any customer whose `owed` total is negative should be set to zero. Since `owed` accumulates across all invoices (including credits that might make it negative), the fix is a simple rule applied after the loop — using `total owed for each customer in customers` to initialize, then clamping at the end.

The cleanest way: add a rule after the loop that sets `owed[customer] = 0` when `owed[customer] < 0`.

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

each customer in customers where owed[customer] < 0 {
    owed[customer] = 0
}

give owed
```