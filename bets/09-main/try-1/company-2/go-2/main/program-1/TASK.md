A company works out what each customer owes at the month end. A program does it, but a few house rules are missing from it, because nobody wrote them down. So some balances come out wrong. Your job is to find ONE missing house rule and write it as one line of Tacit, a small language that is explained here.

# How a rule is written
{{text("RULES.md")}}

# The names you can use
{{text("names.md")}}

# The program as it is now
Rules that are already found are in it. Do not write those again.
```
{{program(held)}}
```

# Balances that are still wrong
"More" means that the right balance is higher than what the program says, "less" that it is lower.

{{wrong(held, 10)}}

# Balances that are right already
Your rule must not change these.

{{fine(held, 5)}}

# Lines that others tried and that are not in the program
{{if count(found) == 0 then "None yet." else "Each with how many balances it puts right and spoils on its own. One that puts many right and spoils a few is often nearly the right rule, with a condition missing or a number slightly off."}}

{{aside(held, found, 8)}}

# A first suspicion
In two balances that were looked at by hand, the difference was 0.75% of the customer's invoices in EUR, added on top, rounded for each invoice. Both had no payments, so it is not known whether the rule has a further condition, or whether it goes by the full amount or by what is left. If the program above has no such rule yet, it is still open.

# Where you should look
Several workers are looking at the same time, each in another place, so that they do not all find the same rule. Your place:

{{if worker == 1 and count(held) == 0 then "Test the first suspicion on the balances above, work out its exact form, and write that line." else ""}}
{{if worker == 1 and count(held) > 0 then "The invoice itself: its kind, its currency, and whether its amount is above or below some limit." else ""}}
{{if worker == 2 then "The payments: invoices paid late, paid early, paid in part, paid in several payments, paid too much, or with a small rest left over." else ""}}
{{if worker == 3 then "The customer as a whole: a balance above or below some limit, a balance below zero, how many invoices there are, or how one invoice of the customer bears on another." else ""}}
{{if worker == 4 and count(found) == 0 then "Dates and kinds: how old an invoice is at the month end, when in the month or year it was written, and whether one kind of invoice is treated differently." else ""}}
{{if worker == 4 and count(found) > 0 then "The lines that others tried, above. Take the most promising one, work out why it spoils or misses balances, and write it correctly. If none is promising, look at dates: how old an invoice is, and when in the month or year it was written." else ""}}

If your place clearly shows nothing, take any other rule that the balances show. Unless your place is the first suspicion, leave that one to the worker who has it, and subtract its part from a difference before you look at what remains.

# How to go about it
1. Start with the wrong balances that have the fewest invoices. There the difference is easiest to explain.
2. Ask what the difference is: a fixed sum, a percentage of one invoice, a percentage of the whole balance, or an entire invoice that should count or should not. Calculate it.
3. Find what the balances with the same kind of difference have in common, and what the right ones do not have.
4. Check your rule by calculation on at least two wrong balances and on the right ones.

Keep in mind:
- Several rules can be behind one wrong balance. Your rule need not explain every difference, only its own part exactly.
- House rules are simple, and their numbers are usually round: a limit such as 5000, a percentage such as 2%, a number of days such as 30. The examples only show you between which values a limit lies, so choose the round number there.
- The rule has to hold in new months too. Do not write a line that fits only one balance, such as one that asks for an exact date or an exact amount.

# Your answer
First your reasoning, in brief. Then exactly one code block with exactly one line of Tacit in it, in the form that was explained above. Always give a line, even if you are not sure: it is tried on all past months, and you hear what it did.
