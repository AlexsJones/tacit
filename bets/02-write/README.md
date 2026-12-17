# Bet 2: can an agent write a rule?
Set before the run: 20 new rules in English, one blind try each, no error messages. **Pass:** at least 16 of 20 right, and at most 2 behind Python. 15 minutes of model time.
Right means: the same balances as a separately worked-out answer, on 60 random books.

| | Tacit | Python | Model time |
|---|---|---|---|
| First try, set A | **12** of 20 | 17 of 20 | 170 s |
| Second try, set B, after one change | **11** of 20 | 9 of 20 | 168 s |

**Failed twice, so it stops here.** The one change: what can only mean one thing is accepted (a rule without a name or without `when`, a table where its column is meant). On set A's old answers it would have given 18. That does not count, because the change was made by looking at them.

## Where it went wrong
| Kind of rule, both sets | Tacit | Python |
|---|---|---|
| About one invoice | 21 of 25 | 20 of 25 |
| About a customer's balance only (2.34, 2.45) | 2 of 2 | 2 of 2 |
| Needs a customer's other invoices or payments | 0 of 13 | 4 of 13 |

Of the nine that failed in set B:
- Six had the rule itself wrong, whatever the form: 2.18, 2.44, 1.20, 1.39, 1.19, 2.35.
- Two could not be said the way the agent tried to say them: 1.31, 1.37.
- One is half a penny, and the wording of the question is partly to blame: 2.26. Python gave the same answer. It stays counted as wrong.

## What it does not show
Anything about a bigger model, or about an agent that sees what went wrong and can try again. One small model, one try for each rule.

# The repeat, with up to three tries: passed
New goal from Alex, 2026-12-17. 20 fresh rules (set C), up to three tries each. After a wrong try the agent sees the error, or one practice month where it is wrong, with the right balance. **Pass, set before:** 16 of 20 right within three tries, and at most 2 behind Python. 25 minutes. Decided on 60 months the agent never saw. Nothing in the language was changed.

| | Right | First try | Second | Third | Words written (tokens) |
|---|---|---|---|---|---|
| **Tacit** | **18 of 20** | 16 | 2 | 0 | 13,278 |
| Python | 19 of 20 | 15 | 1 | 3 | 18,788 |

341 seconds. Rules that need a customer's other invoices or payments: Tacit 5 of 7, Python 7 of 7.

## What we learnt
- With a look at its mistakes, this small model turns most rules into working Tacit, with about 30% less writing than in Python.
- **The extra tries are not the main reason for the better score.** Tacit got 16 at the first try, against 11 with the same language on set B. So set C was probably easier, in spite of the same mix, or it was luck. The tries added 2.
- **Both failures have one cause: what is worked out for an invoice is gone when the loop ends.** 3.13 and 1.6 need what is left on a customer's invoices before anything is decided. The agent made a second table for it and got lost. In 3.13 our own error message also pointed it to the wrong name (`left[customer]` and not `left[invoice]`).
- **Most answers were not one line.** Rules about a customer took a block of their own, or a rewritten line. A rule that is to be moved on its own has to be one line.

## What it does not show
That an agent can find a rule. It was told each one in English. One small model, one run.
