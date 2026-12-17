# Bet 6, rehearsal (does not count)

Does a swarm do better when its workers leave Tacit behind than when they leave notes in English? Settings: `{"seed":"rehearsal","model":"zai-org/GLM-5.3","max_tokens":"24000","extra":null}`

| Company | Balances right before | With Tacit | With notes | Rules found, Tacit | Notes | Runs, Tacit | Notes | Tokens, Tacit | Notes |
|---|---|---|---|---|---|---|---|---|---|
| 1 | 8 of 120 | **60** | **8** | 3 of 5 | 0 of 5 | 48 | 51 | 1099573 | 1201213 |
| 2 | 39 of 120 | **62** | **39** | 2 of 5 | 0 of 5 | 48 | 51 | 1115212 | 1195642 |
| **All** | 47 of 240 | **122** | **47** | 5 of 10 | 0 of 10 | 96 | 102 | 2214785 | 2396855 |

Right before, and spoiled on new months: 0 with Tacit, 0 with notes. Answers that were cut off: 83 of 96 and 93 of 102. Notes ended with no rules in company 1, 2.

## VOID: too many answers were cut off

Set beforehand: a run is void if more than 1 in 10 answers on either side is cut off. It says nothing about which side is better, and nothing about the number of rules.

## Company 1

| Rule nobody told them | Tacit | Notes |
|---|---|---|
| £3.25 is taken off for every payment. (2.38) | found | - |
| £8 is added to every invoice dated on the 1st or the 15th of a month. (3.43) | found | - |
| £10 is added to every invoice that is not in GBP and is under £200 in pounds. (2.32) | - | - |
| If any invoice of a customer is of the same kind as the one before it (their last one on an earlier day), £20 is taken off their balance, once. (3.34) | - | - |
| An invoice of kind 10 gets 5% off its amount in pounds. (1.2) | found | - |

What tacit had at the end, after 4 generations:
```tacit
rule trade_discount at invoice: when kind == 10 left -= 5% of full
rule bank_charge at invoice: left -= 3.25 * count(payments)
rule small_foreign_fee at invoice: when currency != "GBP" and amount < 50 left += 10
rule billing_day_fee at invoice: when day(date) == 1 or day(date) == 15 left += 8
```

What notes had at the end, after 4 generations:
```tacit

```

## Company 2

| Rule nobody told them | Tacit | Notes |
|---|---|---|
| If a customer has any invoice dated in February, 2% of their balance is taken off it. (3.15) | - | - |
| An invoice dated on the last day of a month has 0.75% of its amount in pounds added. (1.11) | found | - |
| A payment of less than £10 is ignored. (4.23) | - | - |
| If a customer has exactly two invoices that are not fully paid, £25 is taken off their balance. (3.30) | found | - |
| If a customer has paid nothing at all, and their first invoice is dated more than 60 days before the month end, 3% of their balance is added to it. (3.12) | - | - |

What tacit had at the end, after 4 generations:
```tacit
rule month_end_fee at invoice: when date == last_of_month(date) left += 0.75% of full
rule open_pair_credit at customer: when count(mine.left where mine.left > 0) == 2 balance -= 25
```

What notes had at the end, after 4 generations:
```tacit

```

