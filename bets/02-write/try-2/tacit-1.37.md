Let me think through this:

1. The surcharge applies to invoices dated in the current month (≥ month_start, ≤ month_end), in pounds.
2. I need to check if the average of those invoices' `full` amounts exceeds £3,000.
3. If so, add 1.5% of each such invoice's `full` to `owed[customer]`.
4. This must be a separate pass after the main loop, since `full` is computed inside it and the average depends on all invoices being processed first.

I'll collect qualifying invoices in a `let` list during the main loop, then do a second pass to apply the surcharge.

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
    if date >= month_start then surcharged += [invoice, customer, full]
}

let this_month = surcharged where surcharged[1] == customer
let avg = average(this_month[2])
if avg > 3000 then {
    each row in surcharged {
        owed[row[1]] += round(row[2] * 1.5%)
    }
}

give owed
```

Wait — I need to reconsider the syntax. `let` inside the loop creates a per-row name, but I need to accumulate across rows. Let me use a different approach: collect qualifying invoices into a table-like structure using `+=`, then process after.

Actually, looking at the language more carefully, `surcharged += [invoice, customer, full]` builds a list of rows. Then I can iterate over it. But the `let this_month = surcharged where ...` inside a `each customer` block isn't valid since we're not in a customer loop. Let me restructure:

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
    if date >= month_start then surcharged += [customer, full]
}

each customer in customers {
    let mine = surcharged where surcharged[0] == customer
    let avg = average(mine[1])
    if avg > 3000 then {
        each row in mine {
            owed[customer] += round(row[1] * 1.5%)
        }
    }
}

give owed
```