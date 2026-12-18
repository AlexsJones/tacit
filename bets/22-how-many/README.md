# Small bet: can Tacit find a condition when the pennies say how many places, but not which?
**Why.** A look came first (`look.txt`): three practice companies, 20 rules each for 3 of 12 customers, all right amounts given, no model. Of the 60 rules Tacit found 26 whole. Of the other 34:

| | Rules |
|---|---|
| Never read: fewer than 4 places marked | 17 |
| Held in pieces: lines with the right amount are held, but no single one is the rule | 16 |
| Read, and nothing held | 1 |

Nearly all of the 17 are flat sums on invoices, such as "£10 is added to every invoice under £200". A flat sum is the same on every invoice of a customer. So the pennies say that 2 of the customer's 5 invoices took it, and not which 2. The search for conditions only works from places, so it never starts.

**The one change, set down before it was built.** When Tacit reads the amounts together, it also keeps, for each balance, how many places took an amount where it cannot say which. The search for conditions then counts: a condition fits a balance when it picks exactly that many of its places. Everything else stays as it is: one line for one rule, three parts at most, and the proof decides.

**The test. No model.** Six new companies (`DRAW=12`), 20 rules, each for 3 of 12 customers, the right amounts given, so that only the search for conditions is tested. Both cores run on the same six companies: the one before the change (commit c172bfa) and the changed one.
- **Pass: with the change, at least 36 more of the 720 balances are right on new months (5 points), with proven lines only, and no fewer whole rules on average.**
- Reported: the same with Tacit naming the amounts itself (`SEEN=40`), and on tangled companies.
- Practice on `DRAW=91`, not counted. Limit: 30 minutes for the counted run.

**What a pass would not show:** anything about a model or about Tacit against no Tacit.
