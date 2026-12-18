# Small bet: can Tacit name the candidate amounts itself, from the pennies?
In every swarm so far the workers named the amounts, about ten candidates for every right one, and Tacit could not sort them (`15-sorting`, failed twice). But where one rule alone is behind a wrong balance, the pennies left over **are** that rule's amount. Nothing has to be guessed there.

**The word, set down before it was built:** `amounts_seen(HELD, PLACES, BASES, N)`. (PLACES was added while building, so that the core does not have this one program's waypoints written into it: a place is where an amount can go, such as `at invoice: left`.) BASES is a list of things an amount can be a share of, such as `left`, `full`, `paid`, `balance`. They are written in Tacit, so a program or a worker can add to them. The word gives up to N lines with no condition, such as `rule a3 at invoice: left += 2% of full`. It names
- a flat amount, when the same pennies are left over in 3 balances or more, and
- a share of a base in steps of 0.25%, when it is the whole leftover in 3 balances or more.

An amount is left out if another one explains every balance it explains. Most balances first. With held lines, it works on what they leave over. Then workers can spend their turns on what only they can do: think of the conditions.

**The test. No model.** Six new companies with 20 rules, each rule for 3 of 12 customers (`SPARSE=3 DRAW=10`), and the 318 facts with `customer`, as in `20-sparse`.
- **Naming: with nothing held and the four bases above, on average at least 10 of the 20 rules have their amount among at most 40 named.** Haiku workers had 9 of 20 among 81 after four answers, and 16 among 192 after 36, on a company with 20 tangled rules.
- **The whole way: Tacit names the amounts, finds the conditions and proves, in rounds, and on average at least 37% of the balances are right on new months.** The start is about 23%, and with the right amounts given it was 52%, so this is half of that way.
- Reported: the same on companies as before (20 tangled rules), where it should find little, because hardly any balance there has one rule behind it. And lines held with a wrong amount.
- Practice on `DRAW=91` and `DRAW=9`, not counted. Limit: 30 minutes for the counted run.

**What a pass would not show:** anything about a model or about Tacit against no Tacit. Four of our 37 rules have amounts that these four bases cannot say, such as 4% of what the balance is above 5000. For those a worker has to name the base.

**Practice, not counted** (three companies, 20 rules; balances right on new months of 360, proven only / with helping lines)

| | Rules with their amount named, among how many | Balances right | At the start |
|---|---|---|---|
| Rules for 3 of 12 customers (`DRAW=91`), named from 3 balances on: **frozen** | 9.7 of 20, among 15 | 159 / 175 | 82 |
| the same, named from 2 balances on | 10.3 of 20, among 20 | 164 / 168 | 82 |
| the same companies with the right amounts given (`20-sparse`) | | 189 / 183 | 82 |
| Tangled as before (`DRAW=9`) | 1.0 of 20, among 3 | 24 / 20 | 4 |

Naming from 2 balances on is no better in the end, so the word stays as it was set down. The naming mark may be missed narrowly: practice gave 9.7 where 10 are needed.
