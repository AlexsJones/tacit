Looking at the rules:

- "Not fully paid" means `left > 0`
- "90 or more days before month end" means `month_end - date >= 90 days`
- The £15 surcharge should be added to `left` before it's accumulated into `owed[customer]`

The surcharge is computed after `left` is known, so it goes as a new `let` between `left` and the `owed` accumulation.

```tacit
let month_end = date_in("period.txt")
let month_start = first_of_month(month_end)
total owed for each customer in customers

each invoice in invoices where date <= month_end {
    let payments = bank where bank.invoice == invoice and bank.date <= month_end
    let rate = if currency == "GBP" then 1 else last(rates.pounds where rates.currency == currency and rates.date <= date)
    let full = round(amount * rate)
    let left = full - sum(payments.amount)
    let left = if left > 0 and month_end - date >= 90 days then left + 15 else left
    owed[customer] += left
}
give owed
```