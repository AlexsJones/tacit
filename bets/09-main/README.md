# The main agent writes the program (bet 1 of the goal of 17 December 2026)
Until now every swarm ran a program that Claude and Alex wrote by hand. Here the main agent gets the goal, writes the Tacit program, and the program runs the sub-agents.

## How it works
`tacit lead BRIEF.md --runs 36 ...`
1. **People give** the goal (`BRIEF.md`), the program at the start, the past months, two texts for workers, and the limits. No agent can change any of them.
2. **The main agent** reads them once and writes `program.tacit` and the texts for its workers.
3. **Tacit tries it out** with workers that only pretend, which costs nothing. If it does not run, the main agent hears why and can put it right, twice at most.
4. **Tacit runs it** with real workers. After 36 questions nobody can ask any more, and what was left until then is kept. Only lines that the proof let through can come back, also when the program breaks down on the way.

## The bet, set before the rehearsal was read
- **Companies:** three new ones with three hidden rules each, drawn with the id of the frozen commit from rules that no finder has ever had.
- **Two sides,** with the same workers, past months and runs (36 at most):
  - *main*: the program that the main agent writes. It writes a new one for every swarm, and does not see the one written by hand.
  - *hand*: `bets/06-race/tacit.tacit`, the best one written by hand so far.
- **Agents:** Claude Haiku 5.5 as the worker on both sides. Claude Opus 5.5 as the main agent. Both without tools, files or notes.
- **Each side runs twice on each company,** because one run is mostly luck with a small worker. That makes six swarms on each side.
- **Pass:** over all of them, the main agent's programs get at least as many balances right on 20 new months as the one written by hand.
- A main agent whose program never runs gets what the starting program gets.

**Reported beside it:** rules found, runs, tokens and cost. What the main agent costs is shown apart, because the one written by hand cost people's time.

**Limit:** $3 at API prices, and one evening. If it fails, one thing is changed and it is tried once more on new companies.

**What it cannot show:** that the programs are better because of Tacit. Both sides have it. That is bet 3.

## Rehearsal (not counted): 213 against 211 of 240
Two companies with old rules, one swarm on each side. $0.9 in all, 4 minutes. Opus wrote a program that ran at the first try, both times. It gives every worker another angle to look from, and once it uses `helping` to send a worker to repair a line that is half right. The one written by hand asks every worker the same.

| | Main agent's program | By hand |
|---|---|---|
| Company 1 | 120 of 120, 24 runs | 120 of 120, 21 runs |
| Company 2 | 93, 36 runs | 91, 36 runs |

Before that, Haiku was tried alone on the rehearsal company of bet 5: the Tacit side got 98 of 120, and plain notes 38. With DeepSeek and bigger models the two were always the same. It is one company and shows nothing yet, but it says where to look in bet 3: **with small workers Tacit may matter much more.**

Nothing was changed after the rehearsal. **The commit with this text is the frozen code, and its id draws the companies.**

## FAILED at the first try (commit e95cf9d, 8 minutes, $1.95)
Three new companies, two swarms on each side for each of them. Balances right on new months, of 120 each time:

| Company | Right at the start | Main agent's program | By hand |
|---|---|---|---|
| 1 (2.19, 1.19, 2.14) | 22 | 62, 63 | 62, 79 |
| 2 (2.30, 1.36, 2.18) | 21 | 103, 102 | 120, 107 |
| 3 (1.10, 4.10, 1.41) | 12 | 47, 51 | 50, 32 |
| **All, of 720** | 110 | **428** | **450** |

**What we learnt**
- **The main agent can do the job.** All six programs ran at the first try, and they are sensible: other angles for other workers, repairs of lines that are nearly right. They got 95% of what the one written by hand got, with a quarter fewer tokens. The pass mark was "at least as many", so it is a fail. The difference is smaller than what two runs of the same program differ by.
- **Both sides stall in the same way.** A worker finds a piece of a rule ("kind 50 and over 5,000 pounds"). It spoils nothing, so it is proven. The balances behind the whole rule are then explained, and nobody looks for it any more. Such pieces are right on the past months and wrong on new ones.
- **The workers never saw the best evidence.** On company 3 there are 64 balances that are off by exactly 2%, and 15 by exactly 30 pounds. Those are two of its three rules. A worker got a random handful of wrong balances and had to notice that by itself.

**What it does not show.** With two runs each, 428 against 450 does not show that the one written by hand is better either.

**A slip of mine:** the rig was rebuilt while the run was going on. The part that passes questions on was the same, no question failed, and Tacit itself was not touched.

## Rehearsal 2 (not counted, the three used-up companies, main agent's side only)
First idea for the one change: words for what is left over again and again (`clues`, `behind`, `simplest`). The main agent used them well, and it made **no difference**: 214 of 360, and the same programs without them got 428 of 720. A worker was told "30.00 more, in 15 balances", saw seven of those, and guessed "kind 50", then "kind 50 and older than a week", then "kind 50 and not in GBP". The rule was "more than 5,000 pounds". So the clue was not what was missing. **A small worker has one guess for each question, and it guesses the condition wrong.** These words stay in the language and are no longer on the main agent's page.

