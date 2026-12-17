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
