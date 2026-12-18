# Small bet: a swarm's candidates must not drown what Tacit sees
**Why.** A look with no model (`look.txt`), on the company where the Haiku workers of `14-tangled` named 192 candidate amounts, 16 of them right (20 tangled rules):

| What Tacit reads | Whole rules of 20 |
|---|---|
| The 20 right amounts, given | 16 |
| The amounts it names itself, with no worker | 5 |
| The workers' 192 candidates | **2** |

**With the swarm's candidates Tacit finds fewer rules than with no swarm at all.** The 16 right amounts are in the list. The 176 wrong ones drown them: read all together, so many combinations fit a balance by chance that nothing is clear. Tonight's counting changes nothing there (2 before and after). And the program `seen`, written tonight for bet 3, reads the workers' candidates together with Tacit's own. So with real workers it could do worse than Tacit alone. That is a swarm made worse by Tacit's way of taking it in, which is the opposite of what Tacit is for.

**The one change, set down before it was built.** A worker's candidate is read only once it shows in the pennies, by the same test as Tacit's own amounts: it is the whole leftover of 3 balances or more, with the held lines in place. `amounts_seen` takes the candidates as a fifth value and looks for them too. A candidate that does not show yet waits. Every time a rule is held, less is left over, and more candidates show.

**The test. No model.** Six new companies (`DRAW=15`) with 20 tangled rules, as the goal has them. For each, a list such as a swarm leaves behind: 16 of its 20 right amounts, and 176 wrong ones drawn from what the real Haiku workers named wrongly in `14-tangled`. Three ways on the same companies:
- **alone:** Tacit names the amounts itself, and the list is not used.
- **all:** Tacit's own amounts and the whole list are read together, as `seen` does it now.
- **shown:** Tacit's own amounts, and those of the list that show in the pennies.

Marks:
- **No hindrance: `shown` finds at least as many whole rules in all as `alone`.**
- **A help: `shown` finds on average at least 1.5 more whole rules of 20 than `alone`.**
- Reported: `all`, balances right on new months, and the same with rules for 3 of 12 customers.
- Practice, not counted: the two recorded swarms on their own companies (`FROM=14-tangled/try-1` and `try-2`), and `DRAW=9`. Limit: 40 minutes for the counted run.

**What a pass would not show:** that it holds with a real swarm's list. Wrong amounts drawn from another company are easier to tell from right ones than a swarm's own wrong guesses, which are often sums of two real rules. The two recorded swarms are used up as practice, so the real test needs a model.

## Practice, before the counted run (not counted; `practice-1.txt`, `practice-2.txt`)
Whole rules of 20, proven lines only:

| Company | alone | all | shown, as first built | shown, as run |
|---|---|---|---|---|
| The recorded swarm of `14-tangled/try-2` (192 candidates, 16 right) | 5 | 2 | 2 | 5 |
| The recorded swarm of `14-tangled/try-1` (81 candidates, 3 right) | 0 | 0 | | 0 |
| `DRAW=9` with a made list (16 right, 176 wrong) | 2 | 0 | | 2 |

**One refinement, made in practice.** As first built, `shown` did no better than `all`. The list showed why: workers name the same flat sum in the other place (`balance += 15` beside `left += 15`), and wrong sums that are the whole leftover of three balances by chance. So a candidate that is a flat sum, or a share of one of the bases, is not taken from the workers: Tacit's own search has every one of those already, and it knows in which place a sum belongs. Only what the search cannot say is taken (such as `7% of (full - 3000)`), and only once it shows.

**What that means, said before the counted run.**
- With the refinement `shown` gave exactly what Tacit gets alone, in all three. The harm is gone. There is no help.
- The reason is in the rules of this world: **33 of the 37 amounts are flat sums or plain shares, which Tacit's own search already tries.** Only 4 are of another kind. So a worker who names an amount tells Tacit nothing it can test, unless the amount is one of those 4 and shows.
- So the mark "a help" is not expected to be met. It is also the question of `15-sorting` from another side (find 16 right amounts among 176 wrong ones), and that line failed twice and is stopped. It is run once as set down, and there is no second try on it.
- The marks are as they were set down.

## The counted run (commit 9363765, `result-1.txt`): "no hindrance" PASSED, "a help" FAILED
Six new companies (`DRAW=15`), 20 tangled rules, a list of 16 right and 176 wrong amounts each. No model, $0, about 20 minutes.

| How the list is taken in | Whole rules, of 120 (proven only / with helping lines) | Balances right on new months, of 720 (5 at the start) |
|---|---|---|
| alone: not at all | 4 / 4 | 26 / 26 |
| all: read together with Tacit's own | 8 / 3 | 40 / 35 |
| **shown: only what shows in the pennies** | **10 / 11** | **65 / 64** |

- **No hindrance: PASSED.** `shown` found 10 whole rules where Tacit alone found 4, and no fewer in any company (0, 1, 0, 8, 1, 0 against 0, 1, 0, 2, 1, 0).
- **A help: FAILED.** It needed 1.5 more whole rules per company. It got 1.0 (1.1 with helping lines), and all of it in one company. In the other five `shown` was the same as Tacit alone. There is no second try: it is the question of `15-sorting`, which is stopped.

**Reported: the same with rules for 3 of 12 customers** (163 of 720 right at the start):

| | Whole rules, of 120 | Balances right, of 720 |
|---|---|---|
| alone | 30 | 316 |
| all | 26 | 291 |
| shown | 30 | 329 |

**What we learnt**
- **Reading a swarm's whole list can cost.** With rules for some customers it got 25 balances fewer than Tacit alone. With rules for all customers it got 14 more than alone, so the look at the one recorded swarm (2 whole rules against 5) was not the rule. I had called that the finding of the night from one company. That was too much.
- **Taking only what shows is never worse than alone in total, and better than reading all in both worlds** (65 against 40, 329 against 291). So the program `seen` of the rehearsal now takes workers' amounts that way.
- **Workers' amounts bring little either way.** With rules for some customers `shown` and alone find the same 30 rules. The reason is the world: 33 of its 37 amounts are flat sums or plain shares, and Tacit's own search tries all of those.

**What it does not show**
- What a real swarm's list does. The wrong amounts here come from other companies' workers. A swarm's own wrong guesses are often sums of two real rules, which are harder to tell apart. That needs a model: the rehearsal's columns `tacit-seen` and `tacit-alone` will show it.
- Anything about Tacit against no Tacit.

**For bet 3.** In this world the workers of the Tacit side can add facts, and 4 kinds of amount. Most of what the Tacit side gets right, Tacit reads from the pennies with words that were written by hand. So a pass of bet 3 here would say more about those words than about a swarm. The column `tacit-alone` is there so that nobody can read it otherwise.
