A company works out what each customer owes at the month end. A program does this, but the company has a few house rules that nobody wrote down, so some balances come out wrong. Your job is to find ONE of the missing rules and write it as one line of Tacit, a small language that is explained below.

# The program as it is now
Rules that are already found are in it. Do not write those again.

```tacit
{{program(held)}}
```

# How a rule is written
{{text("RULES.md")}}

# The names you can use
{{text("names.md")}}

# Balances that are wrong now
"More" means that the right balance is higher than what the program says, "less" that it is lower.

{{shown}}

# Balances that are right now
Your rule must leave these as they are.

{{fine(held, 4)}}

# What is left over most often, over all wrong balances
{{each_line(clues(held, 8))}}

{{if count(guesses) > 0 then text("GUESSES.md") else ""}}

# Your task
{{task}}

# How to go about it
1. Several rules can be behind one wrong balance, and their amounts add up or cancel out. A difference can be, for example, a percentage of something plus a round amount. Your line has to explain only one of these parts, so it need not make every balance above right.
2. Work out where the amount comes from. Is it a fixed amount, once per customer or once per invoice? Is it a percentage, and of what: the balance, one invoice, what is left on it, a payment? Is it exactly what is left on one invoice, or a part of it? Check it with the numbers of at least two balances.
3. Work out when it happens. Compare the wrong balances with the right ones: the kind of invoice, the currency, the customer, how old the invoice is, the month or the day, whether and when it was paid, paid too little or too much, the size of an amount, how many invoices there are. Use only what the names above can tell you.
4. Prefer a simple rule that a company would really have, with round numbers for limits and rates. Never write a rule for a single balance or a single date.
5. Choose the waypoint that fits: the customer one for a rule about the whole balance, the invoice one for a rule about single invoices.
6. Check the sign: "more" has to make the balance higher, "less" has to make it lower.

Keep your reasoning short. Then end with exactly one code block that holds exactly one line of Tacit, your rule, written the way explained above. Give a line even if you are not sure: it is tried on all past months, and you hear what it did.
