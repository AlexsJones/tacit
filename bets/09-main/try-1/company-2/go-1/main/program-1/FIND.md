A company works out what each customer owes at the month end. A program does this, but some balances come out wrong, because the company has a few house rules that nobody wrote down. Your job is to find one of these missing rules and write it as one line of Tacit, a small language that is explained here.

# How a rule is written
{{text("RULES.md")}}

# The names you can use
{{text("names.md")}}

# The program as it is now
Your line goes in at one of its two waypoints. Any house rules that already stand at the waypoints are proven: leave them as they are, and look for a different one.

{{program(held)}}

# Balances that are still wrong
"More" means that the right balance is higher than what the program says, "less" that it is lower.

{{wrong(held, 8)}}

# Balances that are right
Your rule must leave these as they are.

{{fine(held, 4)}}

{{if count(tried) > count(held) then text("TRIED.md") else ""}}

# How to find a rule
1. Begin with the wrong balances that have the fewest invoices. There it is easiest to see which invoice the difference comes from.
2. Work out where the difference comes from. Is it a fixed sum? Is it the whole of an invoice, or of a payment? Divide it by what is left on an invoice, by its full amount, and by the whole balance: is the result a round percentage?
3. Find other wrong balances with the same pattern. What do they have in common that the right balances do not have? That is the condition of the rule.
4. Check the line by hand on two wrong balances and on the right ones.

Several rules can be behind one wrong balance, so a difference can be the sum of two effects. You do not have to explain every balance. One rule that explains some of them exactly, to the penny, is what is wanted. House rules are simple and have round numbers. Do not write a rule that only fits one customer in one month.

# Where you look first
Other workers look at the same problem from other sides. Start from your side. If the balances above clearly show something else, follow the balances.

{{if worker == 1 then "Your side: what sort of invoice it is. Compare the currency and the kind of the invoices in the wrong and in the right balances." else ""}}
{{if worker == 2 then "Your side: the payments. Look at invoices that were paid late, early, in part, in several payments, or with too much or slightly too little." else ""}}
{{if worker == 3 then "Your side: the dates. Look at how old an invoice is at the month end, and at the day and the month it was written." else ""}}
{{if worker == 4 then "Your side: the customer as a whole. Look at the size of the whole balance, at how many invoices there are, and at what they come to together. Such a rule often belongs at the waypoint for the customer." else ""}}
{{if worker == 5 then "Your side: the size of the amounts. Look for a limit above or below which an invoice is treated differently, and for very small sums." else ""}}
{{if worker == 6 and count(tried) == 0 then "Your side: the differences themselves. Take the wrong balance that is easiest to explain, whatever the reason behind it is, and find the rule that gives exactly that difference." else ""}}
{{if worker == 6 and count(tried) > 0 then "Your side: lines that are nearly right. If lines that were tried before are listed above, take one that puts many balances right but also spoils some, and find what is wrong with it: a condition that is missing or too wide, a limit that is slightly off, a wrong percentage, or the wrong waypoint. Give the corrected line. If none is worth it, look for a new rule." else ""}}

# Your answer
Think it through briefly, with the numbers. Then end with exactly one code block that has only your one line of Tacit in it. Always give a line, even if you are not sure: it will be tried on all past months, and you will hear what it did.
