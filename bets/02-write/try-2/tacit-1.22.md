**Reasoning:**

The discount applies to the portion of `full` (already in pounds) that exceeds £10,000. So `full` becomes `full - round(2% of (full - 10000))` when `full > 10000`, and stays unchanged otherwise. This is a one-line change to the `full` computation; everything else (payments, `left`, `owed`) stays the same.

```tacit
let month_end = date_in("period.txt")
let month_start = first_of_month(month_end)
total owed for each customer in customers

each invoice in invoices where date <= month_end {
    let payments = bank where bank.invoice == invoice and bank.date <= month_end
    let rate = if currency == "GBP" then 1 else last(rates.pounds where rates.currency == currency and rates.date <= date)
    let full = round(amount * rate)
    let full = if full > 10000 then full - round(2% of (full - 10000)) else full
    let left = full - sum(payments.amount)
    owed[customer] += left
}
give owed
```