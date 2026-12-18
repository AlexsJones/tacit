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


## FAILED at the second try (commit b7cad0a, `result-2.txt`): 2.2 of 20, where 5 were needed
| Six new companies (`DRAW=8`), 20 rules, 16 right amounts and 150 wrong ones from real workers | Whole on average | Right on new months, of 720 (7 at the start) |
|---|---|---|
| Proven lines only | 2.2 | 51 |
| With helping lines | 2.2 | 60 |

About 12 minutes for the run, $0, no model. **This bet has failed twice, and it stops here.**

**A look afterwards, not a test:** the version before the change on the same six companies (`before-the-change-on-the-same-companies.txt`).

| | Whole on average | Right on new months, of 720 |
|---|---|---|
| Before the change | 0.8 / 0.7 | 23 / 21 |
| With the change | 2.2 / 2.2 | 51 / 60 |

Two of the six companies went from 0 rules to 5, two stayed, two lost one. So the change helps, and it is far from enough.

**The two tests that passed before, on the practice companies** (`DRAW=9`, three companies, whole of 20, proven only / with helping lines):

| | Before the change | With the change |
|---|---|---|
| Right amounts only (`12-many`) | 6.7 / 9.7 | 7.0 / 8.7 |
| 20 right and 20 wrong (`13-wrong-amounts`) | 4.3 / 6.7 | 8.3 / 9.3 |

**What we learnt**
- **Tacit cannot yet sort what real workers name at 20 rules.** With the right amounts given it finds about 10 of 20 rules. With what workers name, where one candidate in ten is right, it finds about 2.
- Dropping amounts that others can stand in for is worth keeping. It about doubles what is found as soon as wrong amounts are among the candidates.
- **Its cost: it also drops real rules.** Where three real rules have amounts like -15%, -10% and -5% of the same thing, the pennies alone cannot say whether the first is a rule or the other two firing together, and Tacit takes the smaller reading away. That happened to 4 real amounts on the three practice companies, and with right amounts only it costs one rule of 20 with helping lines (9.7 to 8.7). Only the conditions could tell these apart: does the condition of the -10% rule also hold where the -15% was read? That is not built.
- What still holds it down: after a first reading of 165 candidates only about 16 are read in 4 balances or more. Most right amounts are not among them, so there is nothing to make the wrong ones up from.

**What it does not show:** a swarm. Workers name their candidates over six rounds and could be shown what Tacit dropped and why. That needs a model.

**One more look afterwards: the candidates of the real swarm, on its own company** (`FROM=14-tangled/try-2 TOGETHER=yes DRAW=6 rig many 20 1`, no model). Tacit gets exactly what the Haiku workers of `14-tangled` named, and all 318 facts.

| | Candidates | Right among them | Whole of 20, before / with the change | Right on new months of 120, before / with |
|---|---|---|---|---|
| Second try of `14-tangled` | 192 | 16 | 2 / 2 | 9 / 12 (6 at the start) |
| First try | 81 | 3 | 0 / 0 | 1 / 2 (0 at the start) |

On the swarm's own company the change makes next to no difference. The workers fitted their candidates to this company's balances, so far more of them stand for sums of its rules than in the random draws of the test above. And facts are not what was missing in that swarm: with every fact given, Tacit still makes 2 rules of the 16 right amounts.

## The change is taken out again (2026-12-18, later the same night)
Above it says that the dropping stays. It does not. `20-sparse` showed its flaw plainly: a flat amount is possible in every balance, so any real flat amount that is the sum of two other real ones was dropped, 6 of 32 real amounts in one company. All the measurements together:

| Where | Before the change | With it |
|---|---|---|
| 150 wrong amounts drawn at random from another company's workers (the counted companies) | 0.8 | 2.2 |
| 20 wrong amounts drawn at random | 4.3 / 6.7 | 8.3 / 9.3 |
| A real swarm's own candidates, on its own company | 2 | 2 |
| Right amounts only, as in `12-many` | 6.7 / 9.7 | 7.0 / 8.7 |
| Right amounts only, rules for 3 of 12 customers, 20 rules | 8.7 / 9.0 | 6.0 / 8.3 |
| The same with 37 rules | 5.7 / 6.3 | 5.7 / 5.3 |

It helps only where the wrong amounts are strangers to the company, which is not how a swarm's candidates are. So `src/swarm.rs` is again exactly as it was before the second try (83 tests). The way to do this properly needs the conditions: an amount should only be dropped for two others if their conditions also hold where it was read. That is not built.
