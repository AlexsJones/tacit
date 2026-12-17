Looking at the rule: after computing `owed`, check each customer for (1) an invoice dated in the current month and (2) no payment dated in the current month on any of their invoices. If both hold, add 1.25% of their balance (rounded to the penny).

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
        left = full - sum(amount for _, amount in payments)
        owed[r["customer"]] += left
    for c in owed:
        has_inv = any(r["customer"] == c and month_start <= date.fromisoformat(r["date"]) <= month_end for r in invoices)
        has_pay = any(date.fromisoformat(p["date"]) <= month_end and date.fromisoformat(p["date"]) >= month_start
                      for p in bank if any(r["invoice"] == p["invoice"] and r["customer"] == c for r in invoices))
        if has_inv and not has_pay:
            owed[c] += penny(owed[c] * Decimal("1.25") / Decimal("100"))
    return {c: penny(v) for c, v in owed.items()}
```

**What changed:** After the main loop, a new `for` loop checks each customer. `has_inv` is true if any of their invoices (dated up to `month_end`) falls within the current month. `has_pay` is true if any bank payment dated up to `month_end` falls within the current month on any of their invoices. If there's an invoice this month but no payment this month, 1.25% of the balance (rounded to the penny) is added.