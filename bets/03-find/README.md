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
