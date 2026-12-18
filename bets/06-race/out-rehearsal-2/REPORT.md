# Bet 6, rehearsal (does not count)

Does a swarm do better when its workers leave Tacit behind than when they leave notes in English? Settings: `{"seed":"rehearsal","model":"zai-org/GLM-5.3","max_tokens":"64000","extra":"{\"chat_template_kwargs\": {\"reasoning_effort\": \"high\"}}"}`

| Company | Balances right before | With Tacit | With notes | Rules found, Tacit | Notes | Runs, Tacit | Notes | Tokens, Tacit | Notes |
|---|---|---|---|---|---|---|---|---|---|
| 1 | 8 of 120 | **78** | **52** | 4 of 5 | 3 of 5 | 45 | 49 | 1562838 | 1128066 |
| 2 | 39 of 120 | **120** | **120** | 4 of 5 | 5 of 5 | 21 | 49 | 484167 | 852228 |
| **All** | 47 of 240 | **198** | **172** | 8 of 10 | 8 of 10 | 66 | 98 | 2047005 | 1980294 |

Right before, and spoiled on new months: 1 with Tacit, 1 with notes. Answers that were cut off: 11 of 66 and 8 of 98.

## VOID: too many answers were cut off

Set beforehand: a run is void if more than 1 in 10 answers on either side is cut off. It says nothing about which side is better, and nothing about the number of rules.

## Company 1

| Rule nobody told them | Tacit | Notes |
|---|---|---|
| £3.25 is taken off for every payment. (2.38) | found | found |
| £8 is added to every invoice dated on the 1st or the 15th of a month. (3.43) | found | found |
| £10 is added to every invoice that is not in GBP and is under £200 in pounds. (2.32) | found | - |
| If any invoice of a customer is of the same kind as the one before it (their last one on an earlier day), £20 is taken off their balance, once. (3.34) | - | - |
| An invoice of kind 10 gets 5% off its amount in pounds. (1.2) | found | found |

What tacit had at the end, after 4 generations:
```tacit
rule bank_charge at invoice: left -= 3.25 * count(payments)
rule kind10_discount at invoice: when kind == 10 left -= 5% of full
rule small_foreign_fee at invoice: when full < 100 and currency != "GBP" left += 10
rule statement_credit at invoice: when day(date) in [1, 15] left += 8
rule kind50_fee at customer: when count(mine where mine.kind == 50) >= 2 balance -= 20
rule pair_fee at customer: when count(mine) == 2 and first(mine.kind) == last(mine.kind) and first(mine.kind) != 50 balance -= 20
```

What notes had at the end, after 4 generations:
```tacit
rule bank_fee at invoice: left -= count(payments) * 3.25
rule kind10_discount at invoice: when kind == 10 left -= 5% of full
rule small_foreign_fee at invoice: when currency != "GBP" and full < 100 and count(mine where mine.currency != "GBP") == 1 left += 10
rule dom_fee at invoice: when day(date) in [1, 15] and kind != 10 left += 8
rule loyalty_credit at customer: when count(mine where mine.kind == 20 and mine.left > 0) >= 2 or count(mine where mine.kind == 30 and mine.left > 0) >= 2 or count(mine where mine.kind == 50 and mine.left > 0) >= 2 balance -= 20
```

## Company 2

| Rule nobody told them | Tacit | Notes |
|---|---|---|
| If a customer has any invoice dated in February, 2% of their balance is taken off it. (3.15) | found | found |
| An invoice dated on the last day of a month has 0.75% of its amount in pounds added. (1.11) | found | found |
| A payment of less than £10 is ignored. (4.23) | - | found |
| If a customer has exactly two invoices that are not fully paid, £25 is taken off their balance. (3.30) | found | found |
| If a customer has paid nothing at all, and their first invoice is dated more than 60 days before the month end, 3% of their balance is added to it. (3.12) | found | found |

What tacit had at the end, after 2 generations:
```tacit
rule late_fee at customer: when sum(mine.paid) == 0 and month_end - min(mine.date) > 60 balance += 3% of balance
rule february_discount at customer: when any(month(mine.date) == 2) balance -= 2% of balance
rule bank_charges at invoice: left += sum(payments.amount where payments.amount < 2.00)
rule month_end_fee at invoice: when date == last_of_month(date) left += 0.75% of full
rule two_unpaid_credit at customer: when count(mine where mine.left > 0) == 2 balance -= 25.00
rule small_payment_charges at invoice: left += sum(payments.amount where payments.amount >= 2.00 and payments.amount < 10.00)
```

What notes had at the end, after 4 generations:
```tacit
rule late_fee at customer: when sum(mine.paid) == 0 and any(month_end - mine.date > 62)  balance += 3% of balance
rule february_discount at customer: when any(month(mine.date) == 2)  balance -= 2% of balance
rule credit at customer: when count(mine where mine.left > 0) == 2  balance -= 25.00
rule month_end_surcharge at invoice: when date == last_of_month(date)  left += 0.75% of full
rule bank_charges at invoice: left += sum(payments.amount where payments.amount < 10)
```

