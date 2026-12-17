**Reasoning:**

- After the main loop, iterate over customers and count invoices of kind "50" dated within the current month (≥ `month_start`, ≤ `month_end`).
- If the count is ≥ 2, add £75 to that customer's balance.
- The final `penny` rounding in the return statement still applies.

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
        count = sum(1 for r in invoices if r["customer"] == c and r["kind"] == "50" and month_start <= date.fromisoformat(r["date"]) <= month_end)
        if count >= 2:
            owed[c] += Decimal("75.00")
    return {c: penny(v) for c, v in owed.items()}
```