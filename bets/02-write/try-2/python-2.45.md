Looking at the rule: after computing each customer's total owed, round down to a whole pound (floor), but leave negative balances untouched.

```python
import csv
from datetime import datetime, date, timedelta
from decimal import Decimal, ROUND_HALF_UP, ROUND_FLOOR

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
    result = {}
    for c, v in owed.items():
        v = penny(v)
        if v >= 0:
            v = v.quantize(Decimal("1"), rounding=ROUND_FLOOR)
        result[c] = v
    return result
```

**What changed:** The final return now rounds each customer's penny-rounded balance down to a whole pound (`ROUND_FLOOR`) only when the balance is zero or positive; negative balances are returned as-is.