# Small bet: does it still see anything with 20 rules at once?
Bet 3 of the goal needs companies with 20 and 40 rules. So far `where_it_happened` and `conditions` were tried with three. With 20 at once, nearly every balance has several rules behind it.

**The test, set before anything was built. No model.**
- Companies with 20 rules at once, six of them, on books that were not used before. The rules come from the 37 used-up ones whose amounts I have written down (`10-conditions`).
- Tacit gets all the amounts, and all the facts that workers have named so far in one list. It works in rounds: conditions for every amount, proof, and the next round with what is held. It stops when a round changes nothing, or after 10.
- Two ways: what is held is only what is proven, or also the lines that bet 2's measure says are helping. In both, only proven lines count at the end.
- A rule is whole if one held line puts right at least 80% of what the rule changes, alone, on new months.
- **Pass: at least 7 of 20 whole on average, in the better of the two ways.** With three at a time it was 12 of 18, so this is about half as good.
- Reported: 5, 10 and 37 rules, balances right on new months, and minutes.
- Limit: one hour.

**What a pass would not show:** that workers find the amounts when 20 rules are tangled. Here they are given.

## FAILED at the first try (commit b871897): 2.7 of 20, where 7 were needed
| Rules at once | Whole on average, proven only | With helping lines | Right on new months, of 720 |
|---|---|---|---|
| 5 | 2.3 | 2.8 | 155 at the start, then 358 and 409 |
| 10 | 6.3 | 6.3 | 56, then 329 and 330 |
| 20 | 2.7 | 2.7 | 6, then 72 and 72 |

**What we learnt:** with 20 rules it is all or nothing. Company 6 got 11 of 20, because each rule that is held makes the next one visible. The other five had two or fewer and never got going. Tacit looked for one amount at a time, so it could read a balance only if this amount explained all that was missing there. With 20 rules at once hardly any balance is like that.

## The second try: one change
**All known amounts are looked at together.** For each balance Tacit tries small combinations of amounts and places. If the pennies leave one way only, and that way is very unlikely to be chance, all of it is read at once: what happened, and what did not. What is held already is taken as it is, and a combination may also put it right.

First a check on practice companies: how many of these readings are true. Then six new companies with 20 rules and the same pass mark: at least 7 of 20 whole on average. If it fails again, this idea stops.

**Practice, not counted** (`DRAW=9`, three companies with 20 rules, nothing held yet for the readings):

| | Readings that it happened | True | Whole of 20, proven only / with helping lines |
|---|---|---|---|
| One amount at a time | 30 | 93.3% | not run |
| All together | 208 | 97.6% | 7.0 / 7.0 |
| All together, and how often each amount happens is learnt from the first readings | 327 | 95.1% | 7.7 / 9.3 |

The last one is frozen for the second try: `TOGETHER=yes DRAW=2 rig many 20 6`. Tuning was done on the practice companies only.

## PASSED at the second try (commit 5a02cc1, `result-20-second.txt`): 10.2 of 20, where 7 were needed
| Rules at once | Whole on average: one amount at a time | All together | Right on new months, of 720 |
|---|---|---|---|
| **20, second try (six new companies)** | 1.8 | **10.2** (proven lines only: 9.2) | 8 at the start, then 48 and **130** |
| 20, first try (other companies) | 2.7 | not run | 6 at the start, then 72 |
| 10 (a look, not counted) | 6.3 | 6.8 | 56 at the start, then 330 and 347 |
| 5 (a look, not counted) | 2.8 | 3.2 | 155 at the start, then 409 and 448 |

All with the helping lines in place while the work goes on; only proven lines count at the end. The run of the old way on the second try's companies was done after the result, for a fair comparison. 33 minutes from the test set down to the result, $0, no model.

**What we learnt**
- **With 20 rules tangled, Tacit has to read all amounts together.** Looking for one at a time, it finds next to nothing. Reading small combinations, weighing them against chance, and learning how often each amount happens gives ten times as many readings, about 95% of them true on practice companies.
- With 5 and 10 rules it makes little difference.
- Lines that only seem to help are worth a little here: 10.2 against 9.2 rules.

**What it does not show**
- Half of the rules is not half of the balances: 130 of 720 (18%) are right. One missing rule spoils a balance. So in bet 3, balances right will be low on both sides with 20 rules, and the share of money explained should stand beside it. The pass mark of bet 3 stays as it is.
- I gave the amounts, and the rules are used-up ones. Whether workers find amounts among 20 tangled rules is not tested.
- Nothing about Tacit against no Tacit.

**37 rules at once (a look, two companies, `look-37-together.txt`): nothing.** 0 of 37 rules whole, 1 of 240 balances right. So what works with 20 does not reach the 40 of bet 3.
