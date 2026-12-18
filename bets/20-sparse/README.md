# A look: more rules without more tangle
`19-crowd` showed that in our companies more rules means more rules behind every balance: 6 with 20 rules, nearly 12 with 37. Real books are not like that. Most special terms are agreed with single customers.

**The switch** (`SPARSE=3` in the environment, off unless asked for): every hidden rule is in force for 3 of the 12 customers only. The rules themselves and the books are the same. No counted test has used it, and whether bet 3 should is Alex's to decide.

| Hidden rules | Rules behind one wrong balance, as before | With `SPARSE=3` | Balances wrong at the start, with `SPARSE=3` |
|---|---|---|---|
| 5 | 1.6 | 1.2 | 25% |
| 10 | 3.6 | 1.5 | 58% |
| 20 | 6.4 | 2.1 | 75% |
| 37 | 11.6 | 3.2 | 91% |

So 37 rules are then about as tangled as 10 are now (`crowd.txt`).

**The look, set down before it was run. No model.** Three companies with 20 rules and three with 37 (`DRAW=91`, a draw for looks only). Tacit gets the right amounts and the 318 facts, and one more fact: `customer`. Everything else as in `12-many`.
- **The mark: with 37 rules, at least 12 rules whole on average and at least a quarter of the balances right on new months**, in the better of the two ways. Without the switch Tacit found none of 37, and 10 of 20 with 18% of the balances.
- Limit: 30 minutes.

**What it cannot show:** that a swarm does it. Here the amounts are given, and workers would have to think of the customer by themselves. And nothing about Tacit against no Tacit.
