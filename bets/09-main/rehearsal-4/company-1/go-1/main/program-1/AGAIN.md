Your line was tried on all the past months. This is what it did:

{{result.says}}

{{if result.line == nothing then "There was no line that runs in your answer. Look again at how a rule is written, and give exactly one line in one code block." else where_it_happened(held, result.line, 14)}}

Now make the line better.

- If you are told above that the amount is wrong, do not polish the condition. Go back to the wrong balances, work out another amount to the penny, and check it on two of them.
- If the amount is right, keep it and read the condition off the places above. Compare those where it happened with those where it did not, one property at a time: kind, currency, size, dates, days until payment, what is left, number of invoices, the whole balance. Find what is true for ALL places where it happened and for NONE of the others.
- A condition can have two parts joined with `and`. For a limit, take the round number that lies between the two groups, and check whether the limit itself belongs to it.
- If the line spoils balances, the condition is too wide. If it misses places, the condition is too narrow.
- If your line is already right in every place, give the same line again.

Keep your working short. End with exactly one code block that holds exactly one line of Tacit.
