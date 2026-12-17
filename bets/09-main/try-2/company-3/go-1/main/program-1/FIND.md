A company works out what each customer owes at the month end. A program does this, but some balances come out wrong, because the company has a few house rules that nobody wrote down. Your job is to find ONE of the missing rules and write it as one line of Tacit, a small language that is explained here.

# How rules are written
{{text("RULES.md")}}

# The names you can use
{{text("names.md")}}

# The program as it is now
Rules that were already found are in it. Do not give one of those again.

{{program(held)}}

# Balances that are still wrong
"150.00 less" means that the right balance is 150.00 lower than what the program says.

{{wrong(held, 10)}}

# Balances that are right
Your rule must not change these.

{{fine(held, 6)}}

{{if count(left) > 0 then text("TRIED.md") else ""}}

# Where to look first
{{angle}}

If nothing fits there, take any other rule that the balances above show.

# How to go about it
1. Begin with the wrong balances that have the fewest invoices. There it is easiest to see where the difference comes from.
2. Find an amount that explains the difference in at least two balances: a fixed sum, or a share of some amount. Do the arithmetic and check it to the penny.
3. Ask what those places have in common that the right balances do not have: kind, currency, size, age or date of the invoice, how and when it was paid, or something about the customer as a whole. That is the condition.
4. More than one rule can be behind one wrong balance. A difference that fits nothing may be two rules added together, so leave it and go by the clear ones. You do not have to explain every balance.
5. Choose the waypoint: customer if the rule happens once for each customer, invoice if it happens for each invoice on its own.

Think it through briefly. Then end with exactly one line of Tacit in a code block, and no other code block. Give your best guess even if you are not sure: it will be tried on all past months, and you will hear what it did.
