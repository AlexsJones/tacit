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

## FAILED at the first try (commit 9acda5b, `result-1.txt`): 1.2 of 20, where 5 were needed
| Six new companies, 20 rules, 16 right amounts and 150 wrong ones from real workers | Whole on average | Right on new months, of 720 (5 at the start) |
|---|---|---|
| Proven lines only | 1.2 | 28 |
| With helping lines | 1.2 | 32 |

About 28 minutes from the test set down to the result, $0, no model. It was expected to fail: practice had given 1.3 and 1.7.

**What we learnt**
- **Tacit cannot yet sort what real workers name.** With one right candidate in ten it finds about one rule of 20, the same as the real swarm of `14-tangled` did.
- The same amount written twice was a small part of it (6 to 9 of 165 candidates). It is mended.
- **The larger part: a wrong amount can stand for a sum of right ones.** `5% of balance` looks right wherever a 2% rule and a 3% rule fire together on one unpaid invoice, and Tacit prefers one cause to two. Balance by balance, nothing tells them apart. Only all balances together can: the 2% and the 3% are needed elsewhere anyway, and then the 5% is not needed at all.

**What it does not show:** that it cannot be done. No way of dropping amounts that are not needed was tried.

## Second try: set down before the change was built (2026-12-18)
**The one change:** after reading, Tacit drops an amount when one or two other amounts make up its pennies in at least nine tenths of the places where it was read. Each of those others must itself be read in at least 4 places. Of two amounts that can stand in for each other, the one read in fewer places goes. Then the rest is read again. At most three readings.

**The test:** six new companies (`DRAW=8`), and everything else as in the first try: 16 of the 20 right amounts, 150 wrong ones from the workers of `14-tangled/try-2`, no model.
- **Pass, unchanged: at least 5 of 20 rules whole on average, in the better of the two ways.**
- Practice first on `DRAW=9`, not counted. From practice it is also reported whether the two tests that passed before get worse (right amounts only, and 20 right with 20 wrong).
- Limit: one hour for the counted run.

If it fails, this bet has failed twice and stops here.

**Practice, not counted** (`DRAW=9`, three companies, whole of 20, proven only / with helping lines):

| | |
|---|---|
| Before the change | 1.3 / 1.7 |
| With the change: **frozen** | 1.0 / 1.7 |

The change does what it says: over the three companies it dropped 10 amounts and every one was a wrong one, such as `balance += 25` where a rule of -25 and one of +50 fire together. But it finds no more rules. After a first reading only about 16 of 165 candidates are read in 4 balances or more, and most right amounts are not among them, so there is little for a wrong amount to be made up from. `5% of balance` stayed in two companies for that reason. The second try is run as it is, and is expected to fail.

