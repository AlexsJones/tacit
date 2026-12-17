Let me think through this:

1. The discount applies to kind 50 invoices: £25 off if any payment dated in this month (month_start to month_end) was for an invoice of the same customer.
2. I need to check if the customer had any payment this month on any of their invoices.
3. The discount reduces `full` by 25, so `left` becomes smaller (or the invoice is fully covered).
4. I'll add a `let` to compute whether the discount applies, then subtract it from `full`.

The condition: any payment in bank where the payment's invoice belongs to the same customer and the payment date is within this month. I need to find invoices of the same customer, then check if any bank payment references those invoices with a date in the month.

```tacit
let month_end = date_in("period.txt")
let month_start = first_of_month(month_end)
total owed for each customer in customers

each invoice in invoices where date <= month_end {
    let payments = bank where bank.invoice == invoice and bank.date <= month_end
    let rate = if currency == "GBP" then 1 else last(rates.pounds where rates.currency == currency and rates.date <= date)
    let full = round(amount * rate)
    let discount = if kind == 50 and any(bank.date >= month_start and bank.date <= month_end where bank.invoice in (invoices where invoices.customer == customer).invoice) then 25 else 0
    let left = full - discount - sum(payments.amount)
    owed[customer] += left
}
give owed
```