A company works out what each customer owes at the month end. A program does this, but the company has a few house rules that nobody wrote down, and they are missing from the program. So some balances come out wrong. Your job is to find ONE missing house rule and write it as one line of Tacit, a small language that is explained here.

# The program
{{program(held)}}

Rules that are already at a waypoint in this program are right. Do not write them again. Look for what is still missing.

# How a rule is written
{{text("RULES.md")}}

# The names you can use
{{text("names.md")}}

# Balances that are still wrong
"More" means that the right balance is higher than what the program says, "less" that it is lower.

{{wrong(held, 8)}}

# Balances that are right already
Your rule must not change these.

{{fine(held, 4)}}

# Lines that others have tried
These are not in the program. Some are nearly right, some are wrong. Do not hand in one of them unchanged.

{{if count(tried) > 0 then aside(held, tried, 8) else "None yet."}}

# How to find a rule
1. Look at the difference of each wrong balance. Ask what it could be:
   - the same fixed amount each time, or a multiple of it (once for each invoice that meets a condition?)
   - a percentage of an invoice, of what is left on it, or of the whole balance. Divide to find out.
   - exactly what is left on one invoice, or a part of it, so that this invoice counts differently
2. Group the balances whose differences have the same explanation. Several rules are missing, and two can be behind one balance, so one rule need not explain everything. Balances with a single invoice are the easiest to read.
3. For one group, find the condition: what do these invoices or customers have in common that the others do not? Check it against the right balances too.
4. Choose the waypoint. A rule about a single invoice belongs at the invoice waypoint, a rule about the customer as a whole at the customer waypoint.
5. Work your line through by hand on two wrong balances and one right one, before you hand it in.

Others are looking at the same problem from other sides. Your side: {{angle}}
If you find nothing there, take the clearest pattern you see anywhere.

Prefer a simple rule with round numbers, the kind a company would really have. Do not write a rule for one certain balance, date or invoice: it has to hold in months that you cannot see.

# Your answer
Write a few short sentences on what you found. Then give exactly one code block, with exactly one line of Tacit in it and nothing else. Always give a line, even if you are not sure: it will be tried out on all the past months.
