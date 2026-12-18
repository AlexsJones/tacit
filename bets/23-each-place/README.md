# Small bet: a sum that could belong in two places is tried in each
**Why.** Two new things passed their tests and do not work together yet (`22-how-many`). `amounts_seen` names the amounts from the pennies. Counting finds a condition from how many places took an amount. But with Tacit's own amounts, counting added nothing (303 of 720 balances against 311).

The reason: "£10 on every invoice that is not in GBP and under £200" mostly hits one invoice of a customer. So £10 is left over, and hardly ever £20. The pennies cannot say whether the £10 belongs to the customer or to one invoice. The word always chose the customer, and there no condition can be found.

**The one change, set down before it was built.** When the pennies cannot say where a flat sum belongs, `amounts_seen` puts it in the first of the places it was given. So a program can ask twice, with the places in each order. It reads each list on its own, because the same sum in two places at once cannot be told apart. All the lines go to the proof, and the proof decides.

**The test. No model.** Six new companies (`DRAW=13`), 20 rules, each for 3 of 12 customers. Nobody gives the amounts. On the same six companies: asking once, as before, and asking twice.
- **Pass: asking twice gets at least 36 more of the 720 balances right on new months (5 points), with proven lines only, and no fewer whole rules on average.**
- Reported: the same on tangled companies.
- Practice on `DRAW=91`, not counted. Limit: 30 minutes for the counted run.

**What a pass would not show:** anything about a model or about Tacit against no Tacit.

**Practice, not counted** (`practice.txt`: three companies, `DRAW=91`, nobody gives the amounts)

| | Rules with their amount named, among how many | Whole rules of 20 | Balances right on new months, of 360 |
|---|---|---|---|
| Asking once | 11.7 of 20, among 17 | 5.0 | 152 (42%) |
| Asking twice | 13.3 of 20, among 22 | 8.0 | 178 (49%) |

At the start: 82. With the right amounts given, the same companies reach 238. Asking twice takes about twice as long. Frozen as built: 87 tests pass, and the old recordings replay the same.
