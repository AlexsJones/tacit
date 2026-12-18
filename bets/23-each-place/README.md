# Small bet: a sum that could belong in two places is tried in each
**Why.** Two new things passed their tests and do not work together yet (`22-how-many`). `amounts_seen` names the amounts from the pennies. Counting finds a condition from how many places took an amount. But with Tacit's own amounts, counting added nothing (303 of 720 balances against 311).

The reason: "£10 on every invoice that is not in GBP and under £200" mostly hits one invoice of a customer. So £10 is left over, and hardly ever £20. The pennies cannot say whether the £10 belongs to the customer or to one invoice. The word always chose the customer, and there no condition can be found.

**The one change, set down before it was built.** When the pennies cannot say where a flat sum belongs, `amounts_seen` puts it in the first of the places it was given. So a program can ask twice, with the places in each order. It reads each list on its own, because the same sum in two places at once cannot be told apart. All the lines go to the proof, and the proof decides.

**The test. No model.** Six new companies (`DRAW=13`), 20 rules, each for 3 of 12 customers. Nobody gives the amounts. On the same six companies: asking once, as before, and asking twice.
- **Pass: asking twice gets at least 36 more of the 720 balances right on new months (5 points), with proven lines only, and no fewer whole rules on average.**
- Reported: the same on tangled companies.
- Practice on `DRAW=91`, not counted. Limit: 30 minutes for the counted run.

**What a pass would not show:** anything about a model or about Tacit against no Tacit.

**Practice, not counted** (`practice.txt`: three companies, `DRAW=91`, nobody gives the amounts)

| | Rules with their amount named, among how many | Whole rules of 20 | Balances right on new months, of 360 |
|---|---|---|---|
| Asking once | 11.7 of 20, among 17 | 5.0 | 152 (42%) |
| Asking twice | 13.3 of 20, among 22 | 8.0 | 178 (49%) |

At the start: 82. With the right amounts given, the same companies reach 238. Asking twice takes about twice as long. Frozen as built: 87 tests pass, and the old recordings replay the same.

## FAILED at the first try (commit 6bea630, `result-1.txt`): 1 more balance where 36 were needed
| Six new companies (`DRAW=13`), nobody gives the amounts, no model | Rules with their amount named, among how many | Whole rules of 20 | Balances right on new months, of 720: proven / with helping lines |
|---|---|---|---|
| At the start | | | 186 (26%) |
| Asking once | 9.5 of 20, among 17 | 5.5 | 338 (47%) / 315 |
| Asking twice | 10.8 of 20, among 21 | 5.8 | **339 (47%)** / 343 |

By company, asking once and then twice: 49 and 47, 49 and 43, 60 and 66, 68 and 66, 41 and 48, 71 and 69. Three got better and three got worse. About 26 minutes for all three runs, $0. The rig from before this change gives exactly what asking once gives (338 and 5.5), as it should.

Practice had shown 26 more of 360. It did not hold on new companies.

**A look afterwards, on the same used companies** (`look-afterwards.txt`)

| Lines held, over the six companies | Asking once | Asking twice |
|---|---|---|
| Real rules (do 80% or more of one rule) | 33 | 35 |
| Pieces of a rule | 22 | 27 |
| No rule at all | 49 | 66 |

- **Asking twice found 6 rules that asking once had missed, and lost 4 that asking once had found.** The second list changes what is read and which lines the proof takes, also for rules that were already found.
- It brought 17 more lines that are no rule at all. Over the six companies those cost little: 339 balances with them and 348 without.
- **Asking once was already better than I had assumed.** With counting in the core, most flat sums on invoices are found where the pennies show the place. Of 28 such rules in these companies, asking once found 9 whole and asking twice 9.

**What it means:** the mark of 36 balances came from practice companies where these sums were mostly missed. On new companies there is much less left to gain.

## Second try, set down before the change was built
**The one change:** Tacit does not ask both ways at once. It asks the first way until nothing more is proven. Only then, with those lines held, it asks the second way, for what is still left over. So a sum that already has its rule is not tried again in another place, and the second list cannot disturb the first.

**The test:** six new companies (`DRAW=14`), everything else the same, the mark unchanged: **at least 36 more of the 720 balances right on new months than asking once, with proven lines only, and no fewer whole rules.**

I expect this to fall short of the mark, because the look shows little left to gain. It is run anyway, so that the question is closed by a measurement. If it fails, this bet has failed twice and stops, and asking once stays as it is.

**Practice for the second try, not counted** (the three companies of `DRAW=91`): asking the second way afterwards gets 160 of 360 balances right and 6.7 whole rules. Asking once: 152 and 5.0. Asking both ways at once: 178 and 8.0. Frozen as built (rig switch `TWICE=after`; the core is not changed).

## FAILED at the second try (commit 63772c2, `result-2.txt`): 4 more balances where 36 were needed
| Six new companies (`DRAW=14`), nobody gives the amounts, no model | Whole rules of 20 | Balances right on new months, of 720: proven / with helping lines |
|---|---|---|
| At the start | | 168 (23%) |
| Asking once | 7.2 | 325 (45%) / 318 |
| Asking the second way afterwards | 7.2 | **329 (46%)** / 325 |

By company, once and then afterwards: 38 and 38, 49 and 54, 53 and 53, 61 and 60, 78 and 78, 46 and 46. About 16 minutes, $0.

**This bet has failed twice and stops.**

**What it means**
- **Trying an unsure sum in each place is not worth it.** On new companies it adds 1 balance of 720 when both ways are asked at once, and 4 when the second is asked afterwards.
- **Asking once stays as it is.** With counting in the core it already finds most flat sums on invoices, because the pennies usually show the place somewhere.
- The practice companies misled me twice here (26 more of 360, then 8 more). Three companies are too few to set a mark by.

**What stays in the code:** `amounts_seen` puts an unsure sum in the first place it is given. With the customer first, as every program has it, that is exactly what it did before (the check in `result-1.txt` shows the same numbers). The rig switches `TWICE=yes` and `TWICE=after` stay off.

**Where Tacit stands with no model**, asking once, proven lines only, on three separate sets of six new companies with 20 rules, each for 3 of 12 customers:

| | At the start | With Tacit, nobody gives the amounts |
|---|---|---|
| `DRAW=12` | 174 of 720 (24%) | 303 (42%) |
| `DRAW=13` | 186 (26%) | 338 (47%) |
| `DRAW=14` | 168 (23%) | 325 (45%) |

With the right amounts given it is 434 of 720 (60%) on `DRAW=12`. So what a swarm of workers can add is the amounts Tacit cannot see, and the facts for conditions it cannot find.
