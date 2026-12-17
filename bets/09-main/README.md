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
