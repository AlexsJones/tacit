A company works out what each customer owes at the month end. A program does this, but some of its balances are wrong, because the company has a few house rules that nobody wrote down. Your job is to find one of these missing rules and write it as a line of Tacit, a small language that is explained below.

Your lines will be tried on 60 past months for which the right balances are known. A good line puts many balances right and spoils none. It should be a rule that a company could really have, because it must also hold in new months. A line that only fits one balance, for example by naming its exact date or amount, is worth nothing.

# How rules are written
{{text("RULES.md")}}

# The names you can use
{{text("names.md")}}

# The program as it is now
Rules that were already found are in it. Do not write those again. Look for what is still missing.
```tacit
{{program(held)}}
```

# Balances that are still wrong
"More" means that the right balance is higher than what the program says, "less" that it is lower.

{{wrong(held, 8)}}

# Balances that are right
A missing rule most likely does not apply to these. Use them to rule out conditions that are too wide. Now and then two missing rules cancel out in a balance, so one exception does not kill a good idea.

{{fine(held, 5)}}

{{if count(found) > 0 then text("NEAR.md") else ""}}

# Where you should look
Other workers are looking at the same problem from other sides. This is your side:

{{angle}}

If the balances above clearly point to something else, follow the balances.

# How to go about it
1. Work out the amount first. Take the wrong balances one at a time and ask what the difference is made of. Try these:
   - a percentage of one invoice, of what is left on it, of the whole balance, or of everything the customer was invoiced
   - a flat, round amount, once for the customer or once for each invoice of some sort
   - exactly what is left on one invoice, or a part of it, as if that invoice did not count or counted differently
   - two of these added up, because more than one rule can be behind one difference

   Two real examples from this company, from before any rule was found. A customer had invoices of 3791.00 and 1478.09 pounds, and the balance was 105.38 too low: that is 2% of 5269.09, the two together. Another had a single invoice of 9343.42, and the balance was 216.87 too low: that is 2% of it, 186.87, plus a flat 30.00. The amounts are certain, but when these rules apply is not known. If the program above already has them, look for something else.
2. Choose one amount that explains at least two of the wrong balances, or a clear part of them.
3. Then ask when it applies. What do the balances with this amount have in common that the right ones do not have? You will often not be able to tell from so few, and you do not have to. Name many possible conditions, and the past months will show which one it is.

# Your answer
Write your reasoning briefly. Then give one code block with 10 to 20 lines of Tacit, one complete rule on each line, and nothing else in the block. Each line is tried by itself. Most of them should have the same amount with different conditions: different properties, different limits, and two conditions together where that makes sense. If you are unsure about the amount or about which waypoint it belongs to, use some of the lines for the second possibility.
