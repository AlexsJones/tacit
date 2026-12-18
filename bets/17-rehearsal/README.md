# A rehearsal for bet 3, ready for the GLM rig
Bet 3 of the goal asks whether a swarm with Tacit gets more balances right than the same swarm without it, as the work grows. Before it is run, a rehearsal has to show that neither side gets nearly everything or nearly nothing right. This is that rehearsal. **It has not been run, and it does not count.**

    BASE_URL=http://HOST:PORT/v1 MODEL=glm-5.3 ./bets/17-rehearsal/run.sh

**What it runs:** companies with 3, 5, 10 and 20 hidden rules, two of each, and five swarms on each company with the same workers and the same 36 runs:
- `plain`: without Tacit. A Python swarm with notes, where the best program is kept (`16-plain`). A worker has one turn.
- `plain-code`: the same, and a worker has up to three turns. In a turn it can have its own Python run on the past months and their right balances, and see what it prints. Every turn is one of the 36 runs.
- `tacit-one`: the Tacit program of `11-whole`. A worker names the one amount it believes in.
- `tacit-many`: the Tacit program of `14-tangled`. A worker names many candidate amounts.
- `tacit-seen`: added 2026-12-18. The same as `tacit-many`, but before any worker is asked, Tacit names the amounts that the pennies show (`amounts_seen`, `21-amounts-seen`) and proves what it can. That spends no run. Workers are told which amounts are named already, and name the ones Tacit cannot see.

No side is told how many rules there are. At the end it prints two tables for each company and side: balances right on 20 new months, of 120, and how much of the wrong money is put right there, in percent. The second is only reported. With 20 rules a wrong balance has 6 rules behind it (`19-crowd`), so hardly any balance is right to the penny on either side, and the money still shows who is nearer.

**The other way to run it:** `SPARSE=3 BASE_URL=... MODEL=... ./bets/17-rehearsal/run.sh`. Then every hidden rule is in force for 3 of the 12 customers only (`20-sparse`), and 20 rules have 2 rules behind a wrong balance where they have 6 now. Every side is told in one sentence that a rule may be for some customers only, and the Tacit programs know the fact `customer`. The results go to their own folder, so both ways can be run. Which of the two bet 3 should use is Alex's to decide.

What the workers were shown is copied into the results folder (`pages`).

**What we know before it runs** (Haiku 5.5 at low effort, on this machine)
- 3 rules: `tacit-one` got 60 and 100 of 120 on two companies. `plain` got 39 on the first of them, which is where it started. `plain-code` has never run with a model.
- 20 rules: `tacit-many` got 1 rule of 20 and 8 of 120 balances. `tacit-one` got none.
- With about 40 rules Tacit found nothing even when it was given every right amount, so 40 is left out here.

- **With no model at all** the Tacit of `tacit-seen` gets 42% to 47% of balances right on companies with 20 rules, each for 3 of 12 customers, where 23% to 26% are right at the start (`23-each-place`). With rules for all customers it gets about 3% to 8%.

**What it cannot show:** whether Tacit wins. Two companies of each size are too few, the rules are used-up ones, and all three Tacit programs were written by hand.

**Tried out on this machine** with a script in the place of the model: every side runs to the end and the table is printed. With `tacit-seen` added, the same again on one company with 5 rules for some customers: there Tacit held 4 of the 5 rules before the first worker was asked.

## Changed on 2026-12-18, before any run with a model
- **`tacit-seen` takes a worker's amount only once it shows in the pennies** (`25-not-drowned`). Before, it read every worker's candidate together with Tacit's own. With no model, on six companies with a list such as a swarm leaves behind (16 right amounts among 176 wrong ones), reading all of it got fewer balances right than taking what shows: 40 against 65 of 720 with rules for all customers, 291 against 329 with rules for some.
- **A sixth column, `tacit-alone`:** the program `seen` with no worker asked. No model. It shows how much the workers bring on top of what Tacit reads from the pennies by itself.
- **`SIDES`** picks which sides run, for a server with less room. Sides not asked for show as `-`.

**A small rehearsal for a server with a ceiling** (12 swarms, at most 432 questions; the first command matters most):

    BASE_URL=http://HOST:PORT/v1 MODEL=glm-5.3 SPARSE=3 SIZES=20 SIDES="plain code seen" ./bets/17-rehearsal/run.sh
    BASE_URL=http://HOST:PORT/v1 MODEL=glm-5.3 SIZES=20 SIDES="plain code seen" ./bets/17-rehearsal/run.sh

Tried out with a script in the place of the model (`SPARSE=3`, 5 rules, companies 9 and 91): the three sides and `tacit-alone` run to the end and both tables are printed.

**A slow server must not favour one side** (found by trying it out, 2026-12-18). A swarm with Tacit had 60 minutes. When they ran out, it skipped its last questions, went on without them, and still gave a result. The side without Tacit has no clock. Now a swarm that runs out of time is no result (`NOT DONE`), and running the command again takes up the answers it has. The limit is 600 minutes, so that it should not cut in (`MINUTES`). A question that gets no answer was already no result on both sides, and the server is tried again for up to four hours first.

**Two runs at the same time must not write over each other** (found the same morning). A company's books lay in one temporary folder named by its number alone. A company with rules for some customers and the one with rules for all have the same number, so the two commands above, run at the same time, wrote over each other's books. One such run stopped with an error; another could have gone on with the wrong books. Now the folder's name says which kind of company it is, and every file is written whole, so nobody reads half of one. Tried: both commands at the same time give the same numbers as one after the other.

