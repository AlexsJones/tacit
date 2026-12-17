Looking at the rule: after computing `full` (the invoice amount in pounds), if the invoice is kind 30 in EUR and `full` exceeds £1,000, apply a 2.5% discount (rounded to the nearest penny) before computing `left`.

```python
import csv
from datetime import datetime, date, timedelta
from decimal import Decimal, ROUND_HALF_UP

def close():
    penny = lambda x: x.quantize(Decimal("0.01"), rounding=ROUND_HALF_UP)
    rows = lambda f: list(csv.DictReader(open(f + ".csv")))
    month_end = datetime.strptime(open("period.txt").read().split(":")[1].strip(), "%d %B %Y").date()
    month_start = month_end.replace(day=1)
    customers, invoices, bank, rates = rows("customers"), rows("invoices"), rows("bank"), rows("rates")
    owed = {r["customer"]: Decimal("0.00") for r in customers}
    for r in invoices:
        day = date.fromisoformat(r["date"])
        if day > month_end:
            continue
        payments = [(date.fromisoformat(p["date"]), Decimal(p["amount"])) for p in bank if p["invoice"] == r["invoice"] and date.fromisoformat(p["date"]) <= month_end]
        rate = Decimal(1) if r["currency"] == "GBP" else [Decimal(x["pounds"]) for x in rates if x["currency"] == r["currency"] and date.fromisoformat(x["date"]) <= day][-1]
        full = penny(Decimal(r["amount"]) * rate)
        if r["kind"] == "30" and r["currency"] == "EUR" and full > Decimal("1000"):
            full = penny(full - penny(full * Decimal("0.025")))
        left = full - sum(amount for _, amount in payments)
        owed[r["customer"]] += left
    return {c: penny(v) for c, v in owed.items()}
```

**What changed:** After `full` is computed, a new `if` checks whether the invoice is kind `"30"`, in `"EUR"`, and over £1,000. If so, it calculates 2.5% of `full` (rounded to the nearest penny via `penny`), subtracts that discount from `full` (also rounded), and uses the reduced amount for `left`. Everything else is untouched.