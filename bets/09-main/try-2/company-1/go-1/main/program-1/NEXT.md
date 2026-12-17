Your line was tried on all the past months. This is what it did:

{{result.says}}

# Where your amount is really missing
This is worked out from the pennies and is no guess. It takes the amount of your line without the condition, and shows places where exactly that amount is missing and places where it is not.

{{if result.line == nothing then "There was no line that runs, so there is nothing to show here. Repair the line first, following the guide." else where_it_happened(held, result.line, 14)}}

# What to do now
- If it says that the amount is wrong, change the amount first. Go back to the wrong balances, and do the sum to the penny.
- If the amount is right, keep it and repair only the condition. Go through the places one by one. Find the fact that is true in all the places where it happened and false in all the places where it did not. For a limit on a number, such as days or pounds, note the closest value on each side. Put the limit between them, at a round number if one fits, and check whether the limit itself counts.
- The condition may need two facts joined together. It may also have one fact too many: if your line misses places where it happened, drop or loosen a part.
- If just one or two places do not fit a simple condition, another hidden rule may be behind them. Keep the simple condition, and do not add exceptions for single balances.
- If your line already fits all the places, give the same line again.
- If nothing fits, drop the idea and write a line for another difference among the wrong balances.

Keep your thinking short. End your answer with exactly one code block, with exactly one line of Tacit in it.
