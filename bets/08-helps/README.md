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
