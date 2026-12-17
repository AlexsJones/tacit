Let me think through this:

1. The discount applies to kind 30, EUR invoices where the amount in pounds exceeds £1,000.
2. The discount is 2.5% of the amount in pounds, rounded to the penny.
3. I need to apply this discount to `full` before computing `left`.
4. The condition checks `full > 1000` (the amount in pounds after conversion).
5. I'll add a rule that reduces `full` by 2.5% when the condition holds.

The rule should go after `full` is computed but before `left` is computed. Since `full` is a `let` binding, I need to adjust the calculation. The cleanest way: compute the discount and subtract it from `full` before computing `left`.

```tacit
let month_end = date_in("period.txt")
let month_start = first_of_month(month_end)
total owed for each customer in customers

each invoice in invoices where date <= month_end {
    let payments = bank where bank.invoice == invoice and bank.date <= month_end
    let rate = if currency == "GBP" then 1 else last(rates.pounds where rates.currency == currency and rates.date <= date)
    let full = round(amount * rate)
    let discount = if kind == 30 and currency == "EUR" and full > 1000 then round(2.5% of full) else 0
    let left = full - discount - sum(payments.amount)
    owed[customer] += left
}
give owed
```