## Rehearsal 3 (not counted, the same companies, main agent's side only)
Second idea: one answer may hold many lines (`measure_each`). Workers sent 10 to 16 lines in each answer, and the result was 220 of 360. That is 6 more than without it, which is noise, so it is **no real difference** either. They found the amounts at once ("30.00", "3% of full") and not when they apply. Company 3 ended with eight pieces and none of its three rules whole.

## Small bet: show where an amount happened (36 Haiku questions, $0.13)
A line has an amount and a condition. `where_it_happened(HELD, LINE, N)` takes the amount without the condition and deduces from the pennies in which places it is missing. Without a model, on the nine rules of the used-up companies and with nothing held: about 1,950 marked places could be checked, and 6 of those marks were wrong.

Question: does a worker get from a half-right line to the whole rule in one go? Pass mark, set before: at least 9 of 18, and twice as many as with what it hears today. **PASSED: 11 of 18, and 3 of 18 as today** (`probe-where/run-1`). The first start of this probe asked nobody anything because of a keyword used as a name, and is no result.
What it does not show: I wrote the half-right lines, and their amounts were right. Two of the nine rules were never found, and both look at the customer's other invoices.

## The second try: one change
**The language can say where an amount happened.** The main agent reads about `where_it_happened` on the page with the words and decides for itself whether to use it. `clues`, `behind`, `simplest`, `measure_each` and `leave each` stay in the language and are not on that page. The program written by hand stays as it is.

Both sides also run on a better core, so this makes no difference between them: `prove` also starts its search from the lines that seem to help, `measure` tells a worker when a line leaves less to explain, and `measure` lets a line take the place of held lines that do a part of the same. Before, a whole rule was tried on top of its own pieces and looked wrong.

The pass mark stays: at least as many balances right as the one written by hand, over three new companies with two swarms each.

Before it, rehearsal 4 on the used-up companies 1 and 3, main agent's side only. The second try is only spent if that gets at least 140 of 240 (so far 94 to 113, by hand 112).

**Rehearsal 4: 155 of 240, so the second try goes ahead.** Company 1 was solved whole, 120 of 120 and all three rules, with 24 of its 36 runs. Company 3 stays at 35: one of its rules looks at payments in the same calendar month over all of a customer's invoices, and no worker read that off. One company solved and one not is a lopsided result, so this is no sure thing.

Time limit for the second try: 20 minutes. Cost limit: $2.70. The nine rules of the first try are not in the draw.

## FAILED at the second try (commit c7c6c5d, 8 minutes, $2.30)
Three new companies, none of their rules used before. Balances right on new months, of 120 each time:

| Company | Right at the start | Main agent's program | By hand |
|---|---|---|---|
| 1 (1.13, 1.8, 1.30) | 39 | 39, 43 | 40, 41 |
| 2 (1.22, 1.20, 4.29) | 42 | 63, 68 | 66, 66 |
| 3 (3.16, 2.36, 2.26) | 52 | 56, 53 | 71, 74 |
| **All, of 720** | 266 | **322** | **358** |

**So bet 1 has failed twice, and we stop it.** Both tries together: 750 of 1,440 for the main agent's programs, 808 for the one written by hand.

**What it means, plainly**
- A main agent (Opus 5.5) **can write a Tacit program that runs sub-agents**: all twelve counted programs ran at the first try, and the six of this try all used the new word. It **did not do at least as well as the program written by hand**, on either draw.
- On this draw **neither side got far**. One whole rule was found in twelve swarms (by a main agent's program). Both sides added little to what was right at the start: 56 and 92 balances of the 454 that were wrong.
- The whole gap of 36 comes from company 3. There both handwritten swarms came upon "half off the latest kind 50", and neither of the main agent's did. On companies 1 and 2 the two sides are level, 213 each.

**What I had wrong.** After the small bet I wrote that a small worker is not bad at conditions and was only not shown the evidence. That holds for simple conditions ("more than 5,000", "the 1st of the month"). It does not hold for these rules. In company 1 a worker saw 14 right marks for "£150 more", all of them customers with nothing recent, and answered "older than 100 days", then "more than 1,000 and older than 90 days". Four of the nine rules look at a customer's other invoices. The small bet had already missed both of its rules of that sort, and I should have given that more weight.

**A flaw in the new word:** a customer with no invoices at all is shown as an empty line. For the rule "no invoice in the last 90 days" those are the most telling cases.

**What it does not show**
- Nothing about Tacit against no Tacit. Both sides were Tacit. That is bet 3, and it has not been run.
- Not that the handwritten program is better in general: two swarms each on three companies, and one company makes the difference.
- Not what stronger workers would do. All workers were Haiku 5.5 at low effort.
- No rehearsal had checked that these companies are neither too easy nor too hard for the workers. They were too hard. That does not change the result.
