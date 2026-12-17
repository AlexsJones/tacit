Invoices dated on the 1st, 2nd, or 3rd of the month-end month are excluded. Since the existing loop already filters `date <= month_end`, I just need to add `day(date) > 3` to the `where` clause. This naturally excludes those payments too, because `bank.invoice == invoice` won't match any skipped invoice.

```tacit
let month_end = date_in("period.txt")
let month_start = first_of_month(month_end)
total owed for each customer in customers

each invoice in invoices where date <= month_end and day(date) > 3 {
    let payments = bank where bank.invoice == invoice and bank.date <= month_end
    let rate = if currency == "GBP" then 1 else last(rates.pounds where rates.currency == currency and rates.date <= date)
    let full = round(amount * rate)
    let left = full - sum(payments.amount)
    owed[customer] += left
}
give owed
```