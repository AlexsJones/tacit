# Bet 3: can an agent find a rule nobody told it?
Set before the run: five rules, drawn by chance in bet 2's order, two of which need a customer's other invoices. One agent for each rule sees only past months and has 12 tries to leave one line of Tacit. Then 4 fresh agents with the line and 4 without it do 60 new months. **Pass:** for 4 of 5 rules, those with the line get 80% of the affected balances right, and those without it under 20%. 30 minutes of model time.

## First try: failed, 2 of 5 (11 minutes 42 seconds)
| The rule nobody told them | Found? | Tries | New months, with the line | Without |
|---|---|---|---|---|
| £7.50 on every invoice | **exactly** | 4 | 100% | 0% |
| £3.25 off for every payment | **exactly** | 6 | 100% | 0% |
| £15 on every invoice of kind 20 | **exactly** | 1 | 73% | 0% |
| £100 off if every unpaid invoice has had a payment | **exactly** | 9 | 67% | 0% |
| 3% on the balance if nothing was ever paid and the first invoice is over 60 days old | no | 12 | 5% | 0% |

### What we learnt
- **Finding worked.** Four of five agents found the exact rule from past months, right on all of them. One of these needs a customer's other invoices, the kind no agent could write in the first two tries of bet 2.
- **The handover failed.** Fresh agents had to copy the line into a program that they typed out again. With correct lines in hand, one left its line out, one changed what it said, and one put it in the wrong place. That alone cost two rules.
- **Why the fifth was not found:** it got as far as "this customer has never paid anything", and then added guesses about kinds of invoice, and in the end a customer's name. It stayed at the invoice, and the rule is about the customer.

### What it does not show
Anything about several rules at once, or about agents building on each other's lines. The past months are tidy and made up: one rule at a time, and the right balances are always known.

## The one change for the second try
**Tacit adds the line itself, and no agent types it out again.** A fresh agent gets a program that already has the line in it, and gives only lines to add, if any. The finders are left exactly as they were.
This makes the language carry what was learnt, and not the agent. It also makes the fresh agents' part smaller: they can still spoil a result by adding something wrong, but they can no longer lose the line.

**New rules:** the next ones in the drawn order, 3.24, 3.11, 4.30, 4.23, 4.18. Rule 3.29 came first, and changes only 6 to 11 of 360 balances. Fewer than 15 means the next of its kind takes its place, as settled before drawing (`../02-write/chosen.md`). Rule 1.40 comes before 4.23 and is left out: it depends on the exchange rate at the month end, which the finder is not shown, so nobody could find it.

## Second try: failed, 1 of 5 (12 minutes 56 seconds). Stopped here
| The rule nobody told them | Found? | Tries | New months, with the line | The line alone, untouched |
|---|---|---|---|---|
| £12 on every invoice of kind 10 not in GBP | **exactly** | 3 | 80% | 100% |
| £40 off if there is a kind 10 and a kind 50 | **exactly** | 2 | 41% | 100% |
| 0.5% of the largest invoice off, if over £3,000 | nearly: every invoice over £3,000 | 12 | 37% | 63% |
| A payment under £10 is ignored | no | 12 | 0% | 0% |
| 15% off kind 50 dated on the last day of a month | no | 12 | 0% | 0% |

Without a line: 0% for all five. The last column is hindsight, worked out afterwards with no model, and **does not count**. The same sum for the first try gives 4 of 5.

### Why it failed
1. **The change did not mend the handover. It moved the problem.** No line was lost any more. But 7 of the 12 fresh agents that were given a line added one of their own, with nothing to support it, such as "leave out every invoice of kind 10". Part of the fault is our wording, which asked them whether anything had to be added. Nothing in Tacit asked for proof before it took a line in.
2. **Finding is not reliable enough.** Over both tries 6 of 10 rules were found exactly. Agents that missed had settled on one idea: the "last day of the month" agent saw that it was about kind 50, never looked at the dates, and spent its last six tries on nearly the same line. The "under £10" agent never looked at the size of the payments.

Even with a perfect handover the second try would have had 2 of 5, so the finding alone would have failed it.

### What it does not show
Whether the model or the way we show the evidence is the limit. One small local model, one agent for each rule.

`judged-1.txt` was made by the rig of commit 8440956, when fresh agents still typed out whole programs. Later rigs read their answers as lines, and cannot judge that run again.

# Bet 3 again, under the new goal: proof first, and DeepSeek V4
## A check that does not count: was the model the limit?
DeepSeek V4 Pro got the four rules that the local model had missed, with the same brief and 12 tries. **It missed all four too** (`check/`, 2 minutes, $0.18). Twice it was right and Tacit was in its way: a rule about an invoice could not see the customer's other invoices (9 of 12 tries refused), and a right rule was a penny out on three balances, so it was given up.

