# Tries what a word promises on many awkward values, with no model. Then it damages what the word gave, to see whether any rule would have noticed.
# Arguments: the word's name, calls to start from (as JSON), how many to try. It prints JSON.
import words, sys, json, random, copy, time, os, csv, datetime, re
from decimal import Decimal
name, start, most = sys.argv[1], json.loads(sys.argv[2]), int(sys.argv[3]); takes, sig, judged = words._signed[name]; words._trying.append(1); r = random.Random(name)
P = lambda s: Decimal(s)
MONEY = [P(x) for x in ("0.00", "0.01", "0.02", "0.05", "0.10", "1.00", "10.00", "100.00", "99.99", "587.55", "389.12", "1234.56", "-0.01", "-0.05", "-100.00", "-389.12")]
INTS = [1, 2, 3, 4, 5, 6, 7, 10, 0, -1]
DAYS = [datetime.date(*d) for d in ((2026, 1, 1), (2026, 1, 31), (2026, 2, 28), (2024, 2, 29), (2025, 12, 31), (2026, 3, 1), (2026, 4, 5), (2026, 5, 4), (2025, 10, 31))]
tables = {}
def table(f):
    if f not in tables:
        with open(f"{f}.csv", newline="") as h: tables[f] = list(csv.DictReader(h))
    return tables[f]
here = sorted(f[:-4] for f in os.listdir(".") if f.endswith(".csv"))
# Plain Text says nothing about where values come from. But if a call to start from uses a value that stands in a file, then every value in that column can be tried, and in columns of the same name.
like = {}
for i, (n, t) in enumerate(zip(takes, sig["takes"])):
    if t != "Text": continue
    cols = {c for g in start for f in here for row in table(f) for c, v in row.items() if v and v == str(g[i])}; like[n] = [(f, c) for f in here for c in (table(f)[0] if table(f) else {}) if c in cols]
def messy(s): return r.choice([s, s.upper(), s.lower(), f" {s} ", s.replace(" ", "  ")])
def value(t, n, row, i):
    """One awkward value of a type. Values from one file come from one row, mostly, as they would in use."""
    m = re.fullmatch(r"(List|Map)<(.+)>", t)
    if m: k = r.choice([0, 1, 2, 3, 3, 5]); v = [value(m[2], n, {}, i) for _ in range(k)]; return v if m[1] == "List" else {f"k{j}": x for j, x in enumerate(v)}
    if t == "Money": return r.choice(MONEY) if r.random() < .5 else P(r.randrange(-50000, 500000)) / 100
    if t == "Int": return r.choice(INTS) if r.random() < .8 else r.randrange(0, 5000)
    if t == "Count": return r.choice(INTS[:8]) if r.random() < .9 else r.randrange(1, 60)
    if t == "Date": return r.choice(DAYS) if r.random() < .5 else datetime.date(2025, 1, 1) + datetime.timedelta(r.randrange(730))
    if t == "Bool": return r.random() < .5
    if t == "Table": rows = [dict(x) for x in table(n if n in here else r.choice(here))]; r.shuffle(rows); rows = rows[:r.choice([0, 1, 2, 5, len(rows)])]; return rows + rows[:r.choice([0, 0, 1])]
    if t.startswith('"'): return r.choice(json.loads("[" + t.replace('" | "', '", "') + "]"))
    if "." in t:
        f, c = t.split(".", 1); words._column(t); rows = table(f)
        if not rows: return ""
        if f not in row or r.random() < .1: row[f] = r.randrange(len(rows))
        return rows[row[f]][c] or ""
    if like.get(n) and r.random() < .9:
        f, c = r.choice([x for x in like[n] if x[0] in row] or like[n]); rows = table(f); row.setdefault(f, r.randrange(len(rows))); return rows[row[f]][c] or ""
    return messy(r.choice([g[i] for g in start])) if start else None
