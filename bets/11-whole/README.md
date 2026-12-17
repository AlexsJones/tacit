# Small bet: can a swarm do all of it by itself?
In `10-conditions` I gave the right amounts. Here nobody helps: workers find the amounts, workers name the facts, Tacit works out the conditions, and the proof decides. One program, written by hand.

**The test, set before anything was built**
- Companies 1 and 3 of bet 1's second try, with the same workers (Haiku 5.5, low) and the same limit of 36 runs, one swarm each.
- Balances right on 20 new months, as in bet 1. There the starting program got 91 of 240, the handwritten swarms 113 on average (40, 41 and 71, 74), the main agent's 96 (39, 43 and 56, 53).
- **Pass: at least 160 of 240.**
- Limits: one hour, $0.35.

**What a pass would not show:** these rules were among the 18 that the search for conditions was first tried on, so this is a rehearsal for new companies and no proof. And it says nothing about Tacit against no Tacit.

## PASSED, exactly on the mark: 160 of 240 (commit 743e6d2, `result-1.txt`)
| Balances right on new months | Company 1 | Company 3 | Both, of 240 |
|---|---|---|---|
| At the start | 39 | 52 | 91 |
| Main agent's programs (bet 1, two swarms each) | 39, 43 | 56, 53 | 96 on average |
| Handwritten swarm of bet 1 (two each) | 40, 41 | 71, 74 | 113 on average |
| **This swarm (one each)** | **60** | **100** | **160** |

The same workers and the same 36 runs. 156 thousand tokens for both companies, $0.15.

**What we learnt**
- **Workers named all six amounts,** without help. Tacit turned four of them into conditions that hold: "121 to 180 days", "10,000 to 20,000", "nothing dated in the last 90 days" and "an earlier invoice of the same kind".
- One rule came in as two lines from two workers, 10% of what is left and 10% of what is paid. Together they are the rule, 10% of the invoice.
- **Where it stalls:** two rules, "no other invoice in the same calendar month" and "a month with a Friday the 13th". Of the 32 questions about facts, 30 went to these two amounts, and no answer named the fact that was needed. The workers do not hear which facts others have named, or how near the best condition came. So they were asked the same thing again and again.

**What it does not show**
- One swarm on each of two companies, and a pass exactly on the mark.
- These rules were among the 18 that the search was first tried on. New companies can go worse.
- Nothing about Tacit against no Tacit.

**Next, not built yet:** a worker that names facts also hears which facts are there already and what the best condition still gets wrong.
