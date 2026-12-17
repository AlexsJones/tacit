Looking at this, I need to:

1. **Track which invoices are "paid"** (left ≤ 0) per customer, counting only invoices dated in the current month and up to month_end.
2. **After the invoice loop**, for each customer: if ≥ 80% of their in-month invoices are paid, deduct 1% of their balance (rounded to the penny).

The `total owed` initialises `owed[customer]` to 0.00 for every customer, so I can safely use `paid_count[customer] += 1` and `total_count[customer] += 1` inside the loop without worrying about missing keys.

```tacit
let month_end = date_in("period.txt")
let month_start = first_of_month(month_end)
total owed for each customer in customers

each invoice in invoices where date <= month_end {
    let payments = bank where bank.invoice == invoice and bank.date <= month_end
    let rate = if currency == "GBP" then 1 else last(rates.pounds where rates.currency == currency and rates.date <= date)
    let full = round(amount * rate)
    let left = full - sum(payments.amount)
    owed[customer] += left
    if date >= month_start then {
        total_count[customer] += 1
        if left <= 0 then paid_count[customer] += 1
    }
}

each customer in customers {
    if total_count[customer] > 0 and paid_count[customer] * 5 >= total_count[customer] then {
        owed[customer] -= round(owed[customer] * 1%)
    }
}

give owed
```

**Key points:**
- `paid_count[customer] * 5 >= total_count[customer]` is the integer-safe way to express ≥ 80%.
- The discount block only runs for customers who have at least one invoice this month (`total_count[customer] > 0`).
- `round(owed[customer] * 1%)` rounds the 1% deduction to the nearest penny, as required.
- Nothing else in the original logic is changed.