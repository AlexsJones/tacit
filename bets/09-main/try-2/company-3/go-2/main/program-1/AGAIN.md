Your line was tried on all the past months.

# What it did
{{result.says}}

{{if result.line == nothing then "No line that runs was found in your answer. Look again at how a rule is written and at the names you can use, and give one line in a code block." else "# Where your amount is really missing. This was worked out from the balances without your condition, so it is no guess."}}
{{if result.line == nothing then "" else where_it_happened(held, result.line, 14)}}

# What to do now
- If the amount is right and the condition is not, keep the amount. Compare the places where it happened with those where it did not, and find the one thing that separates them: kind, currency, size, a date, the age, the payments, the number of invoices, or the balance. For a limit, look at the highest value on one side and the lowest on the other, and take the round number between them.
- If the line spoils balances, the condition is too wide or a part of it is missing. If it misses balances, the condition is too narrow or a limit is wrong.
- If the amount is wrong, drop it. Go back to the wrong balances and look for another amount, or for another rule.
- If the line spoils nothing and the condition fits all the places above, give the same line again, without a change.

Keep your reasoning short. End your answer with exactly one line of Tacit, the whole line and not only the change, alone in a code block.
