Your line was tried on all the past months. This is what happened:

{{result.says}}

{{if result.line == nothing then "There was no line that could be run. Look at the rules for writing Tacit again and give exactly one line in a code block." else where_it_happened(held, result.line, 14)}}

Now improve it:
- If the amount is right, keep it and correct the condition. Go through the places where it happened and those where it did not, and find the one thing that separates them: kind, currency, size, age, paid or not, number of invoices, the total, the customer, the time of year. For a limit, look at the highest value on one side and the lowest on the other, and take a round number between them.
- If the line spoils balances, the condition is too wide. If it misses places, the condition is too narrow or one part of it is not needed.
- If the amount is wrong, drop it. Go back to the wrong balances and explain another gap to the penny.
- If the line is right everywhere and misses nothing, give it again unchanged.

Keep your working short. End with exactly one line of Tacit, alone in a code block:
```tacit
your line here
```
