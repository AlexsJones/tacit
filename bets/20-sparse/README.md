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

## The mark was missed at 37 rules: 5.7 whole where 12 were wanted (commit dab0f20, `look.txt`)
Three companies of each size, right amounts given, no model, about 10 minutes, $0. Proven lines only / with helping lines.

| | Whole on average | Balances right on new months, of 360 | At the start |
|---|---|---|---|
| 20 rules, each for 3 of 12 customers | 6.0 / 8.3 of 20 | 164 / 186 (52%) | 82 (23%) |
| 20 rules as before (`12-many`, other companies) | 9.2 / 10.2 of 20 | 18% | under 1% |
| 37 rules, each for 3 of 12 customers | 5.7 / 5.3 of 37 | 53 / 55 (15%) | 25 (7%) |
| 37 rules as before | 0 of 37 | about 0 | 0 |

**What we learnt**
- **With the switch, 20 rules sit in a range where two sides can be told apart.** The start has a quarter of the balances right and Tacit, given the amounts, has half. Before, both numbers were near nothing.
- **At 37 rules Tacit finds something where it found nothing, and it is still little:** about 6 of 37 rules and 15% of the balances, from 7%. The mark of 12 rules and a quarter of the balances was missed.
- Why 37 is still hard, most likely: a rule for 3 customers has a quarter of the examples it had. In 60 past months a rare rule shows in 4 places or fewer, and Tacit wants 4 to give a condition at all. Its condition is also longer now, because the customers are part of it. More past months would be the test of that, and it is not run.
- No line with a wrong amount was held in any of the six companies.

**What it does not show:** a swarm, a model, or Tacit against no Tacit. The amounts were given. A worker would have to think of the customer by itself, and no worker has been asked.

## A second look, set down before it was run: is it the number of examples?
At 37 rules the mark was missed, and the guess was that a rule for 3 customers has too few examples in 60 past months. **One change:** a second switch, off unless asked for (`CUSTOMERS=12`), puts all 12 customers into every month's books where 6 were. A rule then has twice the examples, and the tangle is the same (3.1 rules behind a wrong balance).
- Three companies with 37 rules (`SPARSE=3 CUSTOMERS=12 TOGETHER=yes DRAW=91 rig many 37 3`), right amounts given, no model.
- **The same mark: at least 12 rules whole on average and at least a quarter of the balances right on new months**, in the better of the two ways.
- Limit: 30 minutes.
