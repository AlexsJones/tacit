import csv
from datetime import datetime, date, timedelta
from decimal import Decimal, ROUND_HALF_UP

def penny(x):
    return Decimal(x).quantize(Decimal("0.01"), rounding=ROUND_HALF_UP)

def close():
    rows = lambda f: list(csv.DictReader(open(f + ".csv")))
    month_end = datetime.strptime(open("period.txt").read().split(":")[1].strip(), "%d %B %Y").date()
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
        # 2. THE HOUSE RULES ABOUT A CUSTOMER. Each adds to `change`, or takes off it.
        # Larch Optics: 3% late charge on whatever is still owed on an invoice.
        if customer == "Larch Optics":
            for i in mine:
                if i["left"] > 0:
                    change += penny(i["left"] * Decimal("0.03"))
        # Juniper & Sons: 3% late charge on kind 30 still owed, 2% discount on kind 10 still owed,
        # plus 0.75% of the pounds of every non-GBP invoice.
        if customer == "Juniper & Sons":
            for i in mine:
                if i["left"] > 0:
                    if i["kind"] == 30:
                        change += penny(i["left"] * Decimal("0.03"))
                    elif i["kind"] == 10:
                        change -= penny(i["left"] * Decimal("0.02"))
                if i["currency"] != "GBP":
                    change += penny(i["full"] * Decimal("0.0075"))
        # Kestrel Cycles: 8% discount on the pounds of every kind 20 invoice;
        # 5% discount on what is still owed on a kind 10 invoice.
        if customer == "Kestrel Cycles":
            for i in mine:
                if i["kind"] == 20:
                    change -= penny(i["full"] * Decimal("0.08"))
                if i["kind"] == 10 and i["left"] > 0:
                    change -= penny(i["left"] * Decimal("0.05"))
        # Dunmore Travel: 15 pounds plus 0.75% of the pounds per kind 20 invoice;
        # 0.75% of the pounds and again 0.75% of what is left per kind 30 invoice.
        if customer == "Dunmore Travel":
            for i in mine:
                if i["kind"] == 20:
                    change += Decimal("15") + penny(i["full"] * Decimal("0.0075"))
                if i["kind"] == 30:
                    change += penny(i["full"] * Decimal("0.0075")) + penny(i["left"] * Decimal("0.0075"))
        # Hollis Print: 3% late charge on whatever is still owed on an invoice, but not kind 50.
        if customer == "Hollis Print":
            for i in mine:
                if i["left"] > 0 and i["kind"] != 50:
                    change += penny(i["left"] * Decimal("0.03"))
        # Ivory Coast Tea: 15 pounds per kind 20 invoice,
        # plus 0.75% of the pounds of every non-GBP invoice.
        if customer == "Ivory Coast Tea":
            for i in mine:
                if i["kind"] == 20:
                    change += Decimal("15")
                if i["currency"] != "GBP":
                    change += penny(i["full"] * Decimal("0.0075"))
        # Fox & Finch: 16 pounds per kind 20 invoice.
        if customer == "Fox & Finch":
            for i in mine:
                if i["kind"] == 20:
                    change += Decimal("16")
        # Ash & Co: 15 pounds per kind 20 invoice.
        if customer == "Ash & Co":
            for i in mine:
                if i["kind"] == 20:
                    change += Decimal("15")
        # Cedar Foods: 3% discount on what is still owed on a kind 30 invoice;
        # 0.5% discount on the pounds of an invoice that is paid in full (or overpaid).
        if customer == "Cedar Foods":
            for i in mine:
                if i["kind"] == 30 and i["left"] > 0:
                    change -= penny(i["left"] * Decimal("0.03"))
                if i["left"] <= 0:
                    change -= penny(i["full"] * Decimal("0.005"))
        # Elm Bakery: 15 pounds per kind 20 invoice;
        # 0.5% discount on the pounds of an invoice that is paid in full (or overpaid).
        if customer == "Elm Bakery":
            for i in mine:
                if i["kind"] == 20:
                    change += Decimal("15")
                if i["left"] <= 0:
                    change -= penny(i["full"] * Decimal("0.005"))
        # Birch Ltd: 0.75% of the pounds of a non-GBP kind 50 invoice that is not paid off;
        # an overpayment is written off and a 120% fee is charged on it.
        if customer == "Birch Ltd":
            for i in mine:
                if i["kind"] == 50 and i["currency"] != "GBP" and i["left"] > 0:
                    change += penny(i["full"] * Decimal("0.0075"))
                if i["left"] < 0:
                    over = -i["left"]
                    change += over + penny(over * Decimal("1.2"))
        owed[customer] = penny(balance + change)
    return owed
