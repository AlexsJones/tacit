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
    # house rules found so far
    FLAT = {"Gable Homes": Decimal("50.00"), "Ivory Coast Tea": Decimal("8.00")}
    PCT = {
        ("Birch Ltd", 10): Decimal("-0.05"),
        ("Gable Homes", 10): Decimal("-0.05"),
        ("Gable Homes", 50): Decimal("-0.10"),
        ("Juniper & Sons", 40): Decimal("0.03"),
        ("Hollis Print", 20): Decimal("0.03"),
        ("Hollis Print", 30): Decimal("0.03"),
        ("Ivory Coast Tea", 10): Decimal("0.02"),
        ("Dunmore Travel", 30): Decimal("0.0575"),
        ("Dunmore Travel", 40): Decimal("0.05"),
        ("Dunmore Travel", 50): Decimal("0.05"),
    }
    owed = {}
    for r in rows("customers"):
        customer = r["customer"]
        mine = [i for i in invoices if i["customer"] == customer]
        balance = sum((i["left"] for i in mine), Decimal(0))
        # 2. THE HOUSE RULES ABOUT A CUSTOMER (flat, per month)
        change = FLAT.get(customer, Decimal(0))
        # 3. THE HOUSE RULES ABOUT AN INVOICE (percentage of full pounds)
        for i in mine:
            pct = PCT.get((customer, i["kind"]))
            if pct is not None:
                change += penny(i["full"] * pct)
            if customer == "Dunmore Travel" and i["kind"] == 40:
                change += Decimal("30.00")
        owed[customer] = penny(balance + change)
    return owed
