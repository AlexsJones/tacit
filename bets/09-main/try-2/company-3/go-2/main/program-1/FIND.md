A company works out what each customer owes at the end of a month. A program does this, but some balances come out wrong, because the company has a few house rules that nobody wrote down. Your task is to find ONE of these rules and write it as one line in a small language called Tacit. You have no tools. Everything you need is in this text.

# How a rule is written
{{text("RULES.md")}}

# The names you can use
{{text("names.md")}}

# The program as it is now
A line for a rule goes in at one of the two waypoints. Rules that were already found are in the program. Do not give one of them again: your line works on top of them.

{{program(held)}}

# Balances that are still wrong
"Less" means that the right balance is lower than what the program says, "more" that it is higher.

{{wrong(held, 10)}}

# Balances that are right
Your rule must not change these.

{{fine(held, 5)}}

{{if count(lines) == 0 then "" else "# Lines that others tried and that are not in the program. Some have a good amount and a bad condition. You can repair one of them, or look for a different rule."}}
{{if count(lines) == 0 then "" else aside(held, lines, 6)}}

# How to go about it
Others are looking for other rules at the same time. So begin with this kind of rule: {{look}}
If the balances clearly show you a different rule, take that one.

1. Find the amount first. Take the balances with the fewest invoices, because there it is easiest to see where a difference comes from.
2. Two rules can be behind one difference. For example, 669.69 less can be 150.00 and 519.69, and 519.69 is half of an invoice of 1039.37. If an amount explains one balance, see if it is also a part of the difference in others.
3. Then find the condition: what is true where the amount is missing, and not true where the balance is right? Limits are mostly round numbers. Prefer a simple condition that explains several balances to a complicated one that explains a single balance.
4. Check the line by calculating two of the wrong balances and one of the right ones. Check the sign too: does it make the balance lower or higher, as it should?

You do not have to explain all the wrong balances. One true rule is enough. If you are not sure, give your best guess: it will be tried on all the past months and you will hear what it did.

Keep your reasoning short. End your answer with exactly one line of Tacit, alone in a code block.
