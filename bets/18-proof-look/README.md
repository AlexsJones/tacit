# A look at the proof when nearly every balance is wrong
In `14-tangled` the proof held 30 lines and none of them was one of the company's rules. The proof is Alex's check, and it is not changed here. This only measures two things, with no model and no pass mark.

**1. Would a check by places have kept the wrong lines out?** The check: the line's amount was read from the pennies in at least 4 of the places the line picks, and at most one place in twenty that it picks is one where the amount did not happen (`World::agrees`, a measure only).

| Lines the proof held | How many | Stand against the check |
|---|---|---|
| First try of `14-tangled` (Haiku swarm): no rule at all | 30 | 0 |
| Three practice companies, right amounts given: real rules | 20 | 6 |
| the same: pieces of a rule | 21 | 7 |
| the same: no rule at all | 28 | 5 |

So it throws out every wrong line of the swarm, and also 14 of 20 real rules. **It is no better proof as it stands.** With 20 rules only about 50 of 360 balances can be read clearly, so a real rule often has fewer than 4 clear places.

**2. What do the lines that are no rule cost on new months?** Balances right on new months over three practice companies, of 360 (`cost.txt`):

| | All held lines | Without the lines that are no rule | Real rules only |
|---|---|---|---|
| Right amounts given | 49 | 54 | 12 |
| With 20 wrong amounts as well | 42 | 19 | 12 |
| First try of `14-tangled`, one company, of 120 | 3 | 0 | 0 |

**What we learnt**
- **The lines that are no rule do not spoil new months.** Taking them out gains 5 balances in one case and loses 23 in the other. A line can be none of the hidden rules and still put new balances right, for example where it stands for two rules that fire together.
- So the weak proof is a matter of **what people can read from the program**, and less a matter of the outcome. A program of 30 lines that each fit one balance explains nothing, and it also does little harm.
- What holds the outcome down at 20 rules is still the rules that are not found, as in `15-sorting`.

**What it does not show:** anything with a model, and anything on companies that were not used before. "Real rule" is my own measure: alone the line puts right at least 80% of what one hidden rule changes on new months. A piece puts right at least 20%.

    PROOF=1 TOGETHER=yes DRAW=9 rig many 20 3          # and with WRONG=20
    SEE=1 rig proof-look 20 5 14-tangled/try-1
