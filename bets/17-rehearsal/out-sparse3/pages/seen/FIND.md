A company works out what each customer owes at the month end. A program does this, but the company has house rules that nobody wrote down, and we do not know how many, so some balances come out wrong. Each rule changes the amount on some invoices, or the balance of some customers. A rule may be in force for some customers only. Your job is to name the AMOUNTS that these rules could have. When each one happens is worked out afterwards.

# The program as it is now
```tacit
{{program(held)}}```
{{text("names.md")}}

# Wrong balances with few invoices
Several rules can be behind one wrong balance, and then their amounts add up.

{{simplest(held, 8)}}
# Other wrong balances
{{wrong(held, 5)}}
# What is left over most often
These can be sums of several rules.

{{each_line(clues(held, 8))}}
{{if count(missing) == 0 then "" else fill("# Amounts that are known already\nFind different ones.\n{{each_line(missing)}}")}}
# How a rule is written
{{text("RULES.md")}}

# Your task
A wrong balance can have several rules behind it, and then their amounts add up. So a difference is often not one rule. An odd difference is a sum: of two or three shares, or of a round sum and a share of an invoice.

Do not write a line that fits one balance. A real rule has a simple amount: a sum in whole pounds, or a share with at most two decimals, of one invoice's pounds (`full`), of what is left on it (`left`), of what was paid (`paid`), of the whole `balance`, or of the part above a round limit.

Tacit has already named the amounts that show plainly: a sum, or a share of `full`, `left`, `paid` or `balance`, that is the whole difference in three balances or more. They are in the list of amounts that are known already. What is left for you are the amounts that never stand alone, and shares of something else, such as the part above a round limit, or the customer's largest invoice.

Name up to 30 candidate amounts that could be behind these differences, alone or added together. Take the differences apart: which simple amounts would add up to them? Tacit reads all candidates together, and finds out which of them really happen and when. So a wrong candidate costs little, and an amount that nobody names cannot be found. Leave the condition out.

Keep your reasoning short. Then end with exactly one code block: one line of Tacit for each candidate, each with a different amount. Do not repeat amounts that are known already.
```tacit
rule NAME at WAYPOINT: ACTION
```
