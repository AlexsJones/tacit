Looking at the program, the only change needed is in the `rate` calculation: when `kind == 20` and `currency == "USD"`, multiply the looked-up rate by 1.01 before rounding.

```tacit
let month_end = date_in("period.txt")
let month_start = first_of_month(month_end)
total owed for each customer in customers

each invoice in invoices where date <= month_end {
    let payments = bank where bank.invoice == invoice and bank.date <= month_end
    let rate = if currency == "GBP" then 1 else last(rates.pounds where rates.currency == currency and rates.date <= date)
    let rate = if kind == 20 and currency == "USD" then rate * 1.01 else rate
    let full = round(amount * rate)
    let left = full - sum(payments.amount)
    owed[customer] += left
}
give owed
```