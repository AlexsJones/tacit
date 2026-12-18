# Small bet: read what shows first, then everything
**Why.** `25-not-drowned` left a choice with two bad sides. Read all of a swarm's candidates together, and the wrong ones can hide the right ones (291 balances right against 316 for Tacit alone, with rules for some customers). Take only what shows in the pennies, and a worker's flat sum or plain share is never read, though 33 of the 37 amounts in this world are of those kinds. The page for the workers of the program `seen` still promises that all candidates are read. Today the program does not keep that promise.

**The one change, set down before it was built.** Each round Tacit reads twice. First its own amounts and the candidates that show, as now, and holds what is proven. Then everything, its own amounts and all the candidates, with those lines held, and holds what is proven on top. So nothing that a worker names is thrown away, and the reading of what shows cannot be hidden by the rest.

**The test. No model.** Six new companies (`DRAW=16`), 20 rules, each for 3 of 12 customers. For each, a list such as a swarm leaves behind, as in `25-not-drowned`: 16 of its 20 right amounts and 176 wrong ones from what real workers named. Proven lines only, as the program `seen` holds them.
- **Pass: reading twice gets at least as many balances right on new months as taking only what shows, and at least as many as reading all together, in total over the six companies.**
- Reported: Tacit alone, whole rules, held lines with a wrong amount, the same with rules for all customers, minutes.
- Practice, not counted: `DRAW=9`, three companies. Limit: one hour with the building.

**If it passes,** the program `seen` reads twice, and its page tells the truth again. **If it fails,** the program stays as it is, and the page is changed to say that sums and plain shares are not taken from workers.

**What a pass would not show:** how it goes with a real swarm's list. The rehearsal on the GLM rig records what its workers name, and those lists can be read here each way, with no model.

## Practice (not counted, `practice.txt`): three companies, `DRAW=9`
| | Whole rules, of 60 | Balances right on new months, of 360 (98 at the start) |
|---|---|---|
| Only what shows | 26 | 177 |
| All together | 19 | 160 |
| Reading twice | 25 | 191 |

Nothing was changed after practice. Reading twice takes about twice as long: 12 minutes for a company here, where the others took 8.

## PASSED at the first try (commit de8fd44, `result-1.txt`)
Six new companies (`DRAW=16`), 20 rules, each for 3 of 12 customers, a list of 16 right and 176 wrong amounts each. No model, $0. Proven lines only.

| How the list is taken in | Whole rules, of 120 | Balances right on new months, of 720 (178 at the start) |
|---|---|---|
| Tacit alone: not at all | 29 | 311 |
| Only what shows | 40 | 337 |
| All together | 27 | 296 |
| **Reading twice: what shows first, then everything** | **47** | **380** |

**Pass mark: at least as many balances right as only what shows (337) and as all together (296). It got 380.**

By company, reading twice against only what shows: 65, 78, 63, 53, 72, 49 against 41, 61, 67, 55, 63, 50. Far better in three, a little worse in three.

**Reported, rules for all customers** (7 of 720 right at the start): only what shows 35, all together 35, reading twice 36. No difference there, and all three stay near nothing.

**What we learnt**
- **With rules for some customers, a swarm's list now adds to what Tacit gets alone: 380 against 311 of 720, or 53% against 43%.** Until today no way of taking the list in was clearly ahead of Tacit alone. So there is room for workers on the Tacit side, if their lists are about as good as the made one.
- The order matters. The same candidates read all at once get fewer balances right than Tacit alone (296 against 311).
- It costs time: 12 to 15 minutes of reading for a company on this machine, where the other ways took 8.

**What it does not show**
- What a real swarm's list does. This list is made: 16 of the 20 right amounts are in it. Whether GLM workers name that many is what the rehearsal will show.
- Anything about Tacit against no Tacit.

**Done because of it:** the program `seen` of the rehearsal reads twice (`17-rehearsal/seen/swarm.tacit`). Its page for workers says that all candidates are read, and now that is true again.

## A look at time, for the rig (`time-look.txt`, practice company 9, no model)
A real swarm may name more candidates than the made list has. Reading twice, one company alone on this machine:

| Candidates | Balances right on new months, of 120 (38 at the start) | Time |
|---|---|---|
| 16 right and 60 wrong | 79 | 4 rounds, 172 s |
| 16 right and 241 wrong | 77 | 7 rounds, 387 s |

Four times as many wrong candidates cost about a quarter more time for a round, and two balances. So a long list from real workers should neither hold the rig up nor spoil the reading. The exact command for the rig was also tried here with a script in the place of the model, on its own company (20 rules for some customers, company 21): it runs to the end, and Tacit alone gets 41 of 120 there, where 26 are right at the start.
