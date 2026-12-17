# Small bet: does it still work when half of the amounts are wrong?
In `12-many` Tacit got the 20 right amounts and nothing else. Real workers also name wrong ones.

**The test, set before it was run. No model.**
- The same as the second try of `12-many`, on six new companies with 20 rules (`DRAW=3`). Beside the 20 right amounts stand 20 wrong ones.
- The wrong ones are real: amounts that workers wrote in earlier bets (`09-main`, `11-whole`) and that no rule in the pool has. Each company draws its own 20.
- **Pass: at least 7 of 20 rules whole on average, in the better of the two ways** (proven lines only, or with helping lines).
- Reported: the same companies without wrong amounts, how many held lines have a wrong amount, balances right on new months, minutes.
- Limit: 30 minutes.

**What a pass would not show:** that workers find the right amounts among 20 tangled rules. They are still given.

## FAILED at the first try (commit 4c01de0, `result-1.txt`): 3.2 of 20, where 7 were needed
| The same six companies, 20 rules | Whole on average, proven only / with helping lines | Right on new months, of 720 (11 at the start) |
|---|---|---|
| 20 right amounts and 20 wrong ones | 3.0 / **3.2** | 44 / 43 |
| Right amounts only (a look) | 7.3 / 8.2 | 88 / 81 |

**What we learnt**
- Wrong amounts undo more than half of the gain. The proof mostly holds: 0 to 3 lines with a wrong amount were held per company. The loss comes before it. With twice as many amounts there are many more combinations, so few balances can be read in one way only.
- It is the same trouble as with 37 rules at once, where nothing was found: balances are read one by one, and one balance does not hold enough to choose.

## The second try: one change
**How likely each amount is, is learnt from all past balances together, also from those that can be read in several ways, and likely combinations are gone through first.** Until now only balances with one clear reading counted, every amount kept at least 2%, and combinations were gone through by size. A wrong amount should sink to almost nothing and stop being in the way.

Tuned on practice companies only (`DRAW=9`). Then frozen, and run on six new companies (`DRAW=4`) with 20 right and 20 wrong amounts. The same pass mark: at least 7 of 20. Limit: one hour with the building. If it fails again, this idea stops. 37 rules at once are looked at again, not counted.

**Practice, not counted** (`DRAW=9`, three companies, 20 right and 20 wrong amounts; whole of 20, proven only / with helping lines):

| | With wrong amounts | Right amounts only |
|---|---|---|
| As in the first try | 4.7 / 4.7 | 9.3 (from `12-many`) |
| The change, every amount starting at 13% | 5.7 / 5.7 | 9.7 / 10.3 |
| The change, every amount starting at 4%: **frozen** | 7.3 / 6.7 | not run |

With the change hardly any line with a wrong amount is written at all (0 in two of the three companies). Leaving those lines out by hand made no difference (5.0), so they are not what costs rules.

## PASSED at the second try, narrowly (commit ae5076d, `result-2.txt`): 7.2 of 20, where 7 were needed
| Six new companies, 20 rules (`DRAW=4`) | Whole on average, proven only / with helping lines | Right on new months, of 720 (11 at the start) |
|---|---|---|
| **20 right and 20 wrong amounts, the second try** | **7.2** / 7.0 | 90 / 74 |
| The same, as in the first try (run afterwards) | 4.7 / 3.3 | 60 / 43 |
| Right amounts only (a look) | 10.2 / 10.3 | 114 / 132 |

41 minutes from the second try set down to the result, $0, no model. By company: 12, 6, 3, 9, 8 and 5 whole rules.

**What we learnt**
- **Learning from all balances together makes wrong amounts mostly harmless as lines:** in three of the six companies no line with a wrong amount was held, in the others 2 to 4.
- **They still cost about three rules of ten.** With right amounts only it is 10.2. A wrong amount is not in the way as a line. It blurs what can be read from a balance.
- Helping lines did nothing here (7.0 against 7.2).
- **37 rules at once: still nothing** (0 of 37, two companies, `look-37-again.txt`).

**What it does not show**
- The pass is narrow: 43 whole rules in six companies, where 42 were needed. Three companies are under 7.
- Amounts are still given, right ones and wrong ones. Whether workers find the right ones among 20 tangled rules is not tested, and that needs a model.
- Nothing about Tacit against no Tacit.

**For bet 3:** with 20 rules Tacit gets about a third to a half of the rules and about an eighth of the balances. With about 40 it gets nothing, so a company of 40 would not pass the rehearsal ("neither side gets nearly everything or nearly nothing"). The pass mark of bet 3 is Alex's and stays.