out = {"word": name, "tried": 0, "gave": 0, "failed": [], "broke": None, "unnoticed": [], "noticed": [], "notes": []}
types = sig["takes"]
try: [words._column(c) for t in (*types, sig["gives"]) for c in re.findall(r"\w+\.\w+", t) if not t.startswith('"')]
except LookupError as e: print(json.dumps({**out, "error": f"{name}: {e}"})); sys.exit(0)
seen, good, broke, failed = set(), [], [], {}; end = time.time() + 12
if start and any(t == "Text" and not like[n] for n, t in zip(takes, types)): out["notes"].append("plain Text was only tried on the value given to start from, which is in no file. Use a value that stands in a file, or write the type as a column, like bank.reference")
if not start and any(t == "Text" for t in types): out["notes"].append("a value that is plain Text can only be tried with a call to start from. Written as a column, like bank.reference, every value there can be tried")
else:
    for k in range(most * 4):
        if out["tried"] >= most or time.time() > end or k > 60 and out["tried"] < k / 12: break
        row = {}; given = list(start[k]) if k < len(start) else [value(t, n, row, i) for i, (n, t) in enumerate(zip(takes, types))]; key = repr(given)
        if key in seen: continue
        seen.add(key); out["tried"] += 1
        try:
            got = judged(*copy.deepcopy(given))
            if out["tried"] <= 20 and judged(*copy.deepcopy(given))[1] != got[1]: broke.append((got[0], got[1], "the same call gives the same result")); continue
        except words._Broke as e: failed.setdefault("a word it uses broke its own rule", []).append((given, str(e).split("\n")[1][:400])); continue
        except SystemExit: failed.setdefault("SystemExit", []).append((given, "it tried to stop the program")); continue
        except Exception as e: failed.setdefault(type(e).__name__, []).append((given, str(e))); continue
        (broke if got[2] else good).append(got)
        if not got[2]: out["gave"] += 1
small = lambda x: (len(repr(x)), repr(x))
def call(v): return words._show(takes, v)
if broke: b = min(broke, key=lambda b: small(b[0])); out["broke"] = {"given": call(b[0]), "gave": repr(b[1])[:300], "rule": b[2], "times": len(broke)}
for k, v in failed.items(): g = min(v, key=lambda x: small(x[0])); out["failed"].append({"why": f"{k}: {g[1]}"[:400], "given": call(g[0]), "times": len(v)})
out["failed"].sort(key=lambda f: -f["times"])
# Damage every result in the ways a wrong word would. A rule that never notices is not protecting anyone.
def damage(t, v, other):
    m = re.fullmatch(r"(List|Map)<(.+)>", t)
    yield "it were the answer to a different question", copy.deepcopy(other)
    if t == "Money": yield "it were a penny more", v + P("0.01"); yield "it were a penny less", v - P("0.01"); yield "plus and minus were swapped", -v
    if t in ("Int", "Count"): yield "it were one more", v + 1; yield "it were one less", v - 1
    if t == "Bool": yield "true and false were swapped", not v
    if t == "Date":
        yield "it were a day later", v + datetime.timedelta(1)
        if v.day <= 12: yield "the day and the month were swapped", v.replace(month=v.day, day=v.month)
    if t == "Text" or "." in t and not m: yield "it were empty", ""
    if t == "Table" or m and m[1] == "List":
        if v: yield "the last one were missing", v[:-1]; yield "the first one were there twice", v[:1] + v
        if len(v) > 1: yield "the order were reversed", v[::-1]
        if v and m and m[2] in ("Money", "Int", "Count"):
            for w, x in damage(m[2], v[0], v[0]):
                if "different" not in w: yield w.replace("it were", "the first one were").replace("plus", "in the first one, plus"), [x] + v[1:]
        if len(v) > 1 and m and m[2] == "Money": yield "a penny moved from the first one to the last", [v[0] - P("0.01"), *v[1:-1], v[-1] + P("0.01")]
    if m and m[1] == "Map" and v:
        k = sorted(v)[0]; yield "one of them were missing", {a: b for a, b in v.items() if a != k}
        for w, x in damage(m[2], v[k], v[k]):
            if "different" not in w: yield w.replace("it were", "one of them were").replace("plus", "in one of them, plus"), {**v, k: x}
spotted = {}
some = good if len(good) <= 80 else r.sample(good, 80)
for given, v, _ in some:
    for what, bad in damage(sig["gives"], v, r.choice(some)[1]):
        if bad == v: continue
        try: words._as(sig["gives"], bad, "x", True); saw = bool(words._broken(sig, takes, given, bad))
        except Exception: saw = True
        spotted.setdefault(what, [0, 0])[0 if saw else 1] += 1
out["noticed"] = [w for w, (a, b) in spotted.items() if a]; out["unnoticed"] = [w for w, (a, b) in spotted.items() if not a]
print(json.dumps(out, ensure_ascii=False))
