date
kind
currency
amount
rate
full
paid
left
month_end - date
date - month_start
day(date)
month(date)
weekday(date)
currency == "GBP"
rate == 1
full - amount
count(payments)
sum(payments.amount)
paid == 0
paid == full
left > 0
left == full
last_of_month(date) == date
first(payments.date)
last(payments.date)
month_end - last(payments.date)
any(payments.date > month_end)
all(payments.amount > 0)
count(mine)
count(mine where mine.date < date)
sum(mine.left)
sum(mine.amount where mine.kind == kind)
count(mine where mine.currency == currency)
sum(mine.left where mine.kind == kind)
sum(mine.left where mine.date < date)
count(mine where mine.left > 0)
max(mine.date)
date - min(mine.date)
any(mine.date < date and mine.left > 0)
kind in [10, 20]
balance
sum(mine.amount)
sum(mine.full)
sum(mine.paid)
count(mine where mine.left == 0)
sum(mine.left where mine.kind == 10)
sum(mine.left where mine.kind == 20)
count(mine where mine.currency == "GBP")
count(mine where mine.currency != "GBP")
sum(mine.left where mine.currency != "GBP")
min(mine.date)
month_end - max(mine.date)
month_end - min(mine.date)
max(mine.left)
min(mine.left)
average(mine.left)
sum(mine.left where mine.date < month_start)
sum(mine.left where mine.date >= month_start)
sum(mine.left where mine.date < add_months(month_end, -3))
sum(mine.left where mine.date < add_months(month_end, -6))
sum(mine.left where mine.date < add_months(month_end, -12))
all(mine.left >= 0)
any(mine.left < 0)
sum(mine.full) - sum(mine.paid)
sum(mine.left) - balance
count(mine where mine.paid > 0)
customer
