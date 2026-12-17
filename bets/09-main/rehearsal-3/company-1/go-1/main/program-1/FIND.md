A company works out what each customer owes at the month end. A program does this, but some balances come out wrong, because the company has a few house rules that nobody wrote down. Your job is to find one of these missing rules and write it as a line of Tacit, a small language that is explained here.

# How a rule is written
{{text("RULES.md")}}

# The names you can use
{{text("names.md")}}

# The program as it is now
{{program(held)}}

Rules that are already in it (do not give these again):
{{if count(held) > 0 then each_line(held) else "none yet"}}

Lines that others tried and that are not proven. Some may be nearly right, with a condition that is too wide or too narrow:
{{if count(found) > 0 then aside(held, found, 8) else "none yet"}}

# Balances that are still wrong
"Less" means that the right balance is lower than what the program says, "more" that it is higher.

{{wrong(held, 6)}}

# Balances that are right
The missing rule must not change these.

{{fine(held, 4)}}

# How to find a rule
1. For each wrong balance, look at the difference and ask how that number could come about. Common shapes:
   - a fixed amount, such as 15.00, once for a customer or once for each invoice of some sort
   - a percentage of an invoice amount, of what is left, or of the whole balance. Divide the difference by each of these and see if a simple percentage comes out
   - a percentage of only the part above a limit. Example with made-up numbers: 60.00 on an amount of 5000.00 is 3% of the 2000.00 above a limit of 3000.00
   - a whole invoice, payment or remainder that should count differently or not at all
2. Then ask when it happens. What do the wrong balances with this shape have in common that the right ones do not have? Think of the kind, the currency, the size of the amount, the age of the invoice, the month, payments that are late, missing, partial, too high or more than one, the number of invoices, and the customer.
3. More than one rule can be behind one balance, so a difference may be the sum of two effects. Balances with few invoices are the easiest to read. You need to explain only one rule, not every balance.

Where you should start, as others are looking at the rest:
{{if worker == 1 then "Start with differences that are a round or fixed amount, or that come back in more than one balance." else ""}}
{{if worker == 2 then "Start with differences that are not round. Look for a percentage, also of only the part above a limit." else ""}}
{{if worker == 3 then "Start with the payments: late, early, partial, too high, several for one invoice, or none, and how many days lie between the dates." else ""}}
{{if worker == 4 then "Start with the customer as a whole: the total balance, how many invoices there are, which kinds come together, and the time of year." else ""}}
If nothing in your balances fits that, take the difference that you can explain best.

# Your answer
First say in a few sentences which difference you explain and how the number comes about. Check the arithmetic on at least one balance.

Then give 10 to 20 lines of Tacit in one single code block, one complete rule on each line, with no comments and no numbering. Each line is tried by itself on 60 past months, and that shows which one is right. So keep the effect that you are sure of, and vary the condition: other fields, other limits, wider and narrower. If you are unsure of the effect, vary that too. Use only names and forms that are explained above.
