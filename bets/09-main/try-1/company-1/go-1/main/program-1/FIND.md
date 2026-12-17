A company works out what each customer owes at the month end. A program does it, but the company has a few house rules that nobody wrote down, so some balances come out wrong. Your task is to find ONE of the missing house rules and write it as one line of Tacit, a small language that is explained below.

# The program
Lines that are already in it at the waypoints are proven. Do not write them again. Look for a rule that is still missing.

{{program(held)}}

# How a rule is written
{{text("RULES.md")}}

# The names you can use
{{text("names.md")}}

# Balances that are still wrong
"Less" means that the right balance is lower than what the program says, "more" that it is higher.

{{wrong(held, 12)}}

# Balances that are right already
Your rule must leave these as they are.

{{fine(held, 5)}}

{{if count(found) > count(held) then text("TRIED.md") else ""}}

# Where to start
Other workers are looking too, each from another side. Start from this one:

{{angle}}

If you find nothing there, but see a clear pattern somewhere else, take that.

# How to find it
1. Several rules are missing, and they are mixed in these balances. One rule will not explain all of them. Two rules can be behind one wrong balance, and their differences then add up or partly cancel out.
2. Begin with the simplest wrong balances: few invoices, and a difference that one invoice or one plain sum could explain.
3. Work out where the exact difference comes from, to the cent. Try these:
   - a fixed sum, once for the customer or once for each invoice of some sort
   - a percentage of an amount, of what is left, or of the balance. Divide the difference by each of them and look for a plain rate.
   - a percentage of only the part above some limit. Example: 4% of what is above 5000.
   - an invoice or a part of it that does not count, or counts differently
4. Then ask WHEN it happens. Compare balances that have this difference with balances that do not: kind, currency, size, age, payments, number of invoices, the customer, the time of year. Companies choose plain limits, such as 30 days or 1000.
5. Check your rule by hand on at least two wrong balances and on the right ones. An idea that fits two balances to the cent is worth more than one that fits many roughly.

Do not write a line for one single customer and month just to make a number fit. The rule has to work in new months as well.

# Your answer
Say in a few sentences what the rule is and which balances show it. Then end with exactly one code block that has exactly one line of Tacit in it. Always give a line, even when you are not sure: it will be tried on all the past months and you will hear what it did.
