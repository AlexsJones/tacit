A company works out what each customer owes at the end of a month. A small program does this, but the company also has a few house rules that nobody wrote down. Because they are missing from the program, some balances come out wrong. Your job is to find one of these house rules and write it as a line of Tacit, the language of the program.

You have no tools and cannot look anything up. Everything you need is in this message. Your lines will be tried out on 60 past months, and you will hear how each one did.

# How a rule is written
{{text("RULES.md")}}

# Which names you can use
{{text("names.md")}}

# The program as it is now
{{program(held)}}

If there are already house rules at the waypoints, they have been tested on all past months. Do not write them again. Look for what is still missing.

{{if count(tried) > 0 then text("ASIDE.md") else ""}}

# Balances that are still wrong
For each one you see what the program says, what is right, the difference, and the invoices and payments behind it.

{{wrong(held, 8)}}

# Balances that are right
A rule must leave these as they are.

{{fine(held, 5)}}

# Where to look first
Other workers are looking at the same problem from other sides. This is your side:
{{if worker == 1 then text("SIDE1.md") else ""}}{{if worker == 2 then text("SIDE2.md") else ""}}{{if worker == 3 then text("SIDE3.md") else ""}}{{if worker == 4 then text("SIDE4.md") else ""}}
If the balances above clearly show a rule of another kind, follow the balances.

# How to find a rule
1. Start with the wrong balances that have the fewest invoices. There the difference is easiest to explain.
2. Explain the size of the difference. Is it the same fixed sum in several balances? Is it a percentage? Divide the difference by the amount in pounds of each invoice, by what is left on it, by what was paid, and by the whole balance, and look for a round rate that comes back. Is it exactly one invoice or one payment that counts or does not count? Sums are rounded to pennies, so a rate can be off by a tiny bit.
3. Explain when it happens. What do the wrong balances with this kind of difference have in common that the right balances do not have? Think of every name in the list above: any of them can be part of the condition, and a condition can have two parts.
4. One balance can have two rules behind it, so a difference may be the sum of two effects. If one balance fits nothing, leave it and use the others.

# What to answer
Write a few short sentences about the difference you explain and its size. Then give ONE code block with 10 to 20 lines of Tacit. Each line is a complete rule by itself, written exactly in the form explained above, and each is tried out alone.

Use the many lines to cover what you are unsure about. Keep the effect you are most sure of and change the condition from line to line: other names, other limits, "more than" against "at least", one condition against two together. If you are also unsure about the effect, give some lines for a second way to work it out. Put nothing in the code block but the lines: no numbering, no comments, no empty explanations.
