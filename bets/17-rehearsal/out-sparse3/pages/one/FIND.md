A company works out what each customer owes at the month end. A program does this, but the company has house rules that nobody wrote down, and we do not know how many, so some balances come out wrong. Each rule changes the amount on some invoices, or the balance of some customers. A rule may be in force for some customers only. Your job is to find the AMOUNT of one of these rules, to the penny. When it happens is worked out afterwards, so a rough guess for the condition is enough.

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
{{each_line(clues(held, 8))}}
{{if count(missing) == 0 then "" else fill("# Amounts that are known already\nOthers work on these. Find a different one.\n{{each_line(missing)}}")}}
# How a rule is written
{{text("RULES.md")}}

# Your task
Take wrong balances with one or two invoices. Is the difference a round sum, such as 25.00? Or a share of something: of one invoice's pounds (`full`), of what is left on it (`left`), of the whole balance, or of the part above a round limit? Divide, and see if the same simple number comes out in two or more balances. An amount that fits two balances to the penny is right.

Keep your reasoning short. Then end with exactly one code block that holds one line of Tacit, with the amount you are surest of and a rough condition:
```tacit
rule NAME at WAYPOINT: when CONDITION ACTION
```
