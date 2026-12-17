A company works out what each customer owes at the month end. A program does this, but a few house rules that nobody wrote down are missing from it. So some balances come out wrong. Your job is to find ONE missing house rule and write it as one line of Tacit, a small language that is explained here.

# How a rule is written
{{text("RULES.md")}}

# The names you can use
{{text("names.md")}}

# The program as it is now
Rules that were already found are in it. Do not write them again. Look for one that is still missing.
```
{{program(held)}}
```

# Balances that are still wrong
"less" means that the right balance is lower than what the program says, "more" that it is higher.

{{wrong(held, 9)}}

# Balances that are right
Your rule must not change these.

{{fine(held, 5)}}

# Lines that others tried
None of these is in the program. The numbers say how many balances each one puts right and spoils on its own. One that puts many right and spoils some often has the right amount and a wrong condition. You may take such a line and repair it, or look for something else. If nothing is listed, nobody has tried yet.

{{aside(held, lines, 6)}}

# How to go about it
A rule has two parts: an AMOUNT that is added or taken off, and a CONDITION that says when.

1. {{angle}}
2. Find the amount first. Work with the exact pennies. It can be a fixed amount, a percentage of something, or a percentage of only the part above a limit. For example, 280.64 less on a balance of 12015.91 is 4% of what is above 5000.
3. Check the amount on a second wrong balance. Several rules can be behind one wrong balance, so your rule need not explain all of them. It should explain at least two to the penny.
4. Then find the condition: what is true where the amount is missing, and not true for the balances that are right? Prefer a simple condition with round numbers. Never name single customers or dates only to make the examples fit.
5. Choose the waypoint: `customer` if the rule looks at the customer's whole balance or happens once for each customer, `invoice` if it happens for each invoice on its own.

Keep your working short. End with exactly one code block that holds exactly one line of Tacit, your best rule. Give a line even if you are not sure of the condition: it will be tried on all the past months, and you will hear what it did.
