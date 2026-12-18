# Programs that run a swarm
A Tacit program can send out workers. A worker is another AI agent. It knows nothing but the text it is asked with, it cannot look anything up, and it answers with text. The program decides who is asked what, what is kept, and what happens next.

**Statements.** One on each line. `//` begins a comment.
- `let NAME = X` makes a name. `NAME = X` gives it another value.
- `repeat N { ... }` does something up to N times. `stop when CONDITION` ends the nearest `repeat`.
- `fork N into LIST { ... }` sends out N workers at the same time. Each goes through the `{ ... }` on its own. The program goes on when all of them are done. `worker` is the number of the worker, from 1.
- `leave X` is for use in a `fork`: the worker puts X in the LIST. It can leave several things. `nothing` and what is already in the list are not added. Everything else that a worker worked out is gone when it is done.
- `give X` at the end says what the result is.

**Words of your own.** A program can add words to the language, written in Tacit:
```
word read_twice(held, shown, named, facts) {
    let first = prove([held, conditions(held, shown, facts, 3)])
    give prove([first, conditions(first, [shown, named], facts, 3)])
}
```
- A word stands at the top of the program, outside every `repeat` and `fork`, anywhere in the file. It is used like any other: `held = read_twice(held, seen, amounts, known)`, also in a text.
- Inside, it sees the values it takes and nothing else of the program. So it gives the same for the same values, wherever it is used. `give X` says what it gives back.
- It can use every word on this page, and the other words of the program. It cannot `fork` or `leave`.
- The words on this page belong to the language. Nobody can give one of them another meaning.
- A word of the program is for the program and its texts. It cannot stand inside a rule line, because a rule has to run without the program.

**Asking**
- `ask(TEXT)` asks a worker and gives its answer. Inside one worker, each further `ask` goes on with the same conversation, so the worker still knows what was said. Every `ask` is one run.
- `text("NAME.md")` is one of your texts. Wherever a text says `{{X}}`, the value of X is put in. All names of the program can be used there, and so can everything on this page. `{{text("OTHER.md")}}` puts one text into another. `{{if C then X else Y}}` picks one of two.
- `runs_left()` is how many runs are left. When there are none, a worker that asks is sent home, and what it left before is kept.

**Lines of Tacit, and the past months**
- `measure(HELD, LEFT, ANSWER)` takes the line of Tacit out of the code block in an answer, and tries it on all the past months, together with the lines in HELD. It gives a record:
  - `.line`: the line, or `nothing` if there was none that runs
  - `.done`: true if it put right everything that was wrong and spoiled nothing, or if the worker gave the same line as before
  - `.fixed` and `.spoiled`: how many balances
  - `.says`: a text for the worker. What its line did, whether the proof would take it, also together with lines in LEFT, and some balances that it changed, spoiled or missed
- `where_it_happened(HELD, LINE, N)` is a text for a worker that has a line. Tacit takes the amount of LINE without its condition, and works out from the past months in which places exactly that amount is missing. The worker sees up to N places where it happened and N where it did not, first of all those that the line's condition gets wrong. This comes from the pennies and is no guess. A small worker finds an amount easily and the condition badly, and here it can read off the condition. If the amount is wrong, the text says so. For example `{{where_it_happened(held, result.line, 14)}}` in the text for its next try, beside `{{result.says}}`
- `prove(LINES)` gives the lines that hold up: out of all of them, the group that puts the most balances right and spoils none. Only lines that went through `prove` can be given as the result.
- `helping(LINES, HELD)` gives the lines that seem to help and are not proven, when HELD is there already. Each has behind it how many balances it helps and hurts. It is a good guess and no proof.
- `solved(HELD)` is true if all past balances are right with these lines.

**What Tacit works out from the past months itself.** No worker is asked for these, so they cost no run.
- `amounts_seen(HELD, PLACES, BASES, N)` gives up to N amounts that single balances show, as lines with no condition. Where one rule alone is behind a wrong balance, the pennies left over are that rule's amount: a flat sum, or a share of one of BASES in steps of 0.25%. An amount is named when it is the whole leftover in 3 balances or more. PLACES are where an amount can go, such as `"at invoice: left"`. BASES are what it can be a share of, such as `"full"`. A fifth value can be given, a list of candidate lines that someone named. Then it also gives those of them that show in the pennies in the same way. Flat sums and plain shares of a base are not taken from that list, because Tacit finds those itself.
- `conditions(HELD, LINES, FACTS, N)` works out when amounts happen. Only the amounts of LINES count, whatever their conditions are. With one line, it marks the places where that amount happened. With a list, all the amounts are read together: for each balance it weighs which of them add up to what is left over, so an amount that is not real takes weight away from the others. Then it looks for the facts in FACTS, and the limits on them, that tell the places where an amount happened from the others. It gives up to N lines for each amount, the best first. They are tries, and `prove` decides. FACTS is a text or a list, with one fact on each line, or the code blocks of answers.
- `still_missing(HELD, LINES)` gives the amounts of LINES that are still missing somewhere when HELD is in place. Those that happen in the most places come first.
- `where_it_happened(HELD, LINE, N, LINES)`: with a fourth value, the places are read with all the amounts of LINES together.
- `measure_each(HELD, LEFT, ANSWER)` takes every line out of the code block in an answer, 40 at most, and tries each one on the past months by itself. It gives a record. `.lines` are the lines that change something, the best first. `.best` is the first of them. `.says` is a text for the worker about how they compare. `.done` is true if the answer had no line that this worker had not tried before.
- `clues(HELD, N)` gives the N differences that are left over most often, each with the number of balances.
- `behind(HELD, CLUE, N)` shows N balances behind one of those clues. `simplest(HELD, N)` shows N wrong balances with the fewest invoices.
- `plain("NAME.md")` is a text as it is, with nothing put in.

**What a worker can be shown**
- `program(HELD)`: the program that works out the balances, with these lines in it
- `wrong(HELD, N)`: N balances that are still wrong with these lines, with the invoices and payments behind them. Each worker gets others.
- `fine(HELD, N)`: N that are right
- `aside(HELD, LEFT, N)`: the N best of the lines in LEFT that are not held, with how many balances each puts right and spoils on its own
- `each_line(LIST)`: a list, one on each line
- `after(ANSWER, "WORD:")`: what an answer says after its last `WORD:`, or `nothing`

**Values.** `[]` is an empty list, `count(LIST)` how many are in it, `LIST[0]` the first. What is not there is `nothing`. `if C then X else Y` picks one. Conditions: `== != < <= > >= and or not in`. Text stands in quotes, on one line.
