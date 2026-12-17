An invoice dated more than 180 days before month end is excluded, along with its payments. The simplest way is to tighten the `where` on the `each` loop so old invoices are never visited, and tighten the `bank` filter so payments to those invoices are also excluded (though they'd be harmless since no matching invoice would be processed).

Adding `and date >= month_end - 180 days` to the invoice loop handles both: old invoices are skipped entirely, and their payments in `bank` are never summed because no `invoice` row exists to match them.

```tacit
let month_end = date_in("period.txt")
let month_start = first_of_month(month_end)
total owed for each customer in customers

each invoice in invoices where date <= month_end and date >= month_end - 180 days {
    let payments = bank where bank.invoice == invoice and bank.date <= month_end
    let rate = if currency == "GBP" then 1 else last(rates.pounds where rates.currency == currency and rates.date <= date)
    let full = round(amount * rate)
    let left = full - sum(payments.amount)
    owed[customer] += left
}
give owed
```