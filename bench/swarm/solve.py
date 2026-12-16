"""Works from rules.txt and the files alone. It shares nothing with the generator, so the two agreeing means the rules have one right answer."""
import csv, re, sys
from datetime import datetime
from fractions import Fraction as F
def day(s):
    for f in ("%Y-%m-%d", "%d/%m/%Y", "%d %b %Y", "%d %B %Y"):
        try: return datetime.strptime(s.strip(), f).date()
        except ValueError: pass
    raise ValueError(s)
def solve(d):
    rows = lambda f: list(csv.DictReader(open(f"{d}/{f}.csv"))); end = day(open(f"{d}/period.txt").read().split(":")[1])
    key = lambda s: re.sub(r"[^a-z0-9]", "", re.sub(r"\blimited\b", "ltd", s.lower().replace("&", " and ")))
    who = {key(r["customer"]): r["customer"] for r in rows("customers")}; rates = [(day(r["date"]), r["currency"], F(r["pounds"])) for r in rows("rates")]
    def pence(s, when):
        cur = "EUR" if re.search(r"€|eur", s, re.I) else "USD" if re.search(r"\$|usd", s, re.I) else None
        v = F(re.sub(r"[^0-9.]", "", s)) * 100
        if cur: v *= max((x for x in rates if x[1] == cur and x[0] <= when), key=lambda x: x[0])[2]
        return (2 * v.numerator + v.denominator) // (2 * v.denominator) * (-1 if re.search(r"^\s*\(|-|\bDR\b", s) else 1)
    inv = {}
    for r in rows("invoices"): inv[re.sub(r"\D", "", r["invoice"])] = r
    issued = set(inv); inv = {n: (key(r["customer"]), pence(r["amount"], day(r["date"]))) for n, r in inv.items() if day(r["date"]) <= end}
    owed = {k: 0 for k in who}
    for w, p in inv.values(): owed[w] += p
    seen = set()
    for f in ("credits", "bank"):
        for r in rows(f):
            when = day(r["date"])
            if when > end: continue
            names = [n for n in re.findall(r"\d+", re.sub(r"\b(order|po)\s*#?\s*\d+", " ", r["reference"], flags=re.I)) if n in inv]
            k = (when, r["amount"], re.sub(r"[^a-z0-9]", "", r["reference"].lower()))
            if not names or f == "bank" and k in seen: continue
            if f == "bank": seen.add(k)
            p = pence(r["amount"], when); sign = -1 if p < 0 else 1; share, odd = divmod(abs(p), len(names))
            for i, n in enumerate(names): owed[inv[n][0]] -= sign * (share + (odd if i == 0 else 0))
    return "; ".join(f"{who[k]} {v / 100:.2f}" for k, v in owed.items())
if __name__ == "__main__": print(solve(sys.argv[1]))
