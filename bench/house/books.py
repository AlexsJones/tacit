"""A month's books for a company with rules nobody wrote down.   books.make(dir, seed, words) -> {"want": pence for each customer, "rules": the house rules that matter in this month, "where": {customer: rule}}
`words` says which set of messages.py customers talk from. Each month has one, two or three of the seven rules in it. No invoice, and no customer, meets more than one, so a wrong balance always has one cause."""
import csv, datetime as D, os, random, sys
from decimal import Decimal as X, ROUND_HALF_UP
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); import messages
RULES = {
    "kind 30": "an invoice of kind 30 does not count",
    "kind 40": "5% of an invoice of kind 40 is held back, and is not owed yet",
    "early": "an invoice gets 2% off if a payment came within 7 days of its date",
    "carried": "£25.00 is added to an invoice from an earlier month that is not fully paid",
    "small": "if less than £1.00 is left on an invoice, it is let go",
    "rate": "a foreign invoice uses the rate of the first of its month",
    "missing": "nothing is owed for an invoice whose goods a customer says never arrived"}
PEOPLE = ["Ash & Co", "Birch Ltd", "Cedar Foods", "Dunmore Travel", "Elm Bakery", "Fox & Finch", "Gable Homes", "Hollis Print", "Ivory Coast Tea", "Juniper & Sons", "Kestrel Cycles", "Larch Optics"]
day = D.timedelta
def make(out, seed, words="shown", rules=None):
    r = random.Random(str(seed)); files, truth = attempt(r, words, rules); os.makedirs(out, exist_ok=True)
    for n, rows in files.items():
        with open(f"{out}/{n}", "w", newline="") as f: f.write(rows) if isinstance(rows, str) else csv.writer(f, lineterminator="\n").writerows(rows)
    return truth
def attempt(r, words, rules):
    year, month = r.choice([2024, 2025, 2026]), r.randrange(1, 13); first = D.date(year, month, 1); end = (first + day(32)).replace(day=1) - day(1); before = (first - day(1)).replace(day=1)
    who = sorted(r.sample(PEOPLE, 6)); rules = list(rules) if rules is not None else r.sample(list(RULES), r.choice([1, 2, 3])); owed = {w: 0 for w in who}; rates, at = [], {"EUR": 8600, "USD": 7800}
    for m in (before, first):
        for i in range(4):
            for c in at: at[c] += r.choice([-1, 1]) * r.randrange(120, 260); rates.append([m + day(7 * i), c, at[c]])
    rate = lambda c, d: [x for x in rates if x[1] == c and x[0] <= d][-1][2]
    num = r.randrange(1000, 8000); inv, bank, says = [], [], []
    def invoice(w, d, kind=None, cur="GBP", whole=False):
        nonlocal num; num += r.randrange(1, 9); p = r.randrange(80, 2400) * 100 + (0 if whole or r.random() < .5 else r.randrange(100)); kind = kind or r.choice(["10", "10", "20", "50"]); inv.append([num, w, d, kind, cur, p]); return num, p
    def pay(n, d, p): bank.append([d, n, p])
    def within(a, b): return a + day(r.randrange((b - a).days + 1))
    def part(p): return int(p * r.uniform(.2, .6))
    def pounds(p, c, d): return int((X(p) * rate(c, d) / 10000).quantize(X(1), ROUND_HALF_UP))
    # Ordinary trade: nothing here meets a house rule, whether or not it is one of this month's.
    for w in who:
        for _ in range(r.choice([1, 1, 2])):
            k = r.random()
            if k < .2: c = r.choice(list(at)); d = within(first, first + day(6)); n, p = invoice(w, d, cur=c, whole=True); owed[w] += pounds(p, c, d)     # the first of the month and the latest rate are the same here
            elif k < .35: d = within(before, before + day(20)); n, p = invoice(w, d); pay(n, within(d + day(10), end), p)                    # from before, and fully paid
            else:
                d = within(first, end); n, p = invoice(w, d); owed[w] += p
                if (end - d).days >= 10 and r.random() < .6: q = p if r.random() < .3 else part(p); pay(n, within(d + day(10), end), q); owed[w] -= q
    plain = [i[0] for i in inv]
    # This month's house rules, each with customers of its own.
    where, free = {}, r.sample(who, 6)
    for rule in rules:
        for w in [free.pop() for _ in range(r.choice([1, 2]))]:
            where[w] = rule; d = within(first, end - day(12))
            if rule == "kind 30": invoice(w, d, "30")
            if rule == "kind 40":
                n, p = invoice(w, d, "40", whole=True); owed[w] += p - p // 20
                if r.random() < .5: q = part(p); pay(n, within(d + day(10), end), q); owed[w] -= q
            if rule == "early": n, p = invoice(w, d, whole=True); q = part(p); pay(n, d + day(r.randrange(1, 8)), q); owed[w] += p - p // 50 - q
            if rule == "carried":
                d = within(before, first - day(1)); n, p = invoice(w, d); owed[w] += p + 2500
                if r.random() < .6: q = part(p); pay(n, within(max(first, d + day(10)), end), q); owed[w] -= q
            if rule == "small": n, p = invoice(w, d); pay(n, within(d + day(10), end), p - r.randrange(5, 96))
            if rule == "rate":
                c = r.choice(list(at)); d = r.choice([x for x in (first + day(i) for i in range(8, (end - first).days + 1)) if abs(rate(c, x) - rate(c, first)) >= 100])
                n, p = invoice(w, d, cur=c, whole=True); owed[w] += pounds(p, c, first)
            if rule == "missing": n, p = invoice(w, d); says.append([within(d + day(3), end), w, n, "GONE"])
    for _ in range(2): w = r.choice(who); d = end + day(r.randrange(1, 9)); n, p = invoice(w, d)      # after the month end
    n = r.choice([i for i in inv if i[2] <= end]); pay(n[0], end + day(r.randrange(1, 9)), part(n[5]))
    for n in r.sample(plain, r.choice([2, 3, 4])): i = next(i for i in inv if i[0] == n); says.append([within(max(first, i[2]), end), i[1], n, "OTHER"])
    said = {k: r.sample(getattr(messages, k)[words], 8) for k in ("GONE", "OTHER")}; ref = lambda n: r.choice([f"INV-{n}", f"INV-{n}", str(n), f"invoice {n}"]); cash = lambda p: f"{p / 100:.2f}"
    def line(k, n): t = said[k].pop().replace("{n}", ref(n)); return t[0].upper() + t[1:]
    r.shuffle(says); says.sort(key=lambda s: s[0]); bank.sort(key=lambda b: (b[0], b[1])); r.shuffle(inv); inv.sort(key=lambda i: i[2])
    files = {"period.txt": f"Month end: {end.day} {end:%B} {end.year}\n", "customers.csv": [["customer"]] + [[w] for w in who], "invoices.csv": [["invoice", "customer", "date", "kind", "currency", "amount"]] + [[f"INV-{n}", w, d, k, c, cash(p)] for n, w, d, k, c, p in inv],
        "bank.csv": [["date", "invoice", "amount"]] + [[d, f"INV-{n}", cash(p)] for d, n, p in bank], "rates.csv": [["date", "currency", "pounds"]] + [[d, c, f"{x / 10000:.4f}"] for d, c, x in rates],
        "messages.csv": [["date", "customer", "message"]] + [[d, w, line(k, n)] for d, w, n, k in says]}
    return files, {"want": owed, "rules": sorted(rules), "where": where, "missing": sorted(f"INV-{n}" for _, _, n, k in says if k == "GONE")}
