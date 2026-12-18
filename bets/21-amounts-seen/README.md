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

## FAILED at the first try (commit 8a09958, `result-1.txt`): 8.7 rules named where 10 were needed
| Six new companies, 20 rules, no model, nobody gives the amounts | Rules with their amount named, among how many | Balances right on new months, of 720 | At the start |
|---|---|---|---|
| Rules for 3 of 12 customers (`DRAW=10`), proven lines only | 8.7 of 20, among 16 | 266 (36.9%) | 151 (21%) |
| the same, with helping lines | | 288 (40.0%) | 151 |
| Tangled as before (reported) | 1.7 of 20, among 3 | 59 / 60 (8%) | 4 (0.6%) |

About 8 minutes, $0. **The naming mark was missed.** The other mark was 37%, and I had not said in which of the two ways. With proven lines only it is 36.9%, so I do not count it as passed.

**What we learnt**
- **Tacit can name amounts from the pennies, and more than half of what it names is right** (Haiku workers: one in ten). With nobody giving it anything and no model, it takes companies with rules for single customers from 21% of balances right to 37% or 40%.
- **On tangled companies Tacit alone now does as well as any swarm did there.** 60 of 720 balances and 1.2 rules of 20 with no model. The Haiku swarm of `14-tangled` had 8 of 120 and one rule after 36 runs.
- It names too few. It sees a rule only where that rule is the whole leftover **in one place**. An invoice rule that hits two invoices of one customer is never seen, even when it is the only rule behind that balance. `3% of left` was missed that way.

## Second try, set down before the change was built
**The one change:** an amount is also seen where it is the whole leftover of a balance **in several places together**: the same flat sum on two or three invoices, or the same share of each of them. A flat sum must still be the whole leftover in one place at least once.

**The test:** six new companies (`DRAW=11`), everything else the same. The marks are unchanged, and this time the second one is said exactly:
- **Naming: on average at least 10 of the 20 rules have their amount among at most 40 named, with nothing held.**
- **The whole way: on average at least 37% of the balances right on new months, with proven lines only.**

If it fails, this bet has failed twice and stops.

**Practice for the second try, not counted** (the same three companies, `DRAW=91`)

| | Rules with their amount named, among how many | Balances right, of 360: proven / with helping lines |
|---|---|---|
| The first try's word | 9.7 of 20, among 15 | 159 / 175 |
| The change as first built: an amount may fit on any number of invoices, and a flat sum is named both for the customer and for each invoice | 13.0 of 20, among 20 | 132 / 130 |
| **Frozen:** at most three invoices together, and each flat sum named in one place only (for each invoice if twice or three times the sum is left in 2 balances or more, else for the customer) | 11.7 of 20, among 17 | 155 / 152 |

The first build named more right amounts and got fewer balances right. It named the same sum twice, such as `balance -= 40` and `left -= 40`. Those do the same in most balances, so the reading could not tell which had acted. **More amounts named is not more balances right:** with all 20 right amounts given, Tacit found the whole rule for 8.7 of them, so the conditions are what holds it back, not the amounts.

The second mark may be missed again. The first try lost 7 points between practice and the counted run, and practice here is 43%.

## PASSED at the second try (commit 2efb8f6, `result-2.txt`)
| Six new companies (`DRAW=11`), 20 rules, no model, nobody gives the amounts | Rules with their amount named, among how many | Balances right on new months, of 720 | At the start |
|---|---|---|---|
| Rules for 3 of 12 customers, proven lines only | **11.0 of 20, among 16** (needed: 10 among at most 40) | **306 (42.5%)** (needed: 37%) | 162 (22.5%) |
| the same, with helping lines | | 299 (41.5%) | 162 |
| Tangled as before (reported) | 2.2 of 20, among 4 | 25 / 23 (3%) | 7 (1%) |

About 8 minutes, $0. Whole rules found: 5.0 of 20 on average.

**Look afterwards, not counted** (`tangled-look.txt`): on the first try's six tangled companies the second try's word gets 41 of 720 balances right, where the first try's word had 59. So on tangled companies the change costs a little, and most of the gap between 59 and 25 is the companies.

**What we learnt**
- **Tacit can name the candidate amounts itself.** Two in three of the amounts it names are right. Haiku workers named one right amount in ten, and needed 36 runs to name 16 of 20.
- **With no model at all, Tacit takes these companies from 22.5% of balances right to 42.5% on new months.** Given the right amounts it reached 52% on practice companies, so little is lost by naming them itself.
- **It needs balances with one rule behind them.** Where rules are tangled (6 behind one wrong balance) it names 2 of 20.
- **Finding the conditions is what holds Tacit back now, not the amounts.** 11 of 20 amounts were named, and the whole rule was found for 5.
- The same amount must never be named in two places. Two amounts that do the same in most balances cannot be told apart, and fewer conditions are found.

**What it does not show**
- Anything about a model, or about Tacit against no Tacit. A worker without Tacit that may write code could work out the same sums.
- Anything beyond rules that add and take off pennies.
- Amounts that the bases cannot say (4 of our 37 rules) still need a worker to name the base.

**What follows:** the program for the Tacit side of bet 3 can call `amounts_seen` first. Then the workers' runs go to conditions and to bases Tacit cannot say. Nothing is changed in those programs yet.
