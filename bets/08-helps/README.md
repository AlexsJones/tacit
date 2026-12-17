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
