# Bet 6, rehearsal (does not count)

Does a swarm do better when its workers leave Tacit behind than when they leave notes in English? Settings: `{"seed":"rehearsal","model":"deepseek-flash","max_tokens":"24000","extra":null}`

| Company | Balances right before | With Tacit | With notes | Rules found, Tacit | Notes | Runs, Tacit | Notes | Tokens, Tacit | Notes |
|---|---|---|---|---|---|---|---|---|---|
| 1 | 8 of 120 | **52** | **75** | 2 of 5 | 4 of 5 | 48 | 49 | 603167 | 536196 |
| **All** | 8 of 120 | **52** | **75** | 2 of 5 | 4 of 5 | 48 | 49 | 603167 | 536196 |

Right before, and spoiled on new months: 0 with Tacit, 0 with notes. Answers that were cut off before anything was said: 8 and 5.

## The number of rules is fine

Set beforehand: too easy is when both sides get at least 95% of all balances right, and too hard is when both put right under 10% of the wrong ones. Here it is 43% and 62% of all balances right, 7% before.

## Company 1

| Rule nobody told them | Tacit | Notes |
|---|---|---|
| £3.25 is taken off for every payment. (2.38) | found | found |
| £8 is added to every invoice dated on the 1st or the 15th of a month. (3.43) | - | found |
| £10 is added to every invoice that is not in GBP and is under £200 in pounds. (2.32) | - | found |
| If any invoice of a customer is of the same kind as the one before it (their last one on an earlier day), £20 is taken off their balance, once. (3.34) | - | - |
| An invoice of kind 10 gets 5% off its amount in pounds. (1.2) | found | found |

What tacit had at the end, after 4 generations:
```tacit
rule KIND_10_FIVE_PERCENT at invoice: when kind == 10 left -= 5% of full
rule PAYMENT_FEE at invoice: when count(payments) > 0 left -= 3.25 * count(payments)
rule SMALL_USD at invoice: when currency == "USD" and amount < 50 left += 10
rule FIRST_DAY_8 at invoice: when day(date) == 1 left += 8.00
rule MID_MONTH_8 at invoice: when day(date) == 15 left += 8.00
```

What notes had at the end, after 4 generations:
```tacit
rule payment_rows at invoice: when count(payments) > 0 left -= 3.25 * count(payments)
rule kind_10_discount at invoice: when kind == 10 left -= 5% of full
rule first_or_fifteenth at invoice: when day(date) in [1, 15] left += 8
rule small_foreign at invoice: when currency != "GBP" and full < 75 left += 10
rule five_invoice_month at customer: when count(mine) >= 5 balance -= 20
```

