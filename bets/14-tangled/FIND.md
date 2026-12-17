A company works out what each customer owes at the month end. A program does this, but the company has about 20 house rules that nobody wrote down, so some balances come out wrong. Each rule changes the amount on some invoices, or the balance of some customers. Your job is to find the AMOUNTS of some of these rules, to the penny. When it happens is worked out afterwards, so a rough guess for the condition is enough.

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
{{if count(missing) == 0 then "" else fill("# Amounts that are known already\nFind different ones.\n{{each_line(missing)}}")}}
# How a rule is written
{{text("RULES.md")}}

# Your task
With about 20 rules, most wrong balances have several rules behind them, and their amounts add up. So look for what repeats. Is a difference, or a part of it, a round sum such as 25.00? Or a share of something: of one invoice's pounds (`full`), of what is left on it (`left`), of the whole balance, or of the part above a round limit? Divide, and see if the same simple number comes out in two or more balances. Small balances with one invoice are the easiest.

Keep your reasoning short. Then end with exactly one code block that holds up to 5 lines of Tacit, each with a different amount and a rough condition. Do not repeat amounts that are known already.
```tacit
rule NAME at WAYPOINT: when CONDITION ACTION
```
