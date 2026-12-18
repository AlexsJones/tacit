# A look: at which reasoning effort does a worker finish its answer?
**Not run yet.** It needs the model, and about 15 minutes of the rig. It decides nothing.

## Why
The first rehearsal for bet 3 ran on the rig on 18 December (`bets/17-rehearsal/out-sparse3`), with GLM-5.3 at effort high and at most 64,000 tokens for an answer. On every side, most answers used all 64,000 tokens for thinking and said nothing:

| Side | Company 21 | Company 22 |
|---|---|---|
| With Tacit | 24 of 34 answers said nothing | 22 of 36 |
| Without Tacit, one turn | 25 of 36 | 29 of 36 |
| Without Tacit, with code | 10 of 14 answers at 64,000 tokens or more | 9 of 15 |

So that rehearsal says little about either side. Before the next one, a setting is needed at which workers answer.

## What it does
`./bets/28-effort-look/run.sh` takes the first question that a worker got on each side in that rehearsal, word for word, and asks it at effort low, medium and high, twice each. That is 12 questions. It prints for each: the tokens, the seconds, whether anything was said, and what is in the answer (with Tacit: how many amounts were named and how many of them are right; without Tacit: whether there is a program).

## The mark, set before it runs
An effort is **usable** when every answer at that effort, on both sides, says something and uses at most half of the most tokens (32,000 of 64,000). The next rehearsal uses the highest effort that is usable.

If no effort is usable, the questions have to ask for less, on both sides alike, and that is a change for Alex to agree to.

## What it cannot show
- Which side is better. It is one company, which the model has seen, and one question on each side.
- That a lower effort finds as much. It reports how many right amounts a worker named, as a first sign only.
