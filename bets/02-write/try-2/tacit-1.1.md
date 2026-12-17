Kind 50 invoices are skipped entirely — the `skip` action leaves the row out, so it never reaches `owed[customer] += left`, and its payments in `bank` are never subtracted either (they only matter inside the loop iteration for that invoice).

```tacit
let month_end = date_in("period.txt")
let month_start = first_of_month(month_end)
total owed for each customer in customers

each invoice in invoices where date <= month_end {
    rule SKIP50:  when kind == 50   skip
    let payments = bank where bank.invoice == invoice and bank.date <= month_end
    let rate = if currency == "GBP" then 1 else last(rates.pounds where rates.currency == currency and rates.date <= date)
    let full = round(amount * rate)
    let left = full - sum(payments.amount)
    owed[customer] += left
}
give owed
```