A company works out what each customer owes at the month end. A program does this, but it is not complete: the company has a few house rules that nobody wrote down, so some balances come out wrong. Your job is to find ONE of the missing rules and write it as one line of Tacit, a small language that is explained below.

# The program
Any house rules that are already known are in it. Do not write those again.

{{program(held)}}

# How a rule is written
{{text("RULES.md")}}

# The names you can use
{{text("names.md")}}

# What is still wrong
"More" means that the right balance is higher than what the program says, "less" that it is lower. These differences are left over most often, over all the past months:

{{each_line(clues(held, 8))}}

{{if clue != nothing then text("CLUE.md") else text("OPEN.md")}}

# Balances that are right
Your rule must leave these as they are:

{{fine(held, 5)}}

# Lines that others tried
None of these is in the program. The numbers show how many balances each puts right and spoils on its own. One that puts many right and spoils a few may be nearly the rule, with a condition missing or a limit slightly off. If one fits your balances, improve it. If none does, look for something else.

{{aside(held, found, 6)}}

# How to find the rule
1. Take the wrong balances one at a time, starting with those that have the fewest invoices. Work out what the difference is made of. Is it a round amount? Is it a share of the whole balance, of one invoice in pounds, of what is left on it, or of what was paid? For example, 14.53 more on an invoice of 1937.85 pounds is 0.75%. Is it the same amount once for each invoice of some sort?
2. Find what the wrong balances have in common and the right ones do not. Think of the customer, the currency, the kind, the size of an invoice, its date and age at the month end, whether it was paid in part, in full, late, early or in several payments, how many invoices the customer has, and how much the customer owes in total.
3. Choose the waypoint. If the rule looks at one invoice, it belongs at the invoice waypoint. If it looks at all that a customer has or owes, it belongs at the customer waypoint.
4. Check your line by hand on two wrong balances and two right ones.

More than one rule can be behind the same balance, so your rule does not have to explain every difference. It should explain several of them to the penny. Prefer a simple rule with round numbers, such as a company would really have. Never write a rule that only fits one single balance or one single month.

# Your answer
Say in a few sentences what the rule is and which balances show it. Then give exactly one code block with exactly one line of Tacit in it. If you are not sure, give your best guess: it will be tried on all the past months, and you will hear what it did.
