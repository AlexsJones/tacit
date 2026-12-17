Looking at the rule: for every full 30 days from invoice date to month end, deduct 0.25% of `full`, capped at 5%. The discount is subtracted from `left` (what's owed on that invoice).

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
        days = (month_end - day).days
        pct = min(Decimal("0.0025") * (days // 30), Decimal("0.05"))
        left -= penny(full * pct)
        owed[r["customer"]] += left
    return {c: penny(v) for c, v in owed.items()}
```

**What changed:** After computing `left`, I calculate the number of full 30-day periods (`days // 30`), multiply by 0.25% to get the discount percentage, cap it at 5%, compute the discount on `full` rounded to the nearest penny, and subtract it from `left`. Everything else is untouched.