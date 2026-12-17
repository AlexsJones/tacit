{{text("RULES.md")}}

THE PROGRAM NOW, which works out what each customer owes at the month end
```tacit
{{program([])}}```
{{text("names.md")}}

The company has a few house rules that nobody wrote down, and the program does not know them. So some of its balances are wrong. More than one rule can be behind the same wrong balance, and two can even cancel out. Here are past months, with the balances that turned out to be right.

WHERE THE PROGRAM IS WRONG
{{wrong([], 14)}}
WHERE IT IS RIGHT
{{fine([], 8)}}

NOTES FROM EARLIER WORKERS
{{if count(notes) == 0 then "There are none yet." else each_line(notes)}}
Find one more house rule, the one you can be surest of. First compare. Which wrong ones are off by the same amount, or by the same share of something, and of what? What do those have in common that the right ones do not have? Start with the customers that have the fewest invoices. Check your idea against several cases, in a few short lines. Then give it as one line of Tacit in a code block, like this:
```tacit
rule NAME at WAYPOINT: when CONDITION ACTION
```
It is measured on all the past months, and you hear how it did. You can try three times in all.

After the code block, always write `NOTE:` and then a note in plain English for the workers after you: which house rules you believe there are, exactly, how sure you are, and what did not work. Your last note is what they get, together with the notes of the others. At the end somebody writes the final program from the notes alone.