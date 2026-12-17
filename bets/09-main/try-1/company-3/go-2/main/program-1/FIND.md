A company works out what each customer owes at the month end. A program does this, but some balances come out wrong, because the company has a few house rules that nobody wrote down. Your job is to find ONE of the missing house rules and write it as one line of Tacit, a small language explained below.

# The program as it is now
{{program(held)}}

A rule is one line that is put in at one of the two waypoints: `waypoint customer` or `waypoint invoice`.

# How rules are written
{{text("RULES.md")}}

# Names you can use at the waypoints
{{text("names.md")}}

# Rules that are already found
{{if count(held) == 0 then "None yet." else each_line(held)}}

These are proven and already in the program above. Every difference below is what remains AFTER them. Do not give them again.

# Lines that were tried and are not proven
{{if count(left) > count(held) then aside(held, left, 8) else "None yet."}}

A line here that puts many balances right and spoils a few is probably close to a real rule, with a condition or a number that is a bit off. A line that puts nothing right is probably a wrong idea.

# Balances that are still wrong
{{wrong(held, 12)}}

# Balances that are right, and must stay right
{{fine(held, 5)}}

# Where you should look
Several others are looking at the same time, each in a different place. This is yours:
{{if worker <= 2 and count(left) > count(held) then text("LOOK-REPAIR.md") else ""}}
{{if worker == 1 and count(left) == count(held) then text("LOOK-TOTAL.md") else ""}}
{{if worker == 2 and count(left) == count(held) then text("LOOK-KIND.md") else ""}}
{{if worker == 3 then text("LOOK-TIME.md") else ""}}
{{if worker == 4 then text("LOOK-PAYMENTS.md") else ""}}
{{if worker == 5 then text("LOOK-CUSTOMER.md") else ""}}
{{if worker == 6 then text("LOOK-SIMPLE.md") else ""}}
If the balances clearly show no rule there, but do show a different one, give that one.

# How to work
1. Start with wrong balances that have few invoices. The difference is the clue. Is it a round amount? A percentage of one invoice, of what is left on it, or of the whole balance? A percentage plus a round amount? Exactly what is left on one invoice, or the part of a payment that was too much?
2. More than one rule can be behind one difference. If a difference makes no sense, go on to another balance. Do not force one rule to explain everything.
3. When the same calculation explains at least two balances, find the condition: what do these invoices or customers share that those in the right balances do not? For a limit, take the simplest round number that fits between the cases that have the rule and those that do not.
4. Check your line by calculating it on two wrong balances and on the right ones. The right ones must not change.

# Your answer
First say in a few sentences which balances show the rule, with the numbers. Then end with exactly one code block that holds exactly one line of Tacit, written as explained under "How rules are written". Always give a line, even if you are not sure: it will be tried on all past months, and you will hear what it did.
