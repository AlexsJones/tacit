{{text("RULES.md")}}

THE PROGRAM NOW, which works out what each customer owes at the month end
```tacit
{{program(held)}}```
{{text("names.md")}}

The company has a few house rules that nobody wrote down. {{if count(held) == 0 then "None has been found and proven yet." else "The ones that are found and proven are the lines after `give owed`, and the program already runs them."}} Some balances are wrong because of the ones that are not found yet. More than one rule can be behind the same wrong balance, and two can even cancel out. Here are past months, with the balances that turned out to be right.

WHERE THE PROGRAM IS WRONG
{{wrong(held, 14)}}
WHERE IT IS RIGHT
{{fine(held, 8)}}
{{if count(left) == 0 then "" else fill("\nLEFT BEHIND BY EARLIER WORKERS, AND NOT PROVEN YET\n{{aside(held, left, 6)}}")}}
Find one more house rule, the one you can be surest of, and leave it behind as one line of Tacit. First compare. Which wrong ones are off by the same amount, or by the same share of something, and of what? What do those have in common that the right ones do not have? Start with the customers that have the fewest invoices. Check your idea against several cases, in a few short lines. Then give your line in a code block, like this:
```tacit
rule NAME at WAYPOINT: when CONDITION ACTION
```
It is measured on all the past months, and you hear how it did. You can try three times in all.