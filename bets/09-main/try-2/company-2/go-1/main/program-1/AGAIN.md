Your line was tried on all the past months:
```tacit
{{result.line}}
```

# What it did
{{result.says}}

# Where its amount is really missing
This takes the amount of your line without its condition, and shows places where exactly that amount is missing and places where it is not. It is worked out from the pennies and is no guess.
{{where_it_happened(held, result.line, 14)}}

# What to do now
- If it says that the amount is wrong, go back to the differences and find another amount, or another rule.
- If the amount is right, read the condition off the places. Find the one thing that is true in every place where it happened and in none where it did not. Check kind, currency, size, date, age, payments, the customer, and the customer's other invoices. For a limit, take the round number that lies between the two groups. Check your new condition against every place in both lists before you answer.
- Drop any part of the condition that the places do not need.
- If your line already agrees with all the places and spoils nothing, give exactly the same line again.

Think briefly, then end with exactly one code block that has exactly one line of Tacit in it.