## After the first answers from the rig (2026-12-18, 10:30)
The rig ran the old script of bet 6 (`bets/06-race/run.sh`) on GLM-5.3, not this one. Its result is void by its own rule. It shows what the server is like:
- An answer is long: 14,000 tokens at the middle on one side, 26,000 on the other, and two to four minutes.
- 8% and 17% of the answers thought until the 64,000 tokens were used up, and said nothing.
- Connections broke off under load. Trying again got the answers.

**So the rehearsal starts smaller:** one company, the stronger side without Tacit and the Tacit program, at most 72 questions.

    BASE_URL=http://HOST:PORT/v1 MODEL=zai-org/GLM-5.3 SPARSE=3 SIZES=20 DRAWS=21 SIDES="code seen" AT_ONCE=2 ./bets/17-rehearsal/run.sh

The second company is `DRAWS="21 22"` with the same command: what is done is not run twice.

**Changed for it:**
- **`tacit-seen` reads twice** (`26-shown-then-all`): what shows first, then everything that workers named. With a made list it got 380 of 720 balances right, where only what shows got 337 and Tacit alone 311.
- **A third table: answers with nothing said**, for each side. If one side loses many more runs to the limit, the limit decides and not the side. In bet 6 a run was void when more than 1 in 10 answers on either side were cut off. Whether that holds for bet 3 is for Alex to say.

**An account of each swarm with Tacit** (`rig account OUT`, written next to the results as `account-….txt`): what it did step by step, how many wrong balances were put right after each proof, the last step that proved anything new, and what was left with no condition or refused by the proof. It is made from the swarm's own log and nothing else, so it holds no hidden rule and no new month. It is for people to read, and it is what a main agent will be shown when it is to improve the program (bet 4). On the recorded Haiku swarm of `14-tangled/try-2` it says in one line what took a morning to find: "The last step that proved something new was step 3 of 45."

**When the server ends answers at a time limit of its own.** The rig's server ends an answer after 600 seconds. In the first rehearsal 30 tries ran into that, and each was asked again, up to four times, with the same end. Now an answer that is cut off twice at nearly the same second, five minutes or more in, counts as an answer that said nothing, like one that used all its tokens. It is in the table of answers with nothing said. Both sides ask through the same code, so it is the same for both.

## The first rehearsal on the rig, 18 December 2026 (`out-sparse3`), and two looks at it
It ran from an older commit, so with the program before "reading twice". GLM-5.3, effort high, at most 64,000 tokens. Balances right on new months, of 120:

| Company | At the start | Without Tacit, one turn | Without Tacit, with code | Tacit with workers | Tacit, no worker asked |
|---|---|---|---|---|---|
| 21 | 26 | 28 | 19 | 55 | 41 |
| 22 | 24 | 25 | 25 | 44 | 40 |

**It is not a fair reading.** On every side most answers used all their tokens and said nothing: with Tacit 46 of the 48 questions about amounts. `bets/28-effort-look` is there to find a setting at which workers answer.

**Two looks at it, with no model (`look-after-rehearsal-1.txt`).** A swarm with Tacit gives the same lines for the same answers. So the rig's answers can be played again through another program, for nothing. The questions would not have been quite the same, so it is a sign only.

| Program, with the answers that the rig's workers gave | Company 21 | Company 22 |
|---|---|---|
| The program the rig ran (the check: it gives what the rig got) | 55 | 44 |
| The same, with 8 more readings at the end | 55 | 44 |
| Reading twice, the program as it is now | 50 | **80** |

- In company 22 two workers did answer about amounts, and named 35. The old program took only those that show in the pennies by themselves. Reading twice reads all of them on top of what is held, and holds 10 of 20 rules whole where the old one held 3. One of its lines has an amount that Tacit cannot see by itself, and a worker named: `balance -= 4% of max(balance - 5000, 0)`.
- In company 21 no worker answered about amounts, and the two programs differ by 5 the other way.
- More readings at the end change nothing.
- The other look: with the facts that the rig's workers named given from the start, Tacit's own reading gets 55 and 62. With none of them it gets 43 and 40. More facts are not always better (63 with two answers, 55 with six, 62 with all twelve in company 22).

## The second rehearsal: one command (`second.sh`)
    BASE_URL=http://HOST:PORT/v1 MODEL=zai-org/GLM-5.3 ./bets/17-rehearsal/second.sh

1. **The look at effort** ([`bets/28-effort-look`](../28-effort-look/README.md)): 12 questions, about 15 minutes. It names the highest effort at which every answer on both sides says something with at most half of the tokens.
2. **The rehearsal** at that effort, on two new companies (23 and 24), 20 hidden rules, each for 3 of 12 customers: with Tacit, without Tacit in one turn, without Tacit with code. Results go to `out-2`, with `what-ran.txt` (the commit and how the model was asked).

If no effort is usable, nothing more is started. `EFFORT=low` (or another) leaves the look out and runs the rehearsal at that effort. `ONLY=look` stops after the look.

**Why the time limit and the token limit are one wall.** In the first rehearsal a worker's answer came at about 110 tokens a second. So 64,000 tokens take about 580 seconds, and the rig's server ends an answer at 600. An answer that thinks to the end is lost either way, and asking again cannot help. Only a shorter answer can.
