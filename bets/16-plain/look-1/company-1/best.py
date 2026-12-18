import csv
from datetime import datetime, date, timedelta
from decimal import Decimal, ROUND_HALF_UP

def penny(x):
    return Decimal(x).quantize(Decimal("0.01"), rounding=ROUND_HALF_UP)

def close():
    rows = lambda f: list(csv.DictReader(open(f + ".csv")))
    month_end = datetime.strptime(open("period.txt").read().split(":")[1].strip(), "%d %B %Y").date()
    month_start = month_end.replace(day=1)
    bank, rates = rows("bank"), rows("rates")
    # 1. work out every invoice
    invoices = []
    for r in rows("invoices"):
        day = date.fromisoformat(r["date"])
        if day > month_end:
            continue
        payments = [(date.fromisoformat(p["date"]), Decimal(p["amount"])) for p in bank if p["invoice"] == r["invoice"] and date.fromisoformat(p["date"]) <= month_end]
        rate = Decimal(1) if r["currency"] == "GBP" else [Decimal(x["pounds"]) for x in rates if x["currency"] == r["currency"] and date.fromisoformat(x["date"]) <= day][-1]
        full = penny(Decimal(r["amount"]) * rate)
        paid = sum((a for _, a in payments), Decimal(0))
        invoices.append({"invoice": r["invoice"], "customer": r["customer"], "date": day, "kind": int(r["kind"]), "currency": r["currency"], "amount": Decimal(r["amount"]), "rate": rate, "full": full, "payments": payments, "paid": paid, "left": full - paid})
    owed = {}
    for r in rows("customers"):
        customer = r["customer"]
        mine = [i for i in invoices if i["customer"] == customer]
        balance = sum((i["left"] for i in mine), Decimal(0))
        change = Decimal(0)
        # 2. THE HOUSE RULES ABOUT A CUSTOMER go here. Each adds to `change`, or takes off it.

        # 3. THE HOUSE RULES ABOUT AN INVOICE go here. Each adds to `change`, or takes off it.
        for i in mine:
            pass
        owed[customer] = penny(balance + change)
    return owed
