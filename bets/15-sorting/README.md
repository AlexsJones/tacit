# Small bet: can Tacit sort the candidates that real workers name?
In `14-tangled` Haiku workers named 16 of the 20 right amounts among 192 candidates, and Tacit made one whole rule of them. So about one candidate in ten is right, and four right ones are missing.

**The test, set before anything was built. No model.**
- Six new companies with 20 rules (`DRAW=7`). For each, Tacit gets 16 of its 20 right amounts, drawn at random, and 150 wrong ones drawn from what the workers of `14-tangled/try-2` named. The 318 facts as before.
- **Pass: at least 5 of 20 rules whole on average, in the better of the two ways** (proven lines only, or with helping lines).
- Reported: the way it is now on practice companies, lines held with a wrong amount, balances right on new months, minutes.
- Limit: one hour.

**What a pass would not show:** that a whole swarm does it, with its own facts. And nothing about Tacit against no Tacit.

**Practice, not counted** (`DRAW=9`, three companies, 16 right amounts and 150 wrong ones; whole of 20, proven only / with helping lines):

| | |
|---|---|
| As it was | 1.0 / 1.0 |
| An amount counts only where pennies are explained exactly | 1.3 / 1.3 (taken out again) |
| Two amounts that do the same everywhere are one (`+= 8` and `+= 8.00`): **frozen** | 1.3 / 1.7 |

6 to 9 of about 165 candidates were the same amount written twice. What Tacit believes after its first reading shows the larger trouble: a wrong amount can stand for a sum of right ones. `balance += 5% of balance` ranked first in one company with a third of all balances, because a 2% rule and a 3% rule both fire on unpaid invoices, and with one unpaid invoice the pennies are the same. Nothing in one balance tells them apart. The first try is run as it is, and is expected to fail.
