# Can Tacit see progress in big work? (bet 2 of the goal of 17 December 2026)
Set before any measure was written or tried. No model is asked.

**Why.** With 20 rules at once and half of them found, the proof keeps 56% of the right lines, and with 40 it keeps 14%. One right line rarely makes a whole balance right. Alex agreed that while the work goes on, a program may also hold lines that seem to help and are not proven yet. The finished program holds proven lines only.

**In the language**
```tacit
rule usd_fee at invoice: when currency == "USD" left += 8
try late_fee at invoice: when left > 0 and month_end - date >= 90 left += 15   [helps 63, hurts 4]
```
- `try` is a line that seems to help and is not proven. Whatever an agent leaves behind begins as one.
- `rule` is proven. Only Tacit makes a `rule` out of a `try`.
- What stands in `[ ]` is written by Tacit. What an agent writes there is ignored.
- A program at work runs both. Only `rule` lines can be given as a result.

**The test of the measure** that decides what may be a `try`
- A company has 20 rules at once, drawn from 60. Ten of them have been found, and their lines are right.
- Mixed in are ten wrong lines. They are rules that this company does not have, and not any ten: out of the 40, those that look most right on its past months, because each brings the balances closest in all when it is added alone.
- Tacit gets the 20 lines in a random order, and 60 past months with the right balances. It does not know how many rules there are, or how many lines are right.
- It is developed on practice companies. Then the code is frozen, and the commit's id draws 50 new companies.

**Pass:** over the 50 companies it keeps at least 80% of the right lines, and lets in at most 5% of the wrong ones.

**Reported, and does not decide:** the same with 5, 10 and 40 rules, what today's proof does on the same lines, and near misses (a right line with another number in it). A near miss that is kept is no harm at this stage: it brings the program closer, and the proof at the end still refuses it.

**Limit:** one evening on this machine. If it fails, one thing is changed and it is tried once more on new companies.

## Before the freeze
**The measure.** What counts is what is left over once the lines have done their work, and how much there is to write down about it. With the right lines that gets shorter. A line may be a `try` when it belongs to the set with the shortest leftovers, and three signs together are strong enough:
- *often*: it is in, exactly as written, over many sets of lines that explain the leftovers well
- *whole*: it looks right on all the balances it touches, and not on only a part of them. A wrong line that stands in for a rule nobody has found is right on a part
- *exact*: it gets worse if its amounts are 3% or 7% off

**Developed on** practice companies only (books 2,000,000 to 4,200,000). The weights were fitted on 1,200 of them. On 1,200 others, at this cut-off, about 82% of the right lines are kept and 4% of the wrong ones get in. Out of 2,000 batches of 50 drawn from those, **about 73% would pass**. So a fail is possible without anything being broken, and a pass by itself is not strong proof of the exact numbers.

**Tried and dropped:** fitting how much of each line is in the leftovers (67% / 17%), counting round amounts as simpler, dropping the weakest line and looking again, more starts.

**Rehearsal of the judge** with the made-up seed 00000001, which does not count: 84.6% / 3.0%.

**The structure is in the core.** `try` runs like a `rule`, what stands in `[ ]` is ignored, `helping(left, held)` writes the tries with their evidence, only `prove` makes a `rule`, and `give` refuses a line that `prove` did not let through. `--unproven yes` is a person's switch, for the side that has no proof to compare with. All four recordings of bet 5 replay to the same lines.

**The commit with this text is the frozen code, and its id is the seed.** `rig helps-judge ID` runs once.

## FAILED at the first try (commit ee7c994, 5 seconds, $0)
| On the same 50 new companies | Right lines kept | Wrong lines let in |
|---|---|---|
| **Needed** | at least 80% | at most 5% |
| **The new measure, 20 rules** | **76.6%** (383 of 500) | **6.2%** (31 of 500) |
| Today's proof, 20 rules | 48.6% | 6.4% |

Reported beside it, and deciding nothing:

| | New measure: right kept / wrong let in | Today's proof: right kept / wrong let in |
|---|---|---|
| 5 rules | 100% / 3.3% | 88.7% / 4.7% |
| 10 rules | 96.0% / 2.8% | 69.2% / 2.4% |
| 40 rules | 49.3% / 6.8% | not run |
| 20 rules, near misses | 94.2% / 50.0% of the near misses | 52.0% / 11.0% |

**Was it the measure or the draw?** The same frozen code on 40 other batches of 50, with made-up seeds: 83.3% right and 3.8% wrong on average, and 33 of 40 batches pass. One batch to the next differs by about 2.8 points on the right lines and 0.8 on the wrong ones. None of the 40 was as bad as this one on both. So it was an unlucky draw. It still counts as a fail: the 40 were not set down before, and the risk was known (about 1 in 4) and taken.

**What we learnt**
- The measure sees much more than the proof does while the work goes on: on the same companies it keeps 77% of the right lines, and the proof 49%.
- **The proof is not as clean as we said.** With half of the rules missing, it took in 32 of 500 wrong lines. They put some balance right by accident and spoiled none. "Puts right and spoils none" is strong when nearly everything has been found, and weaker before that. These wrong lines were picked to be the most convincing ones.
- 50 companies are too few for a margin of 3 points. That is a fault in how the bet was set up, not in the measure.

**What it does not show**
- That the measure works at 40 rules. It does not: it keeps half.
- Anything about agents. The wrong lines were picked by a program, and no agent wrote them.
- That a program with `try` lines in it gets further than one without. That is for the bets with agents.

## Second try, set down before it is run
**The one change:** 200 new companies instead of 50. The measure, its weights, the cut-off and the pass mark stay as they were. The rule for which lines are right and wrong stays too.

**Pass:** over the 200 companies at least 80% of the right lines are kept, and at most 5% of the wrong ones get in.

**What a pass would mean.** The average over the 40 other batches was seen before this was set down (83.3% and 3.8%), so a pass is expected, and it confirms that number on companies nobody has seen. It is no new discovery. A fail would mean that the practice numbers cannot be trusted.

**The commit with this text is the frozen code, and its id is the seed.** `rig helps-judge ID 200` runs once.

## PASSED at the second try (commit 3f60030, 200 new companies, $0)
| On the same 200 new companies, 20 rules each | Right lines kept | Wrong lines let in |
|---|---|---|
| Needed | at least 80% | at most 5% |
| **The new measure** | **82.2%** (1,644 of 2,000) | **3.5%** (71 of 2,000) |
| Today's proof | 50.2% | 6.0% |

Reported beside it: 5 rules 98.3% / 3.5% (proof 89.2% / 3.3%), 10 rules 95.7% / 3.2% (proof 77.8% / 2.6%), 40 rules 47.0% / 8.9%. Of near misses 45.5% get in (proof 12.3%).

**What we learnt.** The practice numbers hold on companies nobody had seen. While half of the work is still undone, Tacit can tell good lines from convincing wrong ones, where the proof throws half of the good ones away.

**What it does not show.** The same as after the first try: nothing about agents, not enough at 40 rules, and a near miss often gets in, so the proof at the end stays necessary.
