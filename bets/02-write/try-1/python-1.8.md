**Reasoning:**

- The 90-day window is `[month_end - 89 days, month_end]` (90 days inclusive, since the month-end and exactly-90-days-before both count).
- After the main loop, check each customer: if none of their invoices (dated ≤ month_end) fall in that window, add £150.
- The final `penny` rounding on the dict comprehension already handles the new total.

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
    window_start = month_end - timedelta(days=89)
    for r in invoices:
        day = date.fromisoformat(r["date"])
        if day > month_end:
            continue
        if window_start <= day <= month_end:
            owed[r["customer"]] -= Decimal("150")
            break
    for c in owed:
        if owed[c] == Decimal("0.00") or True:
            pass
    # Redo: need to track which customers had invoices in window
    # Let me reconsider...
```

Hmm, I need to track which customers had invoices in the window. Let me redo this properly:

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
    window_start = month_end - timedelta(days=89)
    has_recent = set()
    for r in invoices:
        day = date.fromisoformat(r["date"])
        if day > month_end:
            continue
        if window_start <= day <= month_end:
            has_recent.add(r["customer"])
        payments = [(date.fromisoformat(p["date"]), Decimal(p["amount"])) for p in bank if p["invoice"] == r["invoice"] and date.fromisoformat(p["date"]) <= month_end]
        rate = Decimal(1) if r["currency"] == "GBP" else [Decimal(x["pounds"]) for x in rates if x["currency"] == r["currency"] and date.fromisoformat(x["date"]) <= day][-1]
        full = penny(Decimal(r["amount"]) * rate)
        left = full - sum(amount for _, amount in payments)
        owed[r["customer"]] += left
    for c in owed:
        if c not in has_recent:
            owed[c] += Decimal("150")
    return {c: penny(v) for c, v in owed.items()}
```

**Key changes:**
- Compute `window_start = month_end - timedelta(days=89)` (90 days inclusive).
- Track `has_recent` — customers with at least one invoice dated in `[window_start, month_end]`.
- After the main loop, add £150 to any customer not in `has_recent`.