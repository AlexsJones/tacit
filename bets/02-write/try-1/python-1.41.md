Looking at the rule: for each invoice, check if the customer had any payment in the calendar month of that invoice's date (up to month end). If not, add 2% of `full` (rounded to penny) to `left`.

Key points:
- "Calendar month that the invoice is dated in" = `day.year, day.month`
- Need to check all bank payments for that customer (not just this invoice's) in that month, dated ≤ month_end
- 2% of `full`, rounded to nearest penny, added to `left`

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
        # 2% surcharge if no payment for any of this customer's invoices in the invoice's calendar month
        cust_month_start = day.replace(day=1)
        cust_month_end = date(day.year + (day.month == 12), day.month % 12 + 1, 1) - timedelta(days=1)
        effective_end = min(cust_month_end, month_end)
        has_payment = any(
            date.fromisoformat(p["date"]) >= cust_month_start and date.fromisoformat(p["date"]) <= effective_end
            for p in bank
            if p["invoice"] in [inv["invoice"] for inv in invoices if inv["customer"] == r["customer"]]
        )
        if not has_payment:
            left += penny(full * Decimal("0.02"))
        owed[r["customer"]] += left
    return {c: penny(v) for c, v in owed.items()}
```