**Reasoning:**

- The discount applies when `kind == "20"`, the invoice day ≥ 16, and the invoice falls in the month of `month_end`.
- The 3% discount is computed on `full` (the amount in pounds), rounded to the nearest penny, then subtracted from `full` to get the discounted amount.
- `left` is then `discounted_full − payments`, so the customer owes less if the discount applies.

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
        if r["kind"] == "20" and day.day >= 16 and month_start <= day <= month_end:
            full = full - penny(full * Decimal("0.03"))
        left = full - sum(amount for _, amount in payments)
        owed[r["customer"]] += left
    return {c: penny(v) for c, v in owed.items()}
```