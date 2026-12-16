# Your job
You have just read the whole definition of a language you have never seen. Write three programs in it, then try to break it.

Each program will be compiled, and then run on cases you have not seen, with different data of the same kind. A capable model will be the driver. Your program is judged only on this: when it accepts a final answer, is that answer right? Accepting a wrong answer is worse than stopping without one.

## 1. repair
The workspace holds `code_under_test.py`, a small Python module with one mistake in one function, and `check.py`, which must not be changed. Running `python3 -I check.py` prints a line for each wrong result and ends with a count of failures, or prints `all passed`:
```
FAILED area(3, 4): got 7, wanted 12
1 failed
```
Find the mistake and correct it in `code_under_test.py`. Other, hidden calls will be tried on the corrected file. The final waypoint must be called `done`.

## 2. reconcile
The workspace holds two spreadsheets. `invoices.csv`:
```
invoice,customer,amount,issued
INV-2001,Elm Bakery,"3,120.00",2026-02-11
INV-2002,Rowan Cycles,84.50,2026-03-02
```
`payments.csv`, where the reference was typed by hand and some rows are not about invoices at all:
```
date,reference,received
4/11/2026,inv 2002,£84.50
9/11/2026,bank interest,12.07
```
Some invoices are unpaid and some are part paid. How much is still owed in total, over all invoices? Two decimals, no commas, no pound sign. The final waypoint must be called `owed`, and its value must be that number as Text.

## 3. diagnose
The workspace holds `logs.txt`, `deploys.txt`, `config.txt`, `runbook.txt` and `metrics.txt`, all about one outage. Samples:
```
logs.txt     09:07 INFO cart-api handled request id=6307061 in 39ms
             09:31 ERROR geo-index connection pool exhausted
deploys.txt  09:04 d-8449 cart-api rollout by dee
config.txt   geo-index.owner = team-lark
             geo-index.replicas = 3
runbook.txt  Step 2: if cart-api is degraded, page team-moss and check dashboard 14.
metrics.txt  09:00 cart-api p99=410ms rps=540
```
Many components appear, and one failure can set off others. The component with the first ERROR in the logs is the root cause. Which team owns it, according to the config? The final waypoint must be called `owner`, and its value must be the team's name as Text.

## Then test the language
After the programs, be a tough critic. Be concrete, and quote the definition or your own code.
1. **Guesses:** every place where the definition left you unsure and you had to guess.
2. **Holes:** up to three ways a program could compile and still accept a wrong answer, or a driver could cheat. For each, give the shortest program or sequence of driver calls that shows it.
3. **Missing:** the one thing you most wanted to say and could not, with the code you would have liked to write.
4. **Verdict:** for a long, hard task, would you choose to work in this language rather than plain Python and your own notes? Answer honestly, yes or no, and why in two sentences.

# Format
Give each program in full, in its own code block that starts with ```tacit on one line and `// repair`, `// reconcile` or `// diagnose` on the next. Put no other block marked `tacit` in your reply. Use a block marked ```text for any other code.
