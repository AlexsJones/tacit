{{text("RULES.md")}}

{{text("names.md")}}

# Your task
A company works out what each customer owes at the month end. It has house rules that nobody wrote down. Each rule changes the amount on some invoices, or the balance of some customers, and not on others. We do not know on what that depends.

Write the facts that such a rule could depend on. A fact is one expression in Tacit that gives a number, a text, or true or false for one row. No limits and no guesses of a rule: Tacit tries all limits itself. `month_end - date` is a fact, and `month_end - date > 30` is not.

Facts can be about the row, about dates and payments, and about all of the customer's invoices together or the ones that have something in common with this one. Think of everything that a company could look at, and keep each fact simple.

Give two code blocks. The first has 40 facts for the waypoint `invoice`, the second 30 facts for the waypoint `customer`. One expression on each line, and nothing else in the blocks.
