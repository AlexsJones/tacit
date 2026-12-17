Looking at the program, I need to apply a 3% discount to `full` when `kind == 20` and `day(date) >= 16`. The cleanest way is to adjust `full` right after it's computed, before `left` is calculated, so the discount flows naturally into the owed total.

```tacit
let month_end = date_in("period.txt")
let month_start = first_of_month(month_end)
total owed for each customer in customers

each invoice in invoices where date <= month_end {
    let payments = bank where bank.invoice == invoice and bank.date <= month_end
    let rate = if currency == "GBP" then 1 else last(rates.pounds where rates.currency == currency and rates.date <= date)
    let full = round(amount * rate)
    rule DISCOUNT:  when kind == 20 and day(date) >= 16   full -= 3% of full
    let left = full - sum(payments.amount)
    owed[customer] += left
}
give owed
```

**Reasoning:** The rule fires only when `kind == 20` and the invoice date falls on the 16th or later. It reduces `full` by `3% of full` (rounded to the penny per the spec). Since `left` is computed after the rule, the discount is already reflected in what gets added to `owed`. Nothing else is touched.