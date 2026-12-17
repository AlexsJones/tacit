A company works out what each customer owes at the month end. A program does it, but a few house rules are missing from it because nobody wrote them down. So some balances come out wrong. Your job is to find ONE missing house rule and write it as one line of Tacit, a small language that is explained here.

# How a rule is written
{{text("RULES.md")}}

# The names you can use
{{text("names.md")}}

# The program as it is now
{{program(held)}}

{{if count(held) > 0 then "These house rules are found and proven, and are already in the program above. Do not send them again. Look for a different one:" else "No house rule has been found yet."}}
{{each_line(held)}}

{{if count(left) > count(held) then text("ASIDE.md") else ""}}

# Balances that are still wrong
"More" means that the right balance is higher than what the program says, "less" that it is lower.

{{wrong(held, 10)}}

# Balances that are right
Your rule must leave these as they are.

{{fine(held, 5)}}

# Where you should look
Other people are working on the same question from other sides. This is your side:

{{lens}}

If the cases clearly show a different rule, take that one.

# How to go about it
1. For several wrong balances, work out the difference and try to get exactly that number from the invoices: a percentage, a fixed sum, an amount counted twice or not at all. A rule that is right gives the difference to the penny.
2. More than one rule can be behind one wrong balance. So begin with the simplest cases, and do not expect one rule to explain them all.
3. Find the condition: what do the cases with this difference have in common that the right balances do not have? Limits are mostly round numbers.
4. Check the line by hand on two wrong balances and on two right ones.
5. Choose the waypoint. If the rule is about one invoice, it belongs at the invoice waypoint. If it is about the customer as a whole, it belongs at the customer waypoint.

Write a general rule, as a company would have it. Do not write one that only fits a single customer on a single date.

# Your answer
Keep your working short. Then give exactly one line of Tacit in one code block, written the way it is explained above. Put nothing else in a code block. Always send a line, even if you are not sure: it is tried on all the past months, and you hear what it did.
