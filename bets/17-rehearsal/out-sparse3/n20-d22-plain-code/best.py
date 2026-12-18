import csv
from datetime import datetime, date
from decimal import Decimal, ROUND_HALF_UP

def penny(x):
    return Decimal(x).quantize(Decimal("0.01"), rounding=ROUND_HALF_UP)

def ct(x):
    return int((Decimal(x) * 100).quantize(Decimal(1), rounding=ROUND_HALF_UP))

def R(v, p):
    # v pennies times p per-mille, rounded to the penny, half away from zero
    q = v * p
    return (q + 500) // 1000 if q >= 0 else -((-q + 500) // 1000)

def _ok(paid, full, cond):
    if cond is None:
        return True
    if cond == "u":
        return paid == 0
    if cond == "p":
        return 0 < paid < full
    if cond == "f":
        return full > 0 and paid == full
    return paid > full  # "o"

def _cok(bal, invs, cond):
    # customer-level condition on the plain balance / invoice list
    if cond is None:
        return True
    t = cond[0]
    if t == "lt":
        return bal < cond[1]
    if t == "ge":
        return bal >= cond[1]
    if t == "neg":
        return bal < 0
    if t == "ni":
        return len(invs) == 0
    if t == "nv":
        return len(invs) == cond[1]
    if t == "k":
        return len(invs) == 1 and invs[0]["kind"] == cond[1]
    if t == "ao":
        return any(i["paid"] > i["full"] for i in invs)
    return False

# ("I", customer, kind, basis, cond, per_mille_or_flat_pence, limit_pence)
#   kind None = all kinds; basis flat/full/left/paid/fullL/leftL;
#   cond None or "u" unpaid, "p" part paid, "f" fully paid, "o" overpaid.
# ("C", customer, basis, cond, value, limit_pence)
#   basis flat / bal (per-mille of plain balance) / balL (per-mille above limit);
#   cond None, ("lt"/"ge", threshold), ("neg",), ("ni",) no invoices,
#   ("nv", n) exactly n invoices, ("k", kind) single invoice of that kind,
#   ("ao",) any overpaid invoice.
RULES = [
    ('I', 'Ash & Co', 50, 'flat', None, -29649, 0),
    ('I', 'Ash & Co', 10, 'flat', 'o', -19191, 0),
    ('I', 'Ash & Co', 40, 'flat', 'f', -11857, 0),
    ('I', 'Ash & Co', 10, 'flat', 'p', -3387, 0),
    ('C', 'Ash & Co', 'flat', ('k', 40), -516, 0),
    ('I', 'Ash & Co', 30, 'leftL', None, -100, 500000),
    ('C', 'Ash & Co', 'flat', ('k', 50), 25000, 0),
    ('I', 'Birch Ltd', 10, 'full', None, -50, 0),
    ('C', 'Birch Ltd', 'flat', ('ge', 1000000), 3000, 0),
    ('I', 'Cedar Foods', 50, 'flat', 'u', -232768, 0),
    ('I', 'Cedar Foods', 50, 'flat', 'p', -129531, 0),
    ('C', 'Cedar Foods', 'balL', None, -100, 1000000),
    ('I', 'Cedar Foods', 30, 'flat', 'u', 100000, 0),
    ('I', 'Cedar Foods', 50, 'flat', 'o', -32776, 0),
    ('I', 'Cedar Foods', 20, 'flat', 'o', -136521, 0),
    ('I', 'Cedar Foods', 40, 'leftL', None, -100, 500000),
    ('C', 'Dunmore Travel', 'flat', ('ge', 500000), 36582, 0),
    ('I', 'Dunmore Travel', 30, 'flat', 'u', 16589, 0),
    ('C', 'Dunmore Travel', 'flat', ('k', 40), 4184, 0),
    ('C', 'Dunmore Travel', 'flat', ('ao',), -1341, 0),
    ('C', 'Dunmore Travel', 'flat', ('k', 10), -2000, 0),
    ('I', 'Dunmore Travel', 20, 'flat', 'u', -916, 0),
    ('I', 'Dunmore Travel', 30, 'flat', 'o', -50000, 0),
    ('I', 'Elm Bakery', 10, 'full', None, -50, 0),
    ('C', 'Elm Bakery', 'flat', ('ge', 500000), -12000, 0),
    ('I', 'Elm Bakery', 30, 'leftL', None, 35, 500000),
    ('I', 'Elm Bakery', 10, 'flat', 'f', 12000, 0),
    ('I', 'Elm Bakery', 30, 'flat', 'o', 12000, 0),
    ('C', 'Fox & Finch', 'balL', None, -40, 500000),
    ('C', 'Fox & Finch', 'flat', ('ao',), -15000, 0),
    ('C', 'Fox & Finch', 'flat', ('k', 20), 20000, 0),
    ('I', 'Fox & Finch', 50, 'paid', 'o', -55, 0),
    ('I', 'Fox & Finch', 10, 'leftL', None, -100, 250000),
    ('I', 'Fox & Finch', 30, 'flat', 'o', -15782, 0),
    ('I', 'Fox & Finch', 50, 'full', 'o', 25, 0),
    ('I', 'Gable Homes', 10, 'full', None, -50, 0),
    ('C', 'Gable Homes', 'flat', ('lt', 50000), 5000, 0),
    ('I', 'Gable Homes', 30, 'flat', None, 800, 0),
    ('I', 'Gable Homes', 30, 'flat', 'u', -800, 0),
    ('I', 'Gable Homes', 40, 'flat', 'p', -6312, 0),
    ('I', 'Gable Homes', 50, 'flat', 'o', 800, 0),
    ('I', 'Gable Homes', 10, 'left', 'o', -60, 0),
    ('I', 'Gable Homes', 40, 'flat', 'o', 1000, 0),
    ('I', 'Hollis Print', 20, 'flat', 'f', -89994, 0),
    ('I', 'Hollis Print', 20, 'flat', 'p', -203819, 0),
    ('I', 'Hollis Print', 50, 'flat', 'p', -15863, 0),
    ('I', 'Hollis Print', 30, 'flat', 'u', 6870, 0),
    ('C', 'Hollis Print', 'flat', ('k', 20), 8949, 0),
    ('C', 'Hollis Print', 'flat', ('k', 50), 4649, 0),
    ('I', 'Hollis Print', 20, 'flat', 'o', -7233, 0),
    ('I', 'Ivory Coast Tea', None, 'full', 'u', 20, 0),
    ('C', 'Ivory Coast Tea', 'flat', ('nv', 1), 800, 0),
    ('C', 'Ivory Coast Tea', 'flat', ('neg',), 4475, 0),
    ('I', 'Ivory Coast Tea', 30, 'leftL', None, -60, 500000),
    ('I', 'Ivory Coast Tea', 20, 'full', 'u', -30, 0),
    ('I', 'Ivory Coast Tea', 40, 'leftL', None, -50, 1000000),
    ('I', 'Ivory Coast Tea', 20, 'leftL', None, 55, 500000),
    ('I', 'Juniper & Sons', 20, 'full', None, -30, 0),
    ('C', 'Juniper & Sons', 'flat', ('k', 50), 16814, 0),
    ('I', 'Juniper & Sons', 10, 'leftL', None, 100, 250000),
    ('I', 'Juniper & Sons', 20, 'full', 'o', 30, 0),
    ('C', 'Juniper & Sons', 'flat', ('ni',), 5000, 0),
    ('C', 'Juniper & Sons', 'flat', ('k', 40), 4617, 0),
    ('I', 'Juniper & Sons', 50, 'leftL', None, 75, 500000),
    ('I', 'Kestrel Cycles', 10, 'flat', 'f', -216860, 0),
    ('I', 'Kestrel Cycles', 10, 'left', 'o', 10, 0),
    ('I', 'Kestrel Cycles', 20, 'left', 'p', 10, 0),
    ('I', 'Kestrel Cycles', 40, 'flat', 'p', 228, 0),
    ('I', 'Kestrel Cycles', 50, 'flat', 'f', 2000, 0),
    ('I', 'Kestrel Cycles', 30, 'flat', 'o', -2000, 0),
    ('I', 'Larch Optics', 20, 'flat', 'o', -6249, 0),
    ('I', 'Larch Optics', 50, 'flat', 'o', -9944, 0),
    ('I', 'Larch Optics', 50, 'flat', 'p', -8140, 0),
    ('I', 'Larch Optics', 20, 'flat', 'f', -206, 0),
    ('I', 'Larch Optics', 40, 'flat', 'o', -151, 0),
    ('C', 'Larch Optics', 'flat', ('k', 40), -1, 0),
    ('I', 'Larch Optics', 20, 'leftL', None, -95, 250000),
]

