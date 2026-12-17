A company works out what each customer owes at the month end. A program does it, but a few house rules that nobody wrote down are missing from it, so some balances come out wrong. Your job is to find ONE missing house rule and write it as one line of Tacit, a small language that is explained here.

# How rules are written
{{text("RULES.md")}}

# The names you can use
{{text("names.md")}}

# The program as it is now
Rules that were already found are in it. Do not write those again.
```tacit
{{program(held)}}
```

# Balances that are still wrong
"more" means the right balance is higher than what the program says, "less" means it is lower.

{{wrong(held, 8)}}

# Balances that are right
Your rule must leave these as they are.

{{fine(held, 5)}}

{{if count(lines) > 0 then text("ASIDE.md") else ""}}

# Where you should look first
Other workers look for other rules at the same time. This is your part:

{{look}}

If nothing in the balances above fits this, take any other rule that you can see.

# How to go about it
1. Start with the AMOUNT. Take the wrong balances with the fewest invoices, because they are the easiest to read. What number, worked out from the invoices, gives the difference to the penny?
2. Check the same amount on a second wrong balance. More than one rule can be behind one balance, so it need not explain all of them. Look for one that explains several exactly.
3. Pennies tell you where the rounding is. If a percentage of the whole balance is a penny off, try it on each invoice, rounded, and then added up. That means the rule belongs at the invoice waypoint.
4. Then the CONDITION. What do the balances with this difference have in common that the right ones do not have? Think of kind, currency, size, age at the month end, day or month of the date, payments, and the customer. The condition for one invoice can also depend on the customer's other invoices.
5. Prefer a simple condition with round numbers. A rule of a company holds for every month, so do not write one that only fits a single balance or a single date.

Keep the thinking short. A good amount with a rough condition is a fine first try: you will be told what your line did and can improve it.

End with exactly one code block that has exactly one line of Tacit in it, and nothing else:
```tacit
your line
```
