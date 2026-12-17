Let me think through this:

1. The surcharge applies to a **customer** (not an invoice), so it must run after the invoice loop.
2. "Has an invoice dated in this month" → any invoice with `date >= month_start and date <= month_end`.
3. "No payment for any of their invoices is dated in this month" → no bank row where `bank.invoice` is one of that customer's invoices and `bank.date >= month_start and bank.date <= month_end`.
4. Add `1.25% of owed[customer]` (rounded to the penny) to `owed[customer]`.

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
}

each customer in customers {
    let has_this_month = any(invoices where invoices.customer == customer and invoices.date >= month_start and invoices.date <= month_end)
    let paid_this_month = any(bank where bank.invoice in (invoices where invoices.customer == customer) and bank.date >= month_start and bank.date <= month_end)
    rule SURCHARGE: when has_this_month and not paid_this_month
        owed[customer] += round(1.25% of owed[customer])
}

give owed
```