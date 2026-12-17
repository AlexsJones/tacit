**Reasoning:**

- The 60-day window is `[month_end - 59 days, month_end]` (60 days inclusive, since a payment exactly 60 days before counts).
- For each customer, check if any bank payment against their invoices falls in that window.
- If none does, add `penny(left * Decimal("0.03"))` to each invoice's `left` before accumulating into `owed`.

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
    window_start = month_end - timedelta(days=59)
    for r in invoices:
        day = date.fromisoformat(r["date"])
        if day > month_end:
            continue
        payments = [(date.fromisoformat(p["date"]), Decimal(p["amount"])) for p in bank if p["invoice"] == r["invoice"] and date.fromisoformat(p["date"]) <= month_end]
        rate = Decimal(1) if r["currency"] == "GBP" else [Decimal(x["pounds"]) for x in rates if x["currency"] == r["currency"] and date.fromisoformat(x["date"]) <= day][-1]
        full = penny(Decimal(r["amount"]) * rate)
        left = full - sum(amount for _, amount in payments)
        has_recent = any(window_start <= d <= month_end for d, _ in payments)
        if not has_recent:
            left += penny(left * Decimal("0.03"))
        owed[r["customer"]] += left
    return {c: penny(v) for c, v in owed.items()}
```