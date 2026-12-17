A company works out what each customer owes at the month end. A program does this, but some balances come out wrong, because the company has a few house rules that nobody wrote down. Your task is to find ONE of these rules and write it as one line of Tacit, a small language that is explained here.

# How rules are written
{{text("RULES.md")}}

# The names you can use
{{text("names.md")}}

# The program as it is now
Rules that are already proven are in it. Do not give those again.
{{program(held)}}

# Balances that are still wrong
{{if clue != nothing then "The same difference turns up again and again: " else "These are balances that are wrong, with different amounts."}}{{if clue != nothing then clue else ""}}
{{if clue != nothing then "Probably one rule is behind it. Find that rule. These are some of the balances:" else "Look for one rule that explains several of them:"}}

{{cases}}

# Balances that are right
Your rule must leave these as they are:

{{fine(held, 5)}}

# Guesses of others
These lines seem to help, but are not proven. The numbers say how many balances each helps and hurts.
{{if count(guesses) > 0 then each_line(guesses) else "(none yet)"}}
Do not simply repeat one of them. If your balances belong to one of these guesses, give it with a better condition or a better amount. Otherwise look for a different rule.

# How to go about it
1. For each wrong balance, look at the difference. Is it a fixed amount? Is it a share of the balance, of one invoice, of what is left on an invoice, or of a payment? Work the numbers out.
2. Ask what the wrong balances have in common that the right ones do not have. Look at the customer, the kind of invoice, the currency, the size of an amount, the age of an invoice, the month, late or partial payments, payments that are too high, and the number of invoices.
3. A wrong balance can have two rules behind it. If one balance does not fit, go by those that do.
4. Choose the waypoint: "customer" if the rule is about the whole balance, "invoice" if it is about single invoices.
5. Check your rule by hand on two wrong balances and on one that is right.

The rule has to work in new months too. So it should be simple, the sort of rule a company would really have, with round numbers. Never write a rule for one particular month or one single balance.

Keep your reasoning short. End with exactly one line of Tacit in a code block, and nothing else in that block.
