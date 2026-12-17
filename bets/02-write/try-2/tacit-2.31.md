Looking at the program: `left = full - sum(payments.amount)` can go negative when overpayment occurs. The fix is to clamp it at zero — `max(0, ...)` — so no credit is given and nothing is subtracted from `owed`.

```tacit
let month_end = date_in("period.txt")
let month_start = first_of_month(month_end)
total owed for each customer in customers

each invoice in invoices where date <= month_end {
    let payments = bank where bank.invoice == invoice and bank.date <= month_end
    let rate = if currency == "GBP" then 1 else last(rates.pounds where rates.currency == currency and rates.date <= date)
    let full = round(amount * rate)
    let left = max(0, full - sum(payments.amount))
    owed[customer] += left
}
give owed
```