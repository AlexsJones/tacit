A company works out what each customer owes at the month end. It has house rules that nobody wrote down. A rule may be in force for some customers only. This is what one of them does, and we do not know when it does it:

`{{line}}`

# Where it happened, and where it did not
{{places_of}}

# How Tacit is written
{{text("RULES.md")}}

# The names you can use
{{text("names.md")}}

# Facts that are looked at already
A fact is one expression in Tacit that gives a number, a text, or true or false for one row of the waypoint that the line names.

```
{{known}}
```

# Your task
Name up to 15 more facts that could tell the places where it happened from those where it did not. Compare the places first: what do those where it happened have in common, in the invoice, its dates, its payments, or the customer's other invoices? Then write facts that would show it, and some others that a company could look at. Tacit tries all limits and combinations itself, so `month_end - date` is a fact and `month_end - date > 30` is not. Do not repeat facts from the list.

Keep your reasoning short. Then end with exactly one code block: one expression on each line, and nothing else in it.
