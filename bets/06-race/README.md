# Bet 6: is Tacit better to leave behind than notes?
Adopted by Alex on 17 December 2026. In bet 5 a Tacit program improved itself, and a swarm with plain notes did just as well. This asks which is better, over many companies.

## Run it
```
BASE_URL=http://HOST:PORT/v1 MODEL=glm-5.3 ./bets/06-race/run.sh          # first: a rehearsal, 2 companies, about 200 questions at most
BASE_URL=http://HOST:PORT/v1 MODEL=glm-5.3 ./bets/06-race/run.sh final    # later: 10 companies, about 1,000 questions. Needs the file FROZEN
```
It needs `cargo`, `curl` and `git`, and runs on Linux or a Mac. The options are at the top of `run.sh`. If it stops, or the server goes away, the same command carries on and asks nothing twice. Both end with a report in `out-*/REPORT.md`, and say how to push it back.

**What the model does:** answers questions, and nothing else. Books, proof and judging happen on the machine where you start it. The model never sees an answer for the new months.

## The test, set beforehand
- **Ten companies,** each with five hidden rules at once. The rules are drawn with the id of the frozen commit, from those that no finder has ever been given. A rule can turn up in more than one company.
- **Two sides,** with the same model, past months, questions and limits: up to four generations of four workers, with three tries each.
  - `tacit.tacit`: a generation leaves lines of Tacit. What is proven becomes part of the program that the next one starts from. It stops when nothing is wrong any more on the past months.
  - `notes.tacit`: a generation leaves notes in English, and the next one reads them all. At the end one more agent turns the notes into rules, and they go through the same proof.
- **Both sides** hear from Tacit how each of their lines does on the past months.
- **Pass:** over the ten companies Tacit gets more balances right than notes, on 20 new months each, with p < 0.05. The p is exact: in how many of the 1,024 ways to swap the two sides within companies is the difference at least this big?
- Rules found, questions and tokens are reported, and do not decide.

**The rehearsal** uses rules from bet 3 and does not count. It is there to see whether five rules are the right number. Too easy: both sides get at least 95% of all balances right. Too hard: both put right under 10% of the wrong ones. Then the number of rules changes before the code is frozen, and never after.

**If it fails,** one thing is changed, and it is tried once more on ten new companies. If it fails again, we say plainly that leaving Tacit behind does not beat good notes on this kind of work.

**If the server goes away,** everything stops and waits. Neither side can lose a worker to a bad connection, as happened in the first GLM runs.

## Trial on one company with DeepSeek Flash (not counted): notes did better
16 minutes, $0.72. Rules from bet 3: 2.38, 3.43, 2.32, 3.34 and 1.2. Everything ran without trouble.

| | Balances right on 20 new months | Rules found by one line | Runs |
|---|---|---|---|
| Starting program | 8 of 120 | - | - |
| Tacit | 52 | 2 of 5 | 48 |
| Notes | **75** | 4 of 5 | 49 |

Tacit also had rule 3.43, but as two lines, one for the 1st and one for the 15th, which the count of rules does not see. The balances do.

### Why Tacit stood still from generation 2 on
Its workers found the small EUR half of rule 2.32 in generations 2, 3 and 4, and "spoil none" refused it every time, because it spoiled 11 balances. Checked afterwards, without a model:

| On top of what Tacit held | Puts right | Spoils |
|---|---|---|
| the EUR line | 27 of 185 | 11 |
| the EUR line, once rule 3.34 is known | 64 of 85 | 0 |
| rule 3.34 | 111 of 185 | 11 |
| rule 3.34, with the EUR line already running | 148 of 169 | 0 |

So the line was right. On those 11 balances, rule 3.34 (£20 off), which nobody had found, cancels two small foreign invoices (£10 each). Proving lines as a group only helps once both have been found. Until then the next generation starts from the same place, and finds the same line again.

Notes can pass on "I believe this, but it is not proven". Tacit has no way to say that.

One company is far too few to say which side is better. But the reason is real, and it will come back whenever rules cancel out.
