"""Month-end books with known answers.   books.make(dir, seed, kinds) -> the right answer. `kinds` says which sorts of mess are in there."""
import csv, datetime as D, os, random
from decimal import Decimal as X, ROUND_HALF_UP
KINDS = ("references", "repeats", "shared", "currency", "corrected", "dates", "paid back", "names")
PEOPLE = ["Ash & Co", "Birch Ltd", "Cedar Foods", "Dunmore Travel Ltd", "Elm Bakery", "Fox & Finch Ltd", "Gable Homes", "Hollis Print", "Ivory Coast Tea Ltd", "Juniper & Sons", "Kestrel Cycles", "Larch Optics Ltd"]
penny = lambda x: int(x.quantize(X("1"), ROUND_HALF_UP))
def make(out, seed, kinds, size=26):
    for k in range(1000):
        a = attempt(random.Random(f"{seed}/{k}"), kinds, size)
        if a: break
    files, want = a; os.makedirs(out, exist_ok=True)
    for n, rows in files.items():
        with open(f"{out}/{n}", "w", newline="") as f:
            if isinstance(rows, str): f.write(rows)
            else: csv.writer(f, lineterminator="\n").writerows(rows)
    return want
def attempt(r, kinds, size):
    on = lambda k: k in kinds
    year, month = r.choice([2025, 2026]), r.randrange(1, 13); end = D.date(year + month // 12, month % 12 + 1, 1) - D.timedelta(1); first = end.replace(day=1)
    who = sorted(r.sample(PEOPLE, 6)); r.shuffle(who); owed = {w: 0 for w in who}
    inside = lambda lo=None: (lo or first) + D.timedelta(r.randrange(max(1, (end - (lo or first)).days + 1)))
    later = lambda: end + D.timedelta(r.randrange(1, 12))
    def day(d):
        if not on("dates"): return d.isoformat()
        return r.choice([d.isoformat(), d.strftime("%d/%m/%Y"), f"{d.day} {d:%b} {d.year}", d.isoformat()])
    start = first - D.timedelta(9); rates = []
    for i in range(7):
        for c, b in (("EUR", 8600), ("USD", 7800)): rates.append((start + D.timedelta(i * 7), c, X(b + r.randrange(-250, 250)) / 10000))
    def rate(c, d): return [x for x in rates if x[1] == c and x[0] <= d][-1][2]
    plain = lambda p: f"{p / 100:,.2f}" if r.random() < .8 else f"£{p / 100:,.2f}"
    def money(p, d, odds):
        """An amount as written, and what it is in pence."""
        if on("currency") and r.random() < odds:
            c = r.choice(["EUR", "USD"]); s = f"{p / 100:,.2f}"; sign = {"EUR": "€", "USD": "$"}[c]
            return r.choice([sign + s, f"{s} {c}", f"{c} {s}"]), penny(X(p) * rate(c, d))
        return plain(p), p
    num = r.randrange(1000, 8000); invoices, lines = {}, []
    def name(w):
        if not on("names") or r.random() < .6: return w
        v = [w.upper(), w.lower(), w + " ", w.replace(" ", "  ", 1)]
        if "&" in w: v += [w.replace("&", "and")] * 3
        if w.endswith("Ltd"): v += [w[:-3] + "Limited", w + ".", w[:-4] + ", Ltd"]
        return r.choice(v)
    for i in range(size):
        num += r.randrange(1, 9); w, d = r.choice(who), inside(); text, p = money(r.randrange(2000, 400000), d, .2)
        invoices[num] = [w, d, p]; lines.append([f"INV-{num}", name(w), day(d), text])
    if on("corrected"):
        for n in r.sample(sorted(invoices), 3):
            w, d, p = invoices[n]; w = r.choice(who) if r.random() < .4 else w; d = inside(d); text, p = money(r.randrange(2000, 400000), d, .2); invoices[n] = [w, d, p]
            at = next(i for i, l in enumerate(lines) if l[0] == f"INV-{n}"); lines.insert(r.randrange(at + 1, len(lines) + 1), [f"INV-{n}", name(w), day(d), text])
    if on("dates"):
        for _ in range(3): num += r.randrange(1, 9); lines.insert(r.randrange(len(lines)), [f"INV-{num}", name(r.choice(who)), day(later()), plain(r.randrange(2000, 400000))])
    for w, d, p in invoices.values(): owed[w] += p
    free = [n for n in range(1000, 9999) if not any(abs(n - m) < 60 for m in (*invoices, num))]
    def ref(n):
        if not on("references") or r.random() < .45: return f"INV-{n}"
        s = r.choice([f"inv {n}", f"Invoice {n}", f"INV{n}", f"#{n}", f"{n}", f"invoice no. {n}", f"Inv.{n} with thanks", f"payment for {n}", f"order {r.choice(free)} inv {n}", f"PO {r.choice(sorted(invoices))} / INV-{n}"])
        return s
    bank, credits, left = [], [], {n: v[2] for n, v in invoices.items()}
    def take(d, text, p, names, back=False):
        share, odd = divmod(p, len(names))
        for i, n in enumerate(names): q = share + (odd if i == 0 else 0); left[n] -= -q if back else q; owed[invoices[n][0]] -= -q if back else q
    for n in r.sample(sorted(invoices), size * 2 // 3):
        d = inside(invoices[n][1]); full = r.random() < .5; text, p = money(left[n] if full else r.randrange(500, max(501, left[n])), d, .2)
        bank.append((d, ref(n), text)); take(d, text, p, [n])
    for n in r.sample(sorted(invoices), 4):
        d = inside(invoices[n][1]); text, p = money(r.randrange(300, 9000), d, .1); credits.append((d, ref(n), text)); take(d, text, p, [n])
    if on("shared"):
        for _ in range(3):
            m = r.sample(sorted(invoices), r.choice([2, 2, 3])); d = inside(max(invoices[n][1] for n in m)); p = r.randrange(5000, 90000); j = r.choice([" + ", ", ", " and ", " / "])
            take(d, "", p, m); bank.append((d, j.join(f"INV-{n}" if i == 0 or r.random() < .5 else str(n) for i, n in enumerate(m)), plain(p)))
    if on("paid back"):
        for n in r.sample(sorted(invoices), 4): d = inside(invoices[n][1]); p = r.randrange(1000, 60000); s = f"{p / 100:,.2f}"; bank.append((d, ref(n), r.choice([f"({s})", f"-{s}", f"{s} DR"]))); take(d, "", p, [n], True)
    rows = [(d, t, a) for d, t, a in bank]
    if len({(d, "".join(c for c in t.lower() if c.isalnum()), a) for d, t, a in rows}) < len(rows): return None
    if on("repeats"):
        for d, t, a in r.sample([b for b in bank], 3): rows.append((d, r.choice([t, t.lower(), t.replace("-", " "), t.upper(), t + "."]), a))
    if on("dates"):
        for n in r.sample(sorted(invoices), 3): rows.append((later(), ref(n), plain(r.randrange(1000, 50000))))
    for t in ("bank interest", "card fees", "payroll", "rent unit 4", "VAT", "transfer to savings", f"order {r.choice(free)}", "stationery"): rows.append((inside(), t, plain(r.randrange(500, 90000))))
    r.shuffle(rows); rows.sort(key=lambda b: b[0]); credits.sort(key=lambda b: b[0])
    if min(owed.values()) < 0: return None
    files = {"period.txt": f"Month end: {end.day} {end:%B} {end.year}\n", "customers.csv": [["customer"]] + [[w] for w in who], "invoices.csv": [["invoice", "customer", "date", "amount"]] + lines,
        "credits.csv": [["credit", "date", "reference", "amount"]] + [[f"CN-{i + 1}", day(d), t, a] for i, (d, t, a) in enumerate(credits)], "bank.csv": [["date", "reference", "amount"]] + [[day(d), t, a] for d, t, a in rows],
        "rates.csv": [["date", "currency", "pounds"]] + [[d.isoformat(), c, f"{x:.4f}"] for d, c, x in rates]}
    return files, "; ".join(f"{w} {owed[w] / 100:.2f}" for w in who)
