# Can a swarm find out what nobody wrote down?

Made 2026-12-16 20:32:58. Size `smoke`. Model `zai-org/GLM-5.3`. Step limit 40. The rules for reading this were written beforehand, in `PLAN.md`.

## The short answer

**Rethink.** 0 of 2 language swarms closed at least half of the gap and found at least two house rules. 2 closed less than a fifth.

*This was a `smoke` run. It shows whether everything works. Its numbers are too small to mean anything.*

2 months that nobody had seen, the same ones for every language. A month is right only if every balance in it is.

| Fresh agents with | Months completely right | Balances right | Gap closed | House rules found | Tokens for each right month | Steps |
|---|---|---|---|---|---|---|
| Template: the goal and nothing else | 0% | 58% | | | none right | 2 |
| **tacit1**, grown by its swarm | 0% | 58% | 0% | 0 of 7 | none right | 2 |
| **trails1**, grown by its swarm | 0% | 58% | 0% | 0 of 7 | none right | 2 |
| **notes1**, grown by its swarm | 0% | 58% | 0% | 0 of 7 | none right | 2 |
| Perfect Tacit, by hand | 100% | 100% | | | 2,215 | 1 |
| Perfect word alone, by hand | 100% | 100% | | | 13,406 | 4 |
| Perfect notes, by hand | 100% | 100% | | | 11,550 | 2 |
| Perfect notes with code, by hand | 100% | 100% | | | 12,286 | 2 |

**The other questions**

- **Does evolving help?** 0 of 2 language swarms were clearly better than the template.
  - `tacit1`: +0% (+0% to +0%), p=1
  - `trails1`: +0% (+0% to +0%), p=1
- **Is it the language, and not only the practice?** Against notes grown with the same loop and the same number of runs, 0 of 2 were right more often, and 0 more were as good for at least 20% fewer tokens. 0 were worse.
  - `tacit1`: the same. Completely right +0% (+0% to +0%), p=1
  - `trails1`: the same. Completely right +0% (+0% to +0%), p=1
- **Do trails help?** 0 of 1 swarms with trails were clearly better than the one without.
  - `trails1`: +0% (+0% to +0%), p=1
- **Do swarms get further together?** Not shown. Best swarm alone 0%, together 0%: +0% (+0% to +0%), p=1. House rules found: 0 alone, 0 together. It took nothing from another swarm.

## Which house rules were found

Of the customers that each rule touches, how many balances were right. **Bold** is 80% or more.

| | kind 30 | kind 40 | paid early | carried over | under £1 | which rate | never arrived |
|---|---|---|---|---|---|---|---|
| Template | 0% | – | 0% | – | 0% | – | – |
| tacit1 | 0% | – | 0% | – | 0% | – | – |
| trails1 | 0% | – | 0% | – | 0% | – | – |
| notes1 | 0% | – | 0% | – | 0% | – | – |
| Perfect Tacit, by hand | **100%** | – | **100%** | – | **100%** | – | – |
| Perfect notes, by hand | **100%** | – | **100%** | – | **100%** | – | – |

- **kind 30:** an invoice of kind 30 does not count
- **kind 40:** 5% of an invoice of kind 40 is held back, and is not owed yet
- **paid early:** an invoice gets 2% off if a payment came within 7 days of its date
- **carried over:** £25.00 is added to an invoice from an earlier month that is not fully paid
- **under £1:** if less than £1.00 is left on an invoice, it is let go
- **which rate:** a foreign invoice uses the rate of the first of its month
- **never arrived:** nothing is owed for an invoice whose goods a customer says never arrived

## The path: how each swarm got there

Every ancestor of each winner, on the same months. This is the difference between the template and the result, one change at a time.

### tacit1

| | kind 30 | kind 40 | paid early | carried over | under £1 | which rate | never arrived |
|---|---|---|---|---|---|---|---|
| 0. Template, 67% of balances | – | – | – | – | – | – | 0% |


### trails1

| | kind 30 | kind 40 | paid early | carried over | under £1 | which rate | never arrived |
|---|---|---|---|---|---|---|---|
| 0. Template, 67% of balances | – | – | – | – | – | – | 0% |


### notes1

| | kind 30 | kind 40 | paid early | carried over | under £1 | which rate | never arrived |
|---|---|---|---|---|---|---|---|
| 0. Template, 67% of balances | – | – | – | – | – | – | 0% |



## The ceiling: what perfect knowledge is worth, in each form

2 months. Nothing here evolved.

| Fresh agents with | Months completely right | Balances right | Tokens for each right month | Steps |
|---|---|---|---|---|
| Template: the goal and nothing else | 0% | 8% | none right | 2 |
| Perfect Tacit, by hand | 100% | 100% | 2,310 | 1 |
| Perfect word alone, by hand | 100% | 100% | 18,113 | 4 |
| Perfect notes, by hand | 100% | 100% | 12,174 | 2 |
| Perfect notes with code, by hand | 100% | 100% | 10,652 | 2 |

- Perfect Tacit against perfect word alone, by hand: +0% (+0% to +0%), p=1
- Perfect Tacit against perfect notes, by hand: +0% (+0% to +0%), p=1
- Perfect Tacit against perfect notes with code, by hand: +0% (+0% to +0%), p=1

## Generation by generation

Balances right, for the best version and for the template, on the same new months each time. The best is flattered, because it is the luckiest of many. The exam is the fair number.

- **tacit1:** 33% (33%), 67% (67%), 42% (42%). Versions made: 0 of 4.
- **trails1:** 50% (50%), 67% (67%), 75% (75%). Versions made: 0 of 4.
- **notes1:** 58% (58%), 17% (17%), 33% (33%). Versions made: 0 of 4.
- **join:** 25% (25%), 42% (42%). Versions made: 0 of 2.

## Can this be trusted?

- **Replayed:** 56 of 56 recordings, picked at random, gave exactly the same result with no model.
- **Runs:** 56 finished, 0 not finished. 1 million tokens, 0 million of them not cached.
- **Ran out of steps:** 0 runs.
- **Right answers refused by the language:** 0 runs, and 0 of them never recovered.
- **Customers that no house rule touches:** 100% right, over all runs.
