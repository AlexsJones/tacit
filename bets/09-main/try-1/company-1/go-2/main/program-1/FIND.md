A company works out what each customer owes at the month end. A program does it, but some balances come out wrong, because the company has a few house rules that nobody wrote down. Your job is to find ONE of the missing rules and write it as one line of Tacit, a small language that is explained below.

# The program
Lines that stand at a waypoint already are proven rules. Do not give them again. Find a rule that is still missing.

```tacit
{{program(held)}}
```

# How a rule is written
{{text("RULES.md")}}

# The names you can use
{{text("names.md")}}

# Balances that are still wrong
{{wrong(held, 10)}}

# Balances that are right
A rule must leave these as they are.

{{fine(held, 5)}}

# Lines that others tried and that are not proven
The numbers say how many balances each puts right and spoils on its own. One that puts many right and spoils a few may be nearly the right rule: you can correct it. Do not repeat one unchanged.

{{others}}

# Where to look first
Others are looking at the same time in other places. You start here:

{{look}}

If you find nothing there, take any other pattern that you see.

# How to find a rule
1. Start with the wrong balances that have the fewest invoices. Look at the difference between what the program says and what is right.
2. Is the same difference there in several balances? Then it may be a fixed amount, for each customer or for each invoice. If not, divide the difference by the amount of an invoice, by what is left on it, by a payment, or by the whole balance. A round percentage is a strong sign. A percentage can also be taken only on the part above some limit.
3. More than one rule can be behind one difference. If a difference does not fit, try whether it is the sum of two simple parts. Your line needs to explain only one of them.
4. Ask when the rule applies: which kind, currency, customer, age, size, or way of paying? Compare with the right balances, where it must not apply. Prefer a simple condition and round numbers.
5. Check your line by calculating it on two wrong balances and one right one. Mind the direction: "less" means that the customer owes less than the program says.

Do not write a rule that fits only one single balance, and do not name a particular date or amount just to make one case fit. The rule has to work in new months too.

# Your answer
Write a few short sentences on what you saw. Then end with exactly one code block that has exactly one line of Tacit in it, written the way it is explained above. You will hear what your line does on all past months and can then correct it.
