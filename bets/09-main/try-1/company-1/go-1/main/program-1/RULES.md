# Rules in Tacit
A program works through tables, row by row, from top to bottom. Every `.csv` file is a table with the file's name.

```tacit
each invoice in invoices where date <= month_end {     // one row at a time. Its columns are written by their plain names
    let payments = bank where bank.invoice == invoice   // the rows of another table. Its columns are written bank.COLUMN
    let left = amount - sum(payments.amount)
    rule NAME:  when CONDITION   ACTION                 // one rule, one line
    owed[customer] += left
}
```
- **A rule** does its ACTION on the rows where its CONDITION is true. Leave out `when` if it is for every row. Two actions are separated by `;`.
- **An action** is `skip` (leave the row out, and go on to the next one) or a change: `NAME = X`, `NAME += X`, `NAME -= X`, `NAME *= X`. A rule sees what the lines above it have done, so its place matters.
- **A rule on its own line** says where it belongs: `rule NAME at WAYPOINT: when CONDITION ACTION`. It stands outside the braces, and it runs where the program says `waypoint WAYPOINT`. It can be added or taken out without touching anything else.
- **A rule has to earn its place.** Tacit measures it on past months, and takes it in only if it puts wrong balances right and spoils none that were right.
- **Rules at a waypoint do not see each other.** Each looks at the books as they were worked out, and what they add and take off is added up. Their order makes no difference, and any of them can be taken out.
- **`money NAME = X`** makes an amount that is always kept to the penny. `left -= 15% of full` and `left -= full * 0.15` come to the same.
- **`let NAME = X`** makes a new name. `if C then X else Y` picks one of two values.
- **Conditions:** `==  !=  <  <=  >  >=  and  or  not  in`, as in `kind in [10, 20]`. Text is in double quotes. Dates are written 2026-02-28.
- **Several values:** `payments.amount` is one value for each of those rows. Use `sum(...)`, `count(...)`, `min(...)`, `max(...)`, `first(...)`, `last(...)`, `average(...)`, and for conditions `any(payments.date > date)` or `all(...)`. `count(payments)` is how many rows there are. `min(X, Y)` and `max(X, Y)` also pick between two numbers.
- **What is worked out for each row is remembered.** After the invoices have been gone through, `invoices.left` is what `left` was for each of them, and `sum(invoices.left where invoices.kind == 20)` adds up some of them.
- **Filter again** with `where`: `sum(payments.amount where payments.date > date)`. A table can be gone through again: `invoices where invoices.customer == customer`.
- **Numbers** are exact. `5% of X` is rounded to the penny, and so is `round(X)`. Also `floor(X)`, `ceil(X)`, `abs(X)`.
- **Dates:** `date + 7 days`, and `one - other` is a number of days. `first_of_month(D)`, `last_of_month(D)`, `add_months(D, N)`, `day(D)`, `month(D)`, `year(D)`, `weekday(D)`, which is text such as "Monday".
- **Text:** `contains(T, PART)`, `starts_with(T, PART)`, `ends_with(T, PART)`. Capitals make no difference to these.
- **Totals:** `total NAME for each COLUMN in TABLE` makes one amount for each, from 0.00, used as `NAME[customer]`. `each customer in customers { ... }` after the invoices can change what each customer owes.
