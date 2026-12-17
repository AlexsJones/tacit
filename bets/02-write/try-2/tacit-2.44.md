Looking at this, I need to:

1. **Skip kind-40 invoices under £50** — the `full` value is the amount in pounds, so I add a `skip` rule right after `full` is computed.
2. **Exclude those payments from other invoices' `left`** — I add a condition to the `bank` filter so payments belonging to skipped samples are never counted.

The condition "is this payment a sample payment?" is: the payment's invoice is kind 40, same currency, and that invoice's amount in pounds is under 50.

```tacit
let month_end = date_in("period.txt")
let month_start = first_of_month(month_end)
total owed for each customer in customers

each invoice in invoices where date <= month_end {
    let payments = bank where bank.invoice == invoice and bank.date <= month_end
                     and not (bank.invoice in (invoices where kind == 40 and amount * rate < 50))
    let rate = if currency == "GBP" then 1 else last(rates.pounds where rates.currency == currency and rates.date <= date)
    let full = round(amount * rate)
    rule:  when kind == 40 and full < 50   skip
    let left = full - sum(payments.amount)
    owed[customer] += left
}
give owed
```

**Reasoning:**
- The `skip` rule fires after `full` is computed, so it can use `full < 50` (already rounded to the penny).
- The `payments` filter excludes any payment whose invoice is a kind-40 sample (same currency, amount in pounds under 50), so `left` on other invoices is never reduced by a sample's payments.
- Everything else — the `total`, the `owed[customer] += left`, the rate lookup, the date filters — is unchanged.