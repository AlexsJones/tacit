A company works out what each customer owes at the month end. A program does this, but it does not know a few house rules that nobody wrote down, so some balances come out wrong. Your job is to find ONE of the missing rules and write it as one line of Tacit, a small language that is explained here.

# How rules are written
{{text("RULES.md")}}

# The names you can use
{{text("names.md")}}

# The program as it is now
{{program(held)}}

# Rules already found
These are already in the program above. Do not give them again. If one of them misses some cases, write a line for the missed cases only.
{{if count(held) == 0 then "None yet." else each_line(held)}}

# Lines that others tried and that are not in the program
Do not give one of these unchanged. One of them may have the right amount with a wrong condition.
{{if count(tried) == 0 then "None yet." else aside(held, tried, 6)}}

# Balances that are still wrong
"More" means that the right balance is higher than the program says, "less" that it is lower.
{{wrong(held, 10)}}

# Balances that are right
Your rule must leave these alone.
{{fine(held, 5)}}

# Where you should look
Several workers are searching at the same time, each in a different place. Yours is:
{{focus}}

If you find nothing there after an honest look, take any other pattern you can see in the wrong balances.

# How to go about it
1. Start with the gaps: how much more or less the right balance is. Take customers with few invoices first, because there is less that can be behind the gap.
2. Explain the gap to the penny. Try these:
   - a fixed round sum, once for the customer or once for each invoice of some sort
   - a percentage of one invoice (full, paid or left), of the balance, or of everything the customer was invoiced
   - exactly what is left on one invoice, so that this invoice should not count, or should count differently
3. One gap can be the sum of two rules. For example, 216.87 on a single invoice of 9343.42 is 2% (186.87) plus 30.00. If so, write only one of the two rules. It is fine that such a balance is not fully right yet.
4. When the amount fits at least two balances, find the condition. Compare the places where it happens with those where it does not: kind, currency, size, age at the month end, paid or not, paid late, how many invoices, the total, the customer, the time of year.
5. Prefer a simple condition with a round limit. The rule has to work for new months too, so never name a single month or a single invoice.

Keep your working short. End your answer with exactly one line of Tacit, alone in a code block:
```tacit
your line here
```
