**Reasoning:**

- "At least 80% of a customer's invoices have had a payment" means every invoice has `left == 0` (fully paid).
- I need to track, per customer, the count of invoices and the count fully paid, then check `paid_count / total_count >= 0.80`.
- The 1% discount is `penny(balance * Decimal("0.01"))`, subtracted from the balance.
- Everything else stays the same.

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
    inv_count = {r["customer"]: 0 for r in customers}
    paid_count = {r["customer"]: 0 for r in customers}
    for r in invoices:
        day = date.fromisoformat(r["date"])
        if day > month_end:
            continue
        inv_count[r["customer"]] += 1
        payments = [(date.fromisoformat(p["date"]), Decimal(p["amount"])) for p in bank if p["invoice"] == r["invoice"] and date.fromisoformat(p["date"]) <= month_end]
        rate = Decimal(1) if r["currency"] == "GBP" else [Decimal(x["pounds"]) for x in rates if x["currency"] == r["currency"] and date.fromisoformat(x["date"]) <= day][-1]
        full = penny(Decimal(r["amount"]) * rate)
        left = full - sum(amount for _, amount in payments)
        if left == 0:
            paid_count[r["customer"]] += 1
        owed[r["customer"]] += left
    result = {}
    for c, v in owed.items():
        v = penny(v)
        if inv_count[c] > 0 and Decimal(paid_count[c]) / Decimal(inv_count[c]) >= Decimal("0.80"):
            v = penny(v - penny(v * Decimal("0.01")))
        result[c] = v
    return result
```