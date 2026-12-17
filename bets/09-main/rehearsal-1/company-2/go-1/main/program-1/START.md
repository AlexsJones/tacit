A company works out what each customer owes at the month end. A program does this, but some balances come out wrong, because the company has a few house rules that nobody wrote down. Your job is to find ONE of the missing rules and write it as one line of Tacit, a small language that is explained below.

# The program as it is now
```tacit
{{program(held)}}
```
Each house rule is one line at one of the two waypoints: `waypoint customer` or `waypoint invoice`. Any rule lines that already stand there are proven. Do not give them again. Look for a rule that is still missing.

# How a rule is written
{{text("RULES.md")}}

# The names you can use
{{text("names.md")}}

# Balances that are still wrong
"More" means the right balance is higher than the program says, "less" means it is lower.

{{wrong(held, 8)}}

# Balances that are right already
Your rule must leave these as they are.

{{fine(held, 4)}}

{{if count(maybe) > 0 then text("MAYBE.md") else ""}}

# How to look
{{angle}}

Keep in mind:
- Several rules are missing. One balance can be wrong because of two of them at once, so your rule need not explain every wrong balance. It should explain some of them to the penny.
- A rule has a condition (when it applies) and an effect (what it does to the balance or to the invoice). Find the effect from the differences first. Then find the condition by comparing the cases where it happens with the cases where it does not.
- Things a condition can depend on: the kind, the currency, the customer, the size of an amount, the dates and the days between them, whether and when it was paid, how many invoices there are, the month.
- Check your idea by calculating it for two of the wrong balances and one of the right ones before you answer.
- Prefer a simple rule with round numbers, such as a company would really have. Never write a rule that only fits one single case, such as one exact date or one exact amount.

# Your answer
Write your reasoning in short. Then end with exactly one code block that holds exactly one line of Tacit, your rule. Give your best guess even if you are not sure: it will be tried on 60 past months and you will hear what it did.