def close():
    rows = lambda f: list(csv.DictReader(open(f + ".csv")))
    month_end = datetime.strptime(open("period.txt").read().split(":")[1].strip(), "%d %B %Y").date()
    bank, rates = rows("bank"), rows("rates")
    # 1. work out every invoice (amounts held as integer pence)
    invoices = []
    for r in rows("invoices"):
        day = date.fromisoformat(r["date"])
        if day > month_end:
            continue
        payments = [(date.fromisoformat(p["date"]), ct(p["amount"])) for p in bank if p["invoice"] == r["invoice"] and date.fromisoformat(p["date"]) <= month_end]
        rate = Decimal(1) if r["currency"] == "GBP" else [Decimal(x["pounds"]) for x in rates if x["currency"] == r["currency"] and date.fromisoformat(x["date"]) <= day][-1]
        full = ct(penny(Decimal(r["amount"]) * rate))
        paid = sum((a for _, a in payments), 0)
        invoices.append({"customer": r["customer"], "kind": int(r["kind"]), "full": full, "paid": paid, "left": full - paid})
    owed = {}
    for r in rows("customers"):
        customer = r["customer"]
        mine = [i for i in invoices if i["customer"] == customer]
        balance = sum((i["left"] for i in mine), 0)
        change = 0
        # 2. THE HOUSE RULES ABOUT A CUSTOMER
        # 3. THE HOUSE RULES ABOUT AN INVOICE
        for spec in RULES:
            if spec[1] != customer:
                continue
            if spec[0] == "I":
                _, _, kind, basis, cond, p, L = spec
                for i in mine:
                    if kind is not None and i["kind"] != kind:
                        continue
                    if not _ok(i["paid"], i["full"], cond):
                        continue
                    if basis == "flat":
                        change += p
                    elif basis == "full":
                        change += R(i["full"], p)
                    elif basis == "left":
                        change += R(i["left"], p)
                    elif basis == "paid":
                        change += R(i["paid"], p)
                    elif basis == "fullL":
                        if i["full"] > L:
                            change += R(i["full"] - L, p)
                    elif basis == "leftL":
                        if i["left"] > L:
                            change += R(i["left"] - L, p)
            else:
                _, _, basis, cond, p, L = spec
                if not _cok(balance, mine, cond):
                    continue
                if basis == "flat":
                    change += p
                elif basis == "bal":
                    change += R(balance, p)
                elif basis == "balL":
                    if balance > L:
                        change += R(balance - L, p)
        owed[customer] = (Decimal(balance + change) / 100).quantize(Decimal("0.01"), rounding=ROUND_HALF_UP)
    return owed
