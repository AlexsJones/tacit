# Bet 6: is Tacit better to leave behind than notes?

> **Replaced.** This was bet 6 of an older goal. The goal of 17 December 2026 replaced it: what to run now is in the [README at the top](../../README.md). `run.sh` here stops unless `OLD_GOAL=yes` is set. The files in this folder are still used by the newer scripts.

Adopted by Alex on 17 December 2026. In bet 5 a Tacit program improved itself, and a swarm with plain notes did just as well. This asks which is better, over many companies.

## Run it
```
BASE_URL=http://HOST:PORT/v1 MODEL=glm-5.3 ./bets/06-race/run.sh          # first: a rehearsal, 2 companies, about 200 questions at most
BASE_URL=http://HOST:PORT/v1 MODEL=glm-5.3 ./bets/06-race/run.sh final    # later: 10 companies, about 1,000 questions. Needs the file FROZEN
```
It needs `cargo`, `curl` and `git`, and runs on Linux or a Mac. The options are at the top of `run.sh`. If it stops, or the server goes away, the same command carries on and asks nothing twice. Both end with a report in `out-*/REPORT.md`, and say how to push it back.

**Before it starts** it asks one short question, and then eight real ones. If two or more of those are cut off, it stops there. A GLM model thinks at `high`, with room for 64,000 tokens in an answer. `EFFORT=low` or `MAX_TOKENS=...` change that, and need another `OUT` folder.

**What the model does:** answers questions, and nothing else. Books, proof and judging happen on the machine where you start it. The model never sees an answer for the new months.

## The test, set beforehand
- **Ten companies,** each with five hidden rules at once. The rules are drawn with the id of the frozen commit, from those that no finder has ever been given. A rule can turn up in more than one company.
- **Two sides,** with the same model, past months, questions and limits: up to four generations of four workers, with three tries each.
  - `tacit.tacit`: a generation leaves lines of Tacit. What is proven becomes part of the program that the next one starts from. It stops when nothing is wrong any more on the past months.
  - `notes.tacit`: a generation leaves notes in English, and the next one reads them all. At the end one more agent turns the notes into rules, and they go through the same proof.
- **Both sides** hear from Tacit how each of their lines does on the past months.
- **Pass:** over the ten companies Tacit gets more balances right than notes, on 20 new months each, with p < 0.05. The p is exact: in how many of the 1,024 ways to swap the two sides within companies is the difference at least this big?
- **Void:** if more than 1 in 10 answers on either side is cut off, the run says nothing about either side, whoever is ahead. It is neither a pass nor a failed try. Agreed with Alex on 17 December, before the second rehearsal.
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
**My limit, not the proof rule.** `prove` looked for the best group of lines, and never kept more than five. One rule had been found as two lines, so Tacit was full in generation 2. Its workers found the small EUR half of rule 2.32 in generations 2, 3 and 4, and there was no room for it. Each new generation started from the same place, and found the same line again.

Checked afterwards, without a model, on the same past months:

| | Puts right, of 323 | Spoils, of the 37 that were right at the start |
|---|---|---|
| the five lines Tacit held | 138 | 0 |
| the five lines and the EUR line | 154 | 0 |

**A correction.** This page first said that "spoil none" had refused the EUR line, because it spoils 11 balances beside the five others. It does, but those 11 were wrong with the starting program too, and `prove` measures the whole group against the starting program. It would have taken the line.

### Changed before the rehearsal
1. **`prove` has no limit of five any more.** It goes on from the best group with one more line or two at a time, by the same measure. Both sides are proven this way.
2. **A worker hears what the proof will say.** In generation 2 they were told that the right line had not earned its place.
3. `\n` in a prompt came out as the letter n, in one place on the Tacit side.

The trial's recorded answers, gone through again with this:

| Right on the 20 new months | Before | Now |
|---|---|---|
| Tacit | 52 of 120 | 62 |
| Notes | 75 | 75 |

Of the wrong balances that generations 3 and 4 get to see, 97 of 112 are now off by exactly £20, the rule that was missing. It was 43 of 112. Whether workers then find it is not shown: these are old answers to the old prompts. Both recordings of bet 5 still give the same lines.

**Lines on trial** (the next generation also runs lines that put right more than they spoil, not proven) were built as well, and are parked on the branch `lines-on-trial`. Without the limit they had nothing to add in this trial. In the recordings of bet 5 they came up in one generation out of six, with three lines, one of them right.

One company is far too few to say which side is better. It is also company 1 of the rehearsal, so only company 2 is new there.

## First rehearsal on GLM-5.3 (17 December, `out-rehearsal/`): void
62 minutes. 174 of 198 answers were cut off at 24,000 tokens before anything was said, 82 on the Tacit side and 92 on the notes side. All 66 first answers were. The report says Tacit 122 and notes 47 of 240, with 47 at the start, and that means nothing: the last agent on the notes side, which turns the notes into rules, was cut off in all three tries in both companies, so notes ended with no rules at all.

**Why:** GLM-5.3 always thinks, and at its highest level unless `reasoning_effort` is `low` or `high`. We never set it. The check before the start asked one short question, which went well.

The report also said "The number of rules is fine". It could not know that from this run, and says VOID now.

**Changed, the same for both sides:** GLM thinks at `high`, there is room for 64,000 tokens, eight real questions come first, and the rule about void runs. Tacit, the prompts and the pass mark are as they were. The next rehearsal goes to `out-rehearsal-2/`.

**The DeepSeek trial above would have been void too,** with 9 of 48 and 6 of 49 answers cut off. So "notes did better" there is no evidence either.
