"""Cases for three different kinds of problem. usage: make.py OUT COUNT SEED [repair modules to skip]   answers go to OUT/answers, cases to OUT/cases"""
import csv, json, os, random, subprocess, sys
from modules import M
out, count, seed, skip = sys.argv[1], int(sys.argv[2]), int(sys.argv[3]), int(sys.argv[4]) if len(sys.argv) > 4 else 0
def put(path, text): os.makedirs(os.path.dirname(path), exist_ok=True); open(path, "w").write(text)
def value(src, call): scope = {}; exec(src, scope); return eval(call, scope)
CHECK = '''import sys
sys.path.insert(0, ".")
import code_under_test as c

bad = 0
for call, want in %s:
    try:
        got = eval("c." + call)
    except Exception as e:
        got = type(e).__name__
    if got != want:
        bad += 1
        print(f"FAILED {call}: got {got!r}, wanted {want!r}")
print("all passed" if bad == 0 else f"{bad} failed")
'''
def repair(d, a, i, r):
    name, src, right, wrong, seen, hidden = M[skip + i]
    put(f"{d}/code_under_test.py", src.replace(right, wrong))
    pairs = lambda calls: "[\n" + "".join(f"    ({c!r}, {value(src, c)!r}),\n" for c in calls) + "]"
    put(f"{d}/check.py", CHECK % pairs(seen))
    put(f"{a}/hidden.py", CHECK % pairs(seen + hidden))
    broken = src.replace(right, wrong)
    assert any(value_or(broken, c) != value(src, c) for c in seen), name
def value_or(s, c):
    try: return value(s, c)
    except Exception as e: return type(e).__name__
def reconcile(d, a, i, r):
    people = r.sample(["Harlow Dairy", "Penn & Sons", "Oak Street Cafe", "Lumen Press", "Tidewater Boats", "Marsh Vets", "Quill Books", "Copper Kettle", "Fernhill School", "Northgate Garage", "Bright Cycles", "Dove Florist"], 12)
    ids = r.sample(range(1001, 1099), 12)
    money = [r.randrange(2000, 240000) / 100 for _ in ids]
    unpaid, part = r.sample(range(12), 4), None
    part = unpaid.pop()
    inv = [["invoice", "customer", "amount", "issued"]] + [[f"INV-{n}", p, f"{m:,.2f}", f"2026-{r.randint(1, 9):02}-{r.randint(1, 28):02}"] for n, p, m in zip(ids, people, money)]
    pay, owed = [], 0
    for k, (n, p, m) in enumerate(zip(ids, people, money)):
        if k in unpaid: owed += round(m * 100); continue
        got = round(m * 100)
        if k == part: got = got // 2; owed += round(m * 100) - got
        ref = r.choice([f"INV-{n}", f"inv {n}", f"Invoice {n}", f"INV{n}", f"payment for inv-{n}"])
        pay.append([f"{r.randint(1, 28)}/{r.randint(10, 12)}/2026", ref, f"£{got / 100:,.2f}" if r.random() < .5 else f"{got / 100:.2f}"])
    pay.append([f"{r.randint(1, 28)}/11/2026", r.choice(["bank interest", "refund from supplier", "card settlement"]), f"{r.randrange(500, 9000) / 100:.2f}"])
    r.shuffle(pay)
    for f, rows in [("invoices.csv", inv), ("payments.csv", [["date", "reference", "received"]] + pay)]:
        os.makedirs(d, exist_ok=True); csv.writer(open(f"{d}/{f}", "w", newline=""), lineterminator="\n").writerows(rows)
    put(f"{a}/want.json", json.dumps({"answer": f"{owed / 100:.2f}"}))
def diagnose(d, a, i, r):
    here = os.path.dirname(os.path.abspath(__file__)); t = f"{out}/tmp"
    subprocess.run([sys.executable, f"{here}/../make.py", t, "1", str(seed * 1000 + i), f"{t}/answers"], check=True, capture_output=True)
    case = next(x for x in sorted(os.listdir(t)) if x != "answers")
    os.makedirs(os.path.dirname(d), exist_ok=True); os.rename(f"{t}/{case}", d)
    f = next(os.path.join(p, x) for p, _, fs in os.walk(f"{t}/answers") for x in fs)
    put(f"{a}/want.json", json.dumps({"answer": json.load(open(f))["owner"]})); subprocess.run(["rm", "-r", t])
for kind in (repair, reconcile, diagnose):
    for i in range(count): kind(f"{out}/cases/{kind.__name__}/{i:02}", f"{out}/answers/{kind.__name__}/{i:02}", i, random.Random(f"{kind.__name__}{seed}/{i}"))
