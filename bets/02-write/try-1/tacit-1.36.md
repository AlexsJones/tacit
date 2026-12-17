Looking at the existing program, I need to add a 1% surcharge on `left` when any payment is dated more than 30 days after the invoice. The `any(...)` aggregate on `payments` lets me detect this condition. The surcharge applies after `left` is computed, before `owed[customer] += left`.

```tacit
let month_end = date_in("period.txt")
let month_start = first_of_month(month_end)
total owed for each customer in customers

each invoice in invoices where date <= month_end {
    let payments = bank where bank.invoice == invoice and bank.date <= month_end
    let rate = if currency == "GBP" then 1 else last(rates.pounds where rates.currency == currency and rates.date <= date)
    let full = round(amount * rate)
    let left = full - sum(payments.amount)
    let surcharge = if any(payments.date > date + 30 days) then round(1% of left) else 0
    owed[customer] += left + surcharge
}
give owed
```

**Reasoning:**
- `any(payments.date > date + 30 days)` checks whether any payment (already filtered to `<= month_end`) arrived more than 30 days after the invoice date.
- If true, `round(1% of left)` computes the surcharge rounded to the penny; otherwise it's 0.
- The surcharge is added to `left` in the `owed` accumulation. Nothing else is changed.