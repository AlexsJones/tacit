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
