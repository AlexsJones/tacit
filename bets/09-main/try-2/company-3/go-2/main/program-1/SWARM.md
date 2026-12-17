# Programs that run a swarm
A Tacit program can send out workers. A worker is another AI agent. It knows nothing but the text it is asked with, it cannot look anything up, and it answers with text. The program decides who is asked what, what is kept, and what happens next.

**Statements.** One on each line. `//` begins a comment.
- `let NAME = X` makes a name. `NAME = X` gives it another value.
- `repeat N { ... }` does something up to N times. `stop when CONDITION` ends the nearest `repeat`.
- `fork N into LIST { ... }` sends out N workers at the same time. Each goes through the `{ ... }` on its own. The program goes on when all of them are done. `worker` is the number of the worker, from 1.
- `leave X` is for use in a `fork`: the worker puts X in the LIST. It can leave several things. `nothing` and what is already in the list are not added. Everything else that a worker worked out is gone when it is done.
- `give X` at the end says what the result is.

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

**What a worker can be shown**
- `program(HELD)`: the program that works out the balances, with these lines in it
- `wrong(HELD, N)`: N balances that are still wrong with these lines, with the invoices and payments behind them. Each worker gets others.
- `fine(HELD, N)`: N that are right
- `aside(HELD, LEFT, N)`: the N best of the lines in LEFT that are not held, with how many balances each puts right and spoils on its own
- `each_line(LIST)`: a list, one on each line
- `after(ANSWER, "WORD:")`: what an answer says after its last `WORD:`, or `nothing`

**Values.** `[]` is an empty list, `count(LIST)` how many are in it, `LIST[0]` the first. What is not there is `nothing`. `if C then X else Y` picks one. Conditions: `== != < <= > >= and or not in`. Text stands in quotes, on one line.
