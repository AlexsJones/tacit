**Reasoning:** After the main loop, for each customer, count invoices dated within this month (≤ month_end, ≥ month_start). If exactly one and its `left` is zero, subtract £10 from their owed balance.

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
    for r in invoices:
        day = date.fromisoformat(r["date"])
        if day > month_end or day < month_start:
            continue
        c = r["customer"]
        this_month = [x for x in invoices if x["customer"] == c and date.fromisoformat(x["date"]) <= month_end and date.fromisoformat(x["date"]) >= month_start]
        if len(this_month) == 1:
            inv = this_month[0]
            payments = [(date.fromisoformat(p["date"]), Decimal(p["amount"])) for p in bank if p["invoice"] == inv["invoice"] and date.fromisoformat(p["date"]) <= month_end]
            rate = Decimal(1) if inv["currency"] == "GBP" else [Decimal(x["pounds"]) for x in rates if x["currency"] == inv["currency"] and date.fromisoformat(x["date"]) <= day][-1]
            full = penny(Decimal(inv["amount"]) * rate)
            left = full - sum(amount for _, amount in payments)
            if left == 0:
                owed[c] -= Decimal("10.00")
    return {c: penny(v) for c, v in owed.items()}
```