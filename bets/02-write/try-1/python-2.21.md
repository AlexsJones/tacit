Looking at the rule: for each kind-50 invoice, if any payment dated in the current month (≤ month_end) exists for the same customer, subtract £25 from `left`.

I need to:
1. Precompute which customers have any payment dated in the current month (≤ month_end).
2. After computing `left`, if `kind == "50"` and the customer is in that set, subtract 25.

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
    customers_with_month_payment = {p["customer"] for p in bank if month_start <= date.fromisoformat(p["date"]) <= month_end}
    owed = {r["customer"]: Decimal("0.00") for r in customers}
    for r in invoices:
        day = date.fromisoformat(r["date"])
        if day > month_end:
            continue
        payments = [(date.fromisoformat(p["date"]), Decimal(p["amount"])) for p in bank if p["invoice"] == r["invoice"] and date.fromisoformat(p["date"]) <= month_end]
        rate = Decimal(1) if r["currency"] == "GBP" else [Decimal(x["pounds"]) for x in rates if x["currency"] == r["currency"] and date.fromisoformat(x["date"]) <= day][-1]
        full = penny(Decimal(r["amount"]) * rate)
        left = full - sum(amount for _, amount in payments)
        if r["kind"] == "50" and r["customer"] in customers_with_month_payment:
            left -= Decimal("25.00")
        owed[r["customer"]] += left
    return {c: penny(v) for c, v in owed.items()}
```