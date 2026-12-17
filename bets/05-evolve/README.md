# Bet 5: can a Tacit program improve itself?
Set before anything was built or run.

**What it tests.** One Tacit program runs three generations by itself, in a company with three hidden rules in force at once. Forking, measuring, keeping and joining happen inside that program. The rig only makes the books, starts the program, and judges it at the end.

**Pass (Alex's):** it finds at least 2 of the 3 rules, and beats the starting language on 20 new months (p < 0.05). 60 minutes at most.
- *Found* is bet 3's mark: with that rule alone in force on the new months, one of the lines the program holds at the end gets at least 80% of the affected balances right. How many it spoils is reported.
- *Beats:* balances right in each of the 20 months, with the lines and without them, exact two-sided sign test over the months.

**Each generation:** 4 workers at once, each with other cases to look at and up to 3 tries. So at most 36 runs.

**Compared with plain notes,** which does not decide the pass and is reported either way. The same model, months, workers, tries and answers from measuring. But each worker leaves a note in English, the next generation reads all the notes, and nothing is measured before it is passed on. At the end one more agent turns the notes into rules, with up to 3 tries to make them run. Those are extra runs that the Tacit side does not get.

**Proof.** Nothing enters unless it puts wrong balances right and spoils none. Two unknown rules can cancel out on one balance, and then a correct line seems to spoil it (bet 4). So a line that is refused is set aside, and after each generation Tacit takes, out of all the lines left so far, the group that puts the most past balances right and spoils none.

**The three rules** are drawn when the code is frozen, with the first 8 digits of that commit's id as the seed, so nobody can know them while building. They come from the rules that have a right answer in `rig/src/set_*.rs` and that no finder has ever been given, without
- rules that leave an invoice out or write it off (1.1, 1.12, 2.20, 2.44, 3.13, 4.33),
- caps, floors and rounding, which would have to come after all other rules (2.9, 2.17, 2.31, 2.34, 2.45, 3.35, 3.7),
- rules about exchange rates, which the finder is not shown (1.16, 2.12, 2.41),
- rules that change fewer than 15 of the 360 past balances on their own, as before. The next one drawn takes its place.

**What is right** with three rules in force: each adds and takes off what it did when it was the only one, as in bet 4.

**Model:** DeepSeek Flash with low thinking, for both sides. Rehearsals use rules from bet 3 and do not count.

## Rehearsal (not counted): three rules from bet 3, 3.11, 2.25 and 4.16
11 minutes, $0.52. On 20 new months the starting program gets 37 of 120 balances right, plain notes 102 (2 of 3 rules), and the Tacit program 120 (3 of 3).
- In generation 1 all four workers found the USD rule exactly, but it spoiled one balance where two rules cancel out. Tacit held a narrower version that spoils nothing, and swapped it for the right one in generation 2, when its partner had been found. Bet 4's gate would have refused it.
- The notes side saw the same thing and drew the wrong conclusion: for two generations the notes said that the USD rule "cannot be unconditional".
- Two of the five lines at the end are small corrections to the edge of another line. They are right, but they make the language longer than it has to be.
- Both recordings give the same lines when replayed without a model.

Nothing was changed after it. **The commit with this text is the frozen code, and its id is the seed.** Past months start at 2100, the 20 new ones at 2200.

## PASSED at the first try (13 minutes, $0.48). Plain notes did just as well
Seed 49888004 drew 1.9, 4.12 and 1.31 out of 42. Rule 1.39 was drawn too and left out, because it changes only 7 past balances. Nothing in the code changed after the freeze, and both recordings replay to the same lines.

| | Rules found | Balances right on 20 new months | Runs | Tokens written |
|---|---|---|---|---|
| Starting program | - | 16 of 120 | - | - |
| **Tacit, improving itself** | **3 of 3** | **120 of 120** (better in 20 of 20 months, p = 0.000002) | 26 | 333,740 |
| Plain notes | 3 of 3 | 120 of 120 | 37 | 436,814 |

Tacit's three lines, each 100% right on its own rule with nothing spoiled:
```tacit
rule WEEKEND_UPLIFT at invoice: when weekday(date) == "Saturday" or weekday(date) == "Sunday" left += 1% of full
rule DecemberDiscount at invoice: when month(date) == 12 left -= 6% of full
rule MIXED_CURRENCY_UPLIFT at invoice: when any(mine.currency != currency) left += 1% of full
```

### What happened
- Generation 1 proved two rules. Nobody found the third. 45 of 292 wrong past balances were right.
- Generation 2 started from a program that already ran those two. All four workers found the third within two tries. 292 of 292, after 17 runs and 262 seconds.
- Generation 3 had nothing left to find, and wasted 9 runs, because the program does not stop when nothing is wrong. None of its lines got in.

### What we learnt
- A Tacit program can improve itself: fork workers, measure, keep what is proven, join it, and start the next generation from there.
- What one generation leaves behind makes the next one's problem smaller.

### What it does not show
- **That Tacit is better than plain notes.** In the bet they tied. In the rehearsal Tacit won, 120 to 102, but that does not count. Tacit was done with fewer runs, but that was not something we set out to measure, and it is one company.
- The notes side also had its lines measured by Tacit, and wrote its last answer in Tacit. So this compares what is left behind, and not Tacit with no Tacit.
- Anything beyond made-up books, three rules that each fit on one line, and 12 workers.
