**Reasoning:** After the main loop, check which customers had at least one invoice dated within the current month (i.e., `month_start <= day <= month_end`). For any customer with no such invoice, add £50 to their balance.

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
    has_invoice_this_month = set()
    for r in invoices:
        day = date.fromisoformat(r["date"])
        if day > month_end:
            continue
        if day >= month_start:
            has_invoice_this_month.add(r["customer"])
        payments = [(date.fromisoformat(p["date"]), Decimal(p["amount"])) for p in bank if p["invoice"] == r["invoice"] and date.fromisoformat(p["date"]) <= month_end]
        rate = Decimal(1) if r["currency"] == "GBP" else [Decimal(x["pounds"]) for x in rates if x["currency"] == r["currency"] and date.fromisoformat(x["date"]) <= day][-1]
        full = penny(Decimal(r["amount"]) * rate)
        left = full - sum(amount for _, amount in payments)
        owed[r["customer"]] += left
    for c in owed:
        if c not in has_invoice_this_month:
            owed[c] += Decimal("50.00")
    return {c: penny(v) for c, v in owed.items()}
```