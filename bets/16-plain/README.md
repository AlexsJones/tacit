# The side without Tacit, for bet 3
Bet 3 of the goal compares a swarm run by a Tacit program with "the same main agent, sub-agents and budget" that "has none of it, and may use notes, code and the same past months as it likes". This is that other side. It is groundwork: nothing here is a result.

**What it is** (`rig plain N DRAW OUT`, the same company as `rig tangled N DRAW OUT`)
- The same workers and the same number of runs, four at a time.
- The program is Python (`start.py` does what `06-race/start.tacit` does). A worker gets the best program so far, how many past balances it gets right, the notes of the workers before, and wrong balances shown as on the Tacit side. It gives a note and a complete program (`PLAIN.md`).
- Each program is run on the 60 past months in a box with no network. The one with the most balances right is kept. The final program is judged on 20 new months.

**What it has none of:** no rules as single lines, no proof of each line, no words of Tacit (`clues`, `where_it_happened`, `conditions`), and nothing that puts the findings of two workers together. That is done by the next worker, from the notes.

**A stronger form of it** (`TURNS=3 PAGE=16-plain/PLAIN-CODE.md rig plain N DRAW OUT`): a worker has up to three turns, and in a turn it can have its own Python run once on the past months and their right balances, in the same kind of box, and see what it prints. Every turn is one of the swarm's runs, so the budget is the same. It was tried with a script in the place of the model and has never run with a model.

**Not decided, and Alex's to decide:** whether this is the right "no Tacit". A harness that measured each worker's rule by itself and added up those that help would be stronger, and it would be Tacit's own idea written in Python.

## A look: Tacit against no Tacit on two small companies (set down before it was run)
`rig plain-whole 16-plain/look-1`: companies 1 and 3 of bet 1's second try, three hidden rules each, where the Tacit swarm of `11-whole` got 60 and 100 of 120 balances right on new months (39 and 52 at the start). The same workers (Haiku 5.5, low effort) and the same 36 runs for each company.

**It is a look and no bet, and there is no pass mark.** Tacit's search for conditions was first tried on these very rules, so it leans Tacit's way. It is one swarm for each side on each company. There is money for one company for sure ($0.13 left under the $10 limit), so company 1 runs first.

### What came out (commit af85da0, `look-1-company-1.txt`)
| Company 1, three hidden rules. The same workers (Haiku 5.5, low) and 36 runs | Balances right on new months, of 120 | Past balances right, of 360 |
|---|---|---|
| Starting program | 39 | 178 |
| Without Tacit: Python swarm, notes, the best program is kept (`look-1`) | **39** | 178 |
| With Tacit: the swarm of `11-whole` | **60** | not noted |

36 runs, 36 programs ran, 81 thousand tokens, $0.10. Company 3 was not run: $0.04 was left under the $10 limit.

**What we learnt**
- **The side without Tacit gained nothing.** Its workers named real amounts (a flat 150.00, 0.25% of an invoice), and could not pin down when they happen. Every changed program got fewer past balances right than the starting one (70, 112, 137 or 173 against 178), because a wrong condition spoils balances that were right. So the starting program was kept, and from the fourth round on most notes say "no change made, nothing verified".
- That is the step Tacit takes over: a worker names an amount and facts, and Tacit works out the condition and proves it.

**What it does not show**
- It is one company and one swarm on each side.
- It leans Tacit's way twice. Tacit's search for conditions was first tried on these rules. And this side gives a worker one turn and no way to run code. The goal lets the side without Tacit use "code as it likes": workers who can run their own Python on the past months between turns would be stronger. That is not built.
- Nothing about 20 rules, where the Tacit swarm itself gets about one rule.
