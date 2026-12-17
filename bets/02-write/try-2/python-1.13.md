Looking at the rule: if an invoice's date falls 121–180 days before the month end (inclusive), apply 10% off the pound amount. I need to compute the day difference, check the range, and reduce `full` accordingly—rounding to the nearest penny. Everything else stays the same.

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
        days_before = (month_end - day).days
        if 121 <= days_before <= 180:
            full = penny(full * Decimal("0.90"))
        left = full - sum(amount for _, amount in payments)
        owed[r["customer"]] += left
    return {c: penny(v) for c, v in owed.items()}
```

**What changed:** After computing `full`, I calculate `days_before = (month_end - day).days`. If that value is between 121 and 180 inclusive, `full` is reduced by 10% (multiplied by 0.90) and rounded to the nearest penny. The `left` calculation and everything else remain untouched.