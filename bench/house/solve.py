"""Works from the files alone, and shares nothing with the generator. `know` is the set of house rules it knows, so it can also say what someone who misses one would answer.
The missing invoices are given to it, because finding them means reading what customers wrote."""
import csv, re, sys
from datetime import datetime
from fractions import Fraction as F
ALL = ("kind 30", "kind 40", "early", "carried", "small", "rate", "missing")
def solve(d, missing=(), know=ALL):
    rows = lambda f: list(csv.DictReader(open(f"{d}/{f}.csv", encoding="utf-8"))); date = lambda s: datetime.strptime(s, "%Y-%m-%d").date()
    end = datetime.strptime(open(f"{d}/period.txt").read().split(":")[1].strip(), "%d %B %Y").date(); owed = {r["customer"]: 0 for r in rows("customers")}
    paid = [(date(r["date"]), r["invoice"], round(F(r["amount"]) * 100)) for r in rows("bank")]; rates = {(date(r["date"]), r["currency"]): F(r["pounds"]) for r in rows("rates")}
    for r in rows("invoices"):
        on, full = date(r["date"]), F(r["amount"]) * 100
        if on > end or "kind 30" in know and r["kind"] == "30" or "missing" in know and r["invoice"] in missing: continue
        if r["currency"] != "GBP": full *= rates[(on.replace(day=1) if "rate" in know else max(x for x, c in rates if c == r["currency"] and x <= on)), r["currency"]]
        full = int(full + F(1, 2)); mine = [(x, p) for x, n, p in paid if n == r["invoice"] and x <= end]; left = full - sum(p for _, p in mine)
        if "kind 40" in know and r["kind"] == "40": left -= int(F(full, 20) + F(1, 2))
        if "early" in know and any((x - on).days <= 7 for x, _ in mine): left -= int(F(full, 50) + F(1, 2))
        if "small" in know and 0 < left < 100: left = 0
        if "carried" in know and left > 0 and (on.year, on.month) < (end.year, end.month): left += 2500
        owed[r["customer"]] += left
    return owed
if __name__ == "__main__": print("; ".join(f"{c} {p / 100:.2f}" for c, p in solve(sys.argv[1], sys.argv[2:]).items()))
