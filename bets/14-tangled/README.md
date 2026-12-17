# Small bet: can workers name the amounts when 20 rules are tangled?
In `12-many` and `13-wrong-amounts` Tacit was given the amounts. Here nobody gives anything: one swarm, 20 hidden rules at once.

**The test, set before anything was built**
- One practice company with 20 of the used-up rules (`rig tangled 20 5`), workers Haiku 5.5 at low effort, at most 36 runs. Program: `swarm.tacit`, written by hand. A worker may name up to 5 amounts in one answer.
- **Pass: the workers name at least 8 of the 20 right amounts** (the amount to the penny, at the right waypoint, whatever the condition).
- Reported: rules whole, balances right on new months, tokens, dollars.
- Limits: $0.20 and one hour.

**What a pass would not show:** it is one swarm on one company, with rules that were used before. And nothing about Tacit against no Tacit.

## FAILED at the first try (commit 46697c5, `result-1.txt`): 3 of 20, where 8 were needed
| One swarm, 20 rules, Haiku workers | |
|---|---|
| Right amounts named | **3 of 20** (81 different amounts were named) |
| Rules whole | 0 of 20 |
| Balances right on new months | 3 of 120 (0 at the start) |
| Answers, tokens, dollars | 26 of 36 runs used, 69 thousand, $0.06 |

**What we learnt**
- **The clue was misleading.** "What is left over most often" said `5.75% more, in 8 balances` and `200.00 more, in 4 balances`. Those are sums of several rules (0.75% and 2% and 3%; 150 and 50). The workers took them for single rules.
- **Workers fitted single balances.** Of 96 lines, 45 put exactly one balance right and none put right more. Amounts such as 186.64 and 0.01.
- **The proof let 30 such lines in, and none of them is a real rule.** Each puts one balance right, and it cannot spoil a right one, because with 20 rules hardly any balance is right. So "puts wrong balances right and spoils none" does not hold wrong lines back when nearly everything is wrong. The proof is a person's check and was not changed.
- Only 2 questions about facts were asked, because nearly no amount had places that could be read.

## The second try: one change
**The workers' task.** They do not fit balances any more. Each names up to 30 simple candidate amounts that could add up to the differences, with no condition, and is told that a difference is mostly a sum of several rules. Tacit reads all candidates together and finds out which are real (`13-wrong-amounts`). The page (`FIND.md`) names no amount that I know to be right.

A new practice company (`rig tangled 20 6`), the same workers, runs and pass mark: at least 8 of the 20 right amounts named. Limit $0.12 and one hour. If it fails again, this stops.

**A pass would show less than it sounds:** naming many candidates makes it easy to hit right amounts. So what matters beside it is how many rules come out whole.

**Dry runs before the second try, with a script in the place of the workers ($0):** the script names 30 random round amounts in each answer. That gave about 200 different candidates with 9 or 10 of the 20 right ones among them, and Tacit found no whole rule. Two things were changed for it, both before freezing: with more than 40 candidates each starts lower than 4% (1.6 divided by how many there are; 40 or fewer are read as before), and candidates with no condition are not sent to the proof. Even so: 5 lines held, 0 rules whole. So with half of the right amounts missing and many wrong ones, nothing can be read, and the second try is mostly about what real workers put on their lists.

## PASSED at the second try on its mark, and hollow (commit 1513ab0, `result-2.txt`): 16 of 20 amounts named, 1 rule whole
| One swarm, 20 rules, Haiku workers | First try | Second try |
|---|---|---|
| Right amounts named | 3 of 20 | **16 of 20** |
| Different amounts named in all | 81 | 192 |
| Rules whole | 0 | 1 |
| Lines held | 30, none of them a real rule | 3, all with a right amount |
| Balances right on new months, of 120 | 3 (0 at the start) | 8 (6 at the start) |
| Runs used, tokens, dollars | 26, 69 thousand, $0.06 | 30, 73 thousand, $0.07 |

**What we learnt**
- **Small workers can name the amounts, if they are asked for simple candidates and not for fits.** 16 of 20 came, and no amount such as 186.64 any more.
- **Tacit cannot sort 192 candidates.** It found conditions for a handful of amounts and one whole rule. In `13-wrong-amounts`, 20 right amounts with 20 wrong ones gave 7 of 20 rules, and with no wrong ones 10. So the loss is now in Tacit's reading and not in the workers.
- With no fitted lines, the proof let in nothing wrong this time. The weakness found in the first try is still there.

**What it does not show**
- The pass mark was about naming, and naming many candidates makes it easy. As a test of the whole job this is a fail: 1 rule of 20.
- One swarm on one company each time, with used-up rules and the smallest model at low effort. A stronger worker may name fewer and better candidates.
- Nothing about Tacit against no Tacit.

**For bet 3:** as things are, a Tacit swarm that starts from nothing gets about 1 rule of 20 on a 20-rule company, and nothing with about 40. Bet 3 should not be run before a rehearsal shows more than that.
