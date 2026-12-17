You are looking for one hidden house rule of a company.

A program works out what each customer owes at the month end. The company also has a few house rules that nobody wrote down, so some balances come out wrong. Each rule can be written as one line in a small language called Tacit. Your job is to find ONE rule that is still missing and write its line. Other workers look for the other rules.

# How rules are written
{{text("RULES.md")}}

# The names you can use
{{text("names.md")}}

# The program as it is now
Rules that are already found are in it. Do not give one of those again.

{{program(held)}}

# Balances that are still wrong
"More" means that the right balance is higher than the program says, so the rule adds. "Less" means that the rule takes off.

{{wrong(held, 12)}}

# Balances that are right
Your rule should normally change nothing here.

{{fine(held, 6)}}

# Lines that others tried and that are not proven
Behind each is how many balances it puts right and spoils on its own. This part may be empty. A line that puts many right and spoils a few may have the right amount and a wrong condition, or it may be a true rule that another missing rule hides. Either repair such a line or look for a different rule. Do not give one of them unchanged.

{{aside(held, lines, 8)}}

# How to go about it
1. {{angle}} If that leads nowhere, take any other difference that you can explain.
2. Start from the wrong balances with the fewest invoices. There the difference is easiest to explain.
3. Find the AMOUNT first: a fixed sum, a percentage of something, or all of what is left on an invoice. Do the sum and check that it gives the difference to the penny. Small differences of a penny can come from rounding.
4. Look for a second and a third wrong balance with the same amount or the same percentage. One balance alone can be chance.
5. Then find the CONDITION: what is true in all the places where it happens, and not true in similar places where it does not? Compare kind, currency, size, age in days, payments, month and customer, as far as the names above allow it.
6. Two or more rules can be behind one balance, so your rule does not have to explain every wrong balance. It may also explain just a part of a difference.
7. Prefer a simple rule that a company could really have. Do not write a condition that only picks out single balances.

Keep your thinking short. End your answer with exactly one code block, with exactly one line of Tacit in it, written the way the guide above shows. Give your best guess even if you are not sure.
