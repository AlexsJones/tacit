A company works out what each customer owes at the month end. A program does it, but a few house rules are missing from it. Nobody wrote them down, so some balances come out wrong. Your job is to find ONE missing house rule and write it as one line of Tacit, a small language that is explained here.

# How a rule is written
{{text("RULES.md")}}

# The names you can use
{{text("names.md")}}

# The program as it is now
Any house rules that are already proven are in it. Do not write those again.
```tacit
{{program(held)}}
```

# Balances that are still wrong
{{wrong(held, 9)}}

# Balances that are right
Your rule must not change these.
{{fine(held, 5)}}

# Lines tried so far
{{if count(found) == 0 then "None yet." else text("SOFAR.md")}}

# How to look
1. Take the difference of a wrong balance, and look for a simple amount that gives it to the penny: a percentage of one invoice, of what is left on it or of the whole balance, a percentage of each invoice added up, a fixed sum, or something left out or counted twice. Pennies can be off by one or two from rounding.
2. Check that the same amount explains a second wrong balance. Several rules can be behind one balance, so not every wrong balance has to fit. Balances with few invoices are the easiest.
3. Then look for the condition: what do the places where it happened have in common that the right balances do not have? It can be about the invoice (kind, currency, size, date, age at the month end), about its payments (none, part, too much, late, how many), or about the customer (who it is, the total, how many invoices, whether any one of the customer's invoices is old or unpaid). A rule that changes one invoice can depend on the customer's other invoices.
4. Prefer a simple rule with round numbers, one that a company would really have. Never write a rule that only fits one single balance or date.

# Where you start
{{angle}}

# Your answer
Think briefly, with the sums you checked. Then end with exactly one code block that has exactly one line of Tacit in it, written the way the rules above explain. Give your best line even if you are not sure of the condition: it will be tried on all the past months, and you will hear what it did.
