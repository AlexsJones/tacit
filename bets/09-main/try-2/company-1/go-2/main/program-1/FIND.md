A company works out what each customer owes at the month end. A program does it, but it does not know a few house rules that nobody wrote down. So some balances come out wrong. Your task is to find ONE of the missing house rules and write it as one line of Tacit, a small language that is explained here.

# How a rule is written
{{text("RULES.md")}}

# The names you can use
{{text("names.md")}}

# The program as it is now
Lines that stand at a waypoint already are house rules that were found and proven. Do not give them again. Look for one that is still missing.

{{program(held)}}

# Balances that are still wrong
"More" means that the right balance is higher than what the program says, "less" that it is lower.

{{wrong(held, 10)}}

# Balances that are right
The missing rule must not change these, unless another missing rule cancels it out.

{{fine(held, 5)}}

{{if count(found) > 0 then text("TRIED.md") else ""}}

# How to go about it
Several other workers look at the same program, each from another side. Your side to start from:

{{angle}}

If nothing comes of it, follow whatever the numbers show.

1. Start with the wrong balances that have the fewest invoices. There the difference is easiest to explain.
2. Find the AMOUNT first: a calculation that gives the difference to the penny. One balance can be a chance hit, so check it on a second one.
3. A difference can be the sum of two or more rules. If one balance does not fit, go on to another. You do not have to explain them all.
4. Then find the CONDITION: what is true where the amount is missing, and not true in the balances that are right? Think of the kind, the currency, the size, the dates, the payments, and the customer's other invoices.
5. A house rule is general and simple, with round numbers. It does not name a single invoice or one particular month.

The amount matters most now. If you are sure of the amount and not of the condition, give your best guess at the condition. Your line will be tried on all past months, and you will then be shown where exactly this amount is missing, so that you can correct the condition.

# Your answer
Say in a few sentences which balances led you to the rule, with the calculation. Then give exactly one line of Tacit, alone in a code block:

```tacit
your line here
```
