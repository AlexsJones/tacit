Looking at the rule: I need to find customers with 2+ kind-50 invoices dated in the current month (on or before month_end), then add £75 once per such customer.

The cleanest approach is a separate `each customer` loop after the main loop, counting qualifying invoices and adding £75 if the count is 2 or more.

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
    let k50 = invoices where customer == customer and kind == 50 and date >= month_start and date <= month_end
    if count(k50) >= 2 then owed[customer] += 75
}

give owed
```