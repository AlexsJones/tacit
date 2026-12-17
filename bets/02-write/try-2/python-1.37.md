**Reasoning:**

1. After computing `full` and `left` for every invoice in the period, collect each invoice's `full` into a per-customer list.
2. For each customer, if the average of those `full` values exceeds £3,000, add 1.5% (rounded to the nearest penny) to each of that customer's invoices.
3. Recompute `left` for the affected invoices and rebuild `owed`.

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
    cust_fulls = {}
    for r in invoices:
        day = date.fromisoformat(r["date"])
        if day > month_end:
            continue
        payments = [(date.fromisoformat(p["date"]), Decimal(p["amount"])) for p in bank if p["invoice"] == r["invoice"] and date.fromisoformat(p["date"]) <= month_end]
        rate = Decimal(1) if r["currency"] == "GBP" else [Decimal(x["pounds"]) for x in rates if x["currency"] == r["currency"] and date.fromisoformat(x["date"]) <= day][-1]
        full = penny(Decimal(r["amount"]) * rate)
        left = full - sum(amount for _, amount in payments)
        owed[r["customer"]] += left
        cust_fulls.setdefault(r["customer"], []).append((r, full, payments))
    for cust, items in cust_fulls.items():
        if len(items) > 0:
            avg = sum(f for _, f, _ in items) / len(items)
            if avg > Decimal("3000"):
                owed[cust] = Decimal("0.00")
                for r, full, payments in items:
                    surcharge = penny(full * Decimal("0.015"))
                    new_full = full + surcharge
                    left = new_full - sum(amount for _, amount in payments)
                    owed[cust] += left
    return {c: penny(v) for c, v in owed.items()}
```