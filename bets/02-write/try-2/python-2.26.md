Looking at the code, I need to track how many kind-50 invoices each customer has already seen (in file order, within the date cutoff), and apply 50% off to every one after the first.

The key changes:
- Add a counter dict for kind-50 invoices per customer
- When `kind == "50"` and the customer already has one, halve `full` (rounded to penny)
- Everything else stays the same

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
    kind50_count = {}
    for r in invoices:
        day = date.fromisoformat(r["date"])
        if day > month_end:
            continue
        payments = [(date.fromisoformat(p["date"]), Decimal(p["amount"])) for p in bank if p["invoice"] == r["invoice"] and date.fromisoformat(p["date"]) <= month_end]
        rate = Decimal(1) if r["currency"] == "GBP" else [Decimal(x["pounds"]) for x in rates if x["currency"] == r["currency"] and date.fromisoformat(x["date"]) <= day][-1]
        full = penny(Decimal(r["amount"]) * rate)
        if r["kind"] == "50":
            cust = r["customer"]
            kind50_count[cust] = kind50_count.get(cust, 0) + 1
            if kind50_count[cust] > 1:
                full = penny(full * Decimal("0.5"))
        left = full - sum(amount for _, amount in payments)
        owed[r["customer"]] += left
    return {c: penny(v) for c, v in owed.items()}
```