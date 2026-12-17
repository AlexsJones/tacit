{{text("RULES.md")}}

THE PROGRAM NOW, which works out what each customer owes at the month end
```tacit
{{program([])}}```
{{text("names.md")}}

The company has a few house rules that nobody wrote down, and the program does not know them. Workers have studied past months, and left these notes.

{{each_line(notes)}}
Decide which house rules there are, and write them as lines of Tacit, one for each rule, in one code block:
```tacit
rule NAME at WAYPOINT: when CONDITION ACTION
```
They are measured together on the past months. The group of them that puts the most balances right and spoils none is used on new months.