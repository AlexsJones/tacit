A company works out what each customer owes at the month end. A Python program does this, but the company has house rules that nobody wrote down, and we do not know how many, so some balances come out wrong. Each rule changes the amount on some invoices, or the balance of some customers. A rule may be in force for some customers only. Several rules can be behind one wrong balance, and then their amounts add up. A rule works from the plain figures: it does not see what another rule has changed. The amount of each rule is rounded to the penny by itself.

You are one of several workers on this, and each of you has one turn. There are {all} past balances to go by, from 60 month ends.

# The best program so far
It gets {right} of the {all} past balances right.
```python
{program}```

# The files of one month end
- `period.txt`: the month end.
- `customers.csv`: customer.
- `invoices.csv`: invoice, customer, date, kind, currency, amount.
- `bank.csv`: date, invoice, amount. These are the payments.
- `rates.csv`: date, currency, pounds.

# Notes from the workers before you
{notes}
# Wrong balances with few invoices
{simplest}
# Other wrong balances
{wrong}
# Your task
Find house rules, and build them into the program. Take wrong balances with one or two invoices. Is the difference a round sum, such as 25.00? Or a share of something: of one invoice's pounds, of what is left on it, of the whole balance, or of the part above a round limit? See if the same simple number comes out in two or more balances.

Your program is run on all 60 past months. It takes the place of the best one only if it gets more balances right. Whether it does or not, your note goes to the workers after you.

Keep your reasoning short. Then end with these two things:
1. A line that says `NOTE`, and under it at most five short lines for the others: what you found, and what you tried that did not fit.
2. Exactly one code block with the complete program. It must still define `close()`, use only the standard library, and not run anything by itself.
