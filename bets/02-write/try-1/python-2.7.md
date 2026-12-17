**Reasoning:**

- For kind "30" invoices, check if payments within 30 days of the invoice date sum to ≥ `full`.
- If so, apply 2% discount: `owed_amount = full - penny(full * 0.02)`.
- The `left` for that invoice becomes `owed_amount - total_payments` (which is ≤ 0, reducing the customer's balance).
- All other invoices are unchanged.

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
        if r["kind"] == "30":
            early = sum(amount for d, amount in payments if d <= day + timedelta(days=30))
            if early >= full:
                owed_amount = full - penny(full * Decimal("0.02"))
                left = owed_amount - sum(amount for _, amount in payments)
            else:
                left = full - sum(amount for _, amount in payments)
        else:
            left = full - sum(amount for _, amount in payments)
        owed[r["customer"]] += left
    return {c: penny(v) for c, v in owed.items()}
```