**Changed in Tacit:** `mine` at every waypoint, with everything worked out; `money` is always kept to the penny; functions work on each of several values; and a line is taken in only if it puts something right on past months and spoils nothing (`tacit learn`).

**Rehearsal on the same four rules** (`rehearsal/`, does not count): two found exactly, two in part with nothing spoiled.

## The bet, set before the run
Five new rules, the next in the drawn order: 3.15, 3.34, 3.25, 1.11, 4.16. The same test and the same pass mark: for 4 of 5, 80% of affected balances right with the line, and under 20% without. Fresh agents may still propose lines of their own, and each is measured on past months first. 30 minutes of model time.

## First try: failed, 3 of 5 (75 seconds, $0.24)
| The rule nobody told them | Found? | Tries | New months, with the line | Without |
|---|---|---|---|---|
| £20 off kind 10 dated in a year that divides by 5 | **exactly**, for the years it could see | 5 | 100% | 0% |
| 0.75% added to invoices dated on the last day of a month | **exactly** | 4 | 100% | 0% |
| £8 on every invoice in USD | **exactly** | 6 | 100% | 0% |
| 2% off the balance if any invoice is dated in February | no | 12 | 0% | 0% |
| £20 off if an invoice is of the same kind as the one before it | no | 12 | 0% | 0% |

### What we learnt
- **The handover is mended.** Every line that was found did its full work for fresh agents: 100% of the affected balances, and nothing else spoiled. Fresh agents proposed 8 lines of their own, and Tacit refused all 8: two could not be read, and six put nothing right.
- **What is left is finding.** Both misses are rules about a customer. For the February rule the agent saw at once that it was 2% of the balance, and then guessed twelve conditions, about kinds, payments and this month, and never looked at which month the invoices were from. It wrote only 100 to 450 tokens a try.

### What it does not show
Whether more thought would have found them. DeepSeek's own thinking mode was off, to keep the first check a fair comparison with the local model.

## The one change for the second try
**The finders think before they answer** (DeepSeek's thinking mode). Tacit, the brief, the number of tries and the fresh agents stay as they are. Five new rules.

**Rehearsal of the change on four old rules** (`rehearsal-think/`, does not count): 3.24 and 4.23, which had beaten both models in every try before, were each found exactly at the first try.

**The five rules of the second try:** 3.10, 3.30, 2.32, 3.43 and 2.25, in the drawn order. Left out on the way, before any run: 2.33 (changes only 8 to 13 balances, fewer than 15), 2.27 (depends on exchange rates the finder is not shown), and 2.10 ("customers A to M", and every customer in these books is A to L, so it would only be "1% off everything").

## Second try: PASSED, 4 of 5 (20 minutes 49 seconds, $0.48)
| The rule nobody told them | Found? | Tries | New months, with the line | Without |
|---|---|---|---|---|
| £25 off if exactly two invoices are not fully paid | **exactly** | 1 | 100% | 0% |
| £8 on invoices dated on the 1st or the 15th | **exactly** | 1 | 100% | 0% |
| £10 on foreign invoices under £200 | **exactly** | 2 | 100% | 0% |
| 0.5% off if paid in full before the 15th of the next month | **exactly** | 7 | 100% | 0% |
| £30 off if two invoices are dated on the same day | no, out of time after 5 tries | 5 | 0% | 0% |

Fresh agents proposed 8 lines of their own, and Tacit refused all 8.

### What we learnt
- **Agents can find out something nobody told them, leave it behind as one line of Tacit, and the next agents do better because of it.** With one rule at a time.
- Thought was the missing piece for finding, once Tacit no longer stood in the way.
- **A trap in Tacit helped to lose the fifth.** The agent wrote `owed[customer] -= 30` at the customer waypoint in four of its five tries. The program then writes `balance` over it, so the line did nothing and the agent was told it put nothing right, whatever its condition was. By the fifth try it was looking at equal dates, which is the rule.

### What it does not show
- Several rules at once, or several generations. Nor that this beats plain notes.
- The fresh agents' part is small now: Tacit carries the line, and they can only add to it. That is what the language is for, but it means this is a test of the line and of the gate, and less of the fresh agents.
- It took four rounds of five rules (2, 1, 3 and 4 found to work), with changes to Tacit in between. Over all four, agents found 13 of 20 exactly. The books are made up and tidy.

## Rehearsal with the cheaper Flash model (not counted)
Same five rules as the passed try, but with bet 4's Tacit (`FORM=3`), where `owed[customer] -= 30` at the customer waypoint counts. Flash found **5 of 5** exactly on the past months, in 312 seconds and for $0.12, against 4 of 5 in 1,244 seconds and $0.48 for the bigger model. Both the model and Tacit were different, and the rules had been used before, so this does not show that Flash is better. It does show that it is good enough to use for bet 5. 3 of its 14 answers were cut off at 24,000 tokens.
