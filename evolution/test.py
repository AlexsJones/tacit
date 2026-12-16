"""Checks of the experiment itself. No model.   usage: test.py"""
import os, sys, tempfile
sys.argv = ["evolve.py", tempfile.mkdtemp(prefix="tacit-test-"), "none"]; import evolve as e
import re
def W(n, code, example=(), sign=None, always=()):
    takes = (re.search(rf"def {n}\((.*?)\)", code) or [0, ""])[1]; return {"op": "word", "name": n, "signature": sign or f"{n}({', '.join(a.strip() + ': Text' for a in takes.split(',') if a.strip())}) -> Text", "always": list(always), "example": list(example), "says": f"prints {n} {{odd}} \"text\"", "code": code, "because": "x"}
P = lambda n, **k: {"op": "waypoint", "name": n, "ask": f"What is {n} {{here}}?", "because": "x", **k}
def refused(edits, what, arm="tacit", L=None, d=None):
    try: e.change(L or e.BASE, edits, arm, d)
    except ValueError as x: assert what in str(x), x; return
    raise AssertionError(f"should have been refused: {edits}")
L = e.change(e.BASE, [W("pence", "def pence(text):\n    return int(float(text.replace(',', '')) * 100)", ["1,2.50"], "pence(text: Text) -> Int"), W("twice", "import words\ndef twice(text):\n    return 2 * words.pence(text)", ["2"], "twice(text: Text) -> Int", ["result == 2 * words.pence(text)"]), P("rows"), P("dates", after=["rows"])], "tacit")
assert [n for _, n in e.parts(L)] == ["rows", "dates", "pence", "twice"]
# What comes out with a part, and what it needs.
assert e.leaves_with(L, "pence") == {"pence", "twice"} and e.needs(L, ["twice"]) == {"twice", "pence"} and e.leaves_with(L, "rows") == {"rows"}
assert e.without(L, ["rows"])["points"][0]["after"] == [] and e.show(e.without(L, [n for _, n in e.parts(L)])) == e.show(e.BASE)
# A rule that is true of the example and of little else. Real authors wrote this one. The word is tried on the whole column its example stands in.
import csv, glob
at = e.book("messy", 0, {"kinds": 8, "size": 50}); back = next(v for r in csv.DictReader(open(f"{at}/bank.csv")) for v in r.values() if v and v[0] in "-(")
money = W("paid", "from decimal import Decimal\ndef paid(s):\n    t = ''.join(c for c in s if c.isdigit() or c == '.')\n    return -Decimal(t) if s.strip()[0] in '-(' else Decimal(t)", [back], "paid(s: Text) -> Money", ["result < 0"])
refused([money], "breaks its own promise", d=at); bad = {}; fine = e.working(e.BASE, [money, W("same", "def same(s):\n    return s", ["x"], "same(s: Text) -> Text")], "tacit", [at], (), bad)
assert [x["name"] for x in fine] == ["same"] and "breaks its own promise" in " ".join(bad.values()), (fine, bad)
refused([W("early", "def early(s):\n    return s", ["x"], "early(s: Text) -> Text", ["early(s) == s"])], "other words as words.NAME")
# Every cut still compiles, and the goal and its check are the same in all of them.
d = e.book("test", 0, {"kinds": 3, "size": 26}); f = f"{e.OUT}/x.tac"
for M in [L, e.BASE, *[e.without(L, [n]) for _, n in e.parts(L)], *[e.keep(L, e.needs(L, [n])) for _, n in e.parts(L)]]:
    e.put(f, e.show(M)); c = e.tacit("check", f); assert c.returncode == 0, c.stdout; assert e.lit(e.RULES, True) in e.show(M) and 'requires printed("python", "word", balances)' in e.show(M)
e.put(f, e.show(L)); p = e.tacit("call", f, "twice", "1,000.50", "--data", d); assert p.stdout.strip() == "200100", p.stdout + p.stderr
p = e.tacit("call", f, "python", "import words; print(words.twice('3'))", "--data", d); assert p.stdout.strip() == "600", p.stdout + p.stderr
# What authors may not do.
refused([P("balances")], "cannot be used"); refused([P("arrive_balances")], "already there"); refused([W("python", "print(1)")], "cannot be used"); refused([W("a", "print(")], "not valid Python"); refused([W("a", "import words\ndef a(): return words.b()")], "do not exist")
refused([W("a", "print(1)")], "must define a function"); refused([W("a", "def a(): return 1\nprint(a())")], "must not run"); refused([W("a", "def a(x): return x")], "must have 1 value"); refused([W("a", "def a(): print(1)")], "must be Text, not None"); refused([W("a", "def a(x): return int(x)", ["b"])], "failed on its example")
# What a word gives back is shown to agents from a real run, and is a real value in their Python.
M = e.change(e.BASE, [W("day", "import datetime\ndef day(s):\n    return datetime.date(*[int(x) for x in s.split('-')])", ["2026-02-03"], "day(s: Text) -> Date")], "tacit"); assert "words.day('2026-02-03') gives datetime.date(2026, 2, 3)" in e.show(M)
e.put(f, e.show(M)); p = e.tacit("call", f, "python", "import words; x = words.day('2025-10-31'); print(x.year + 1, type(x).__name__)", "--data", d); assert p.stdout.strip() == "2026 date", p.stdout + p.stderr
p = e.tacit("call", f, "day", "2025-10-31", "--data", d); assert p.stdout.strip() == "2025-10-31", p.stdout + p.stderr
p = e.tacit("call", f, "python", "import words\nwords.day('x-y')", "--data", d); assert "code, line 2: words.day('x-y')" in p.stdout + p.stderr and "ValueError" in p.stdout + p.stderr and "exec(" not in p.stdout + p.stderr, p.stdout + p.stderr
refused([P("a", checks=["nonsense("])], "does not compile"); refused([P("a", after=["zzz"])], "does not compile"); refused([{"op": "remove", "name": "a"}], "no `a`"); refused([], "no edits"); refused([W("a", "print(1)")], "only edit", "notes")
assert "\\{here\\}" in e.show(e.change(e.BASE, [{"op": "notes", "text": "Try {here} \"now\""}], "notes"))
# Statistics.
R = lambda s: [{"result": "right" if c == "1" else "wrong"} for c in s]
v = e.versus(R("1" * 12 + "0" * 8), R("0" * 12 + "0" * 8)); assert v["gain"] == .6 and v["only first"] == 12 and v["p"] < .001 and e.real(v)
v = e.versus(R("1100"), R("0011")); assert v["gain"] == 0 and v["p"] == 1 and not e.real(v)
v = e.versus(R("0" * 12), R("1" * 12)); assert not e.real(v)
# People's answer never reaches a program or an author.
want = open(f"{d}.want").read().strip(); assert not any(want in open(os.path.join(a, x), errors="replace").read() for a, _, fs in os.walk(d) for x in fs)
r = {"log": "/nowhere", "result": "wrong", "bad": ["Ash & Co"], "book": d}; assert "Ash & Co" in e.story(r) and not any(v in e.story(r) for v in __import__("re").findall(r"\d+\.\d\d", want))
# An author is told how close printed balances are, and never what they should be.
flat = want.replace(";", "\n"); assert "All right" in e.warmer(d, flat) and e.warmer(d, "nothing yet") == "" and want not in e.files(d)
near = __import__("re").sub(r"\d\.\d\d", "9.99" if "9.99" not in want else "8.88", flat, count=1); told = e.warmer(d, near); assert "Wrong for" in told and not __import__("re").search(r"\d+\.\d\d", told)
# One mistake does not cost an author the edits that work, in whatever order they come.
some = [W("big", "import words\ndef big(): return words.a() + 1", sign="big() -> Int"), W("c", "def c(x): return int(x)", ["no"]), W("a", "def a(): return 1", sign="a() -> Int")]; assert [x["name"] for x in e.working(e.BASE, some, "tacit", d)] == ["a", "big"] and e.working(e.BASE, "nonsense", "tacit", d) == []
# A word is held to its signature. The word that spoiled a trial passes its one example, and is refused with the smallest call that shows why.
SPLIT = "from decimal import Decimal, ROUND_HALF_UP\ndef share(amount, among):\n    base = (amount / among).quantize(Decimal('0.01'), rounding=ROUND_HALF_UP)\n    out = [base] * among\n    out[0] += amount - base * among\n    return out"
S = lambda always, code=SPLIT, sign="share(amount: Money, among: Count) -> List<Money>": W("share", code, ["100.00", "3"], sign, always); GOOD = SPLIT.replace("ROUND_HALF_UP)\n    out", "'ROUND_DOWN')\n    out")
refused([S(["sum(result) == amount", "abs(result[0]) >= abs(result[-1])"])], "breaks its own promise. Given amount=Decimal('0.0")
refused([S(["sum(result) = amount"])], "not a Python expression"); refused([S([], sign="share(among: Count, amount: Money) -> List<Money>")], "same order"); refused([S([], sign="")] and [{**S([]), "signature": ""}], "needs a `signature`"); refused([S([], sign="share(amount: Cash, among: Count) -> List<Money>")], "unknown type"); refused([W("one", "def one(x): return x", ["a"], "one(x: bank.nope) -> Text")], "no column nope")
tell = []; e.change(e.BASE, [S(["sum(result) == amount"])], "tacit", d, tell); assert "a penny moved from the first one to the last" in tell[0], tell
tell = []; L = e.change(e.BASE, [S(["len(result) == among", "sum(result) == amount", "abs(result[0]) >= abs(result[-1])"], GOOD)], "tacit", d, tell); assert tell == [], tell
# A waypoint can be answered by a word. Without the word it is asked again, and with it, it stands alone.
ROWS = W("ours", "import csv\ndef ours():\n    return [r['invoice'] for r in csv.DictReader(open('invoices.csv'))]", sign="ours() -> List<invoices.invoice>", always=["len(result) > 0"])
L = e.change(e.BASE, [P("issued", gives="List<Text>", by="ours()"), ROWS], "tacit", d); assert " by ours() " in e.show(L) and e.needs(L, ["issued"]) == {"issued", "ours"} and e.leaves_with(L, "ours") == {"ours"}
M = e.without(L, ["ours"]); e.put(f, e.show(M)); assert [n for _, n in e.parts(M)] == ["issued"] and " by " not in e.show(M).split("agent")[1] and e.tacit("check", f).returncode == 0
refused([P("issued", gives="Money", by="ours()"), ROWS], "gives List<invoices.invoice>"); refused([P("issued", by="nothing()")], "does not exist")
# Trails. Only completely right outcomes lay one, over every branch, on the same books, and it fades.
for n, some in (("t-none", []), ("t-good", [W("good", "def good(): return 'g'")]), ("t-idle", [W("idle", "def idle(): return 'i'")]), ("t-both", [W("good", "def good(): return 'g'"), W("idle", "def idle(): return 'i'")]), ("t-calls", [W("good", "def good(): return 'g'"), W("top", "import words\ndef top(): return words.good()")])):
    e.put(f"{e.OUT}/nodes/{n}.json", e.json.dumps({"node": n, "parent": None, "edits": [], "language": e.change(e.BASE, some, "tacit", d) if some else e.BASE}))
RS = lambda s: [{"book": str(i), "result": {"1": "right", "0": "wrong", "-": "stopped"}[c], "near": .9} for i, c in enumerate(s)]
rs = {"t-none": RS("0100-010"), "t-good": RS("11110110"), "t-idle": RS("01000-10"), "t-both": RS("1110111-")}; tr = e.lay({}, rs, 1); by = {x["name"]: x for x in tr.values()}
assert by["good"]["with"] == [12, 16] and by["good"]["without"] == [4, 16] and abs(by["good"]["strength"] - 4 / 12) < 1e-9 and by["idle"]["strength"] <= 0, by
assert [x["name"] for x in e.strongest(tr)] == ["good"]; was = by["good"]["strength"]; e.lay(tr, {"t-none": RS("00")}, 2); assert 0 < by["good"]["strength"] < was; [e.lay(tr, {"t-none": RS("00")}, g) for g in range(3, 12)]; assert not e.strongest(tr)
# A part nobody could be compared without has no trail, and a near miss lays none.
assert not e.strongest(e.lay({}, {"t-good": RS("1111")}, 1)) and not e.strongest(e.lay({}, {"t-none": RS("0000"), "t-good": RS("0000")}, 1))
# An author is shown the part, and takes it exactly, with what it needs. Only a trail that was shown can be taken.
tr = e.strongest(e.lay({}, {"t-none": RS("0000"), "t-calls": RS("1111")}, 1)); assert "It needs good" in e.signs(e.BASE, [x for x in tr if x["name"] == "top"]) and "def top()" in e.signs(e.BASE, tr)
K = e.change(e.BASE, [{"op": "take", "name": "top", "because": "x"}], "trails", d, None, tr); assert {n for _, n in e.parts(K)} == {"top", "good"} and e.mark(K, "word", "top") == e.mark(e.lang("t-calls"), "word", "top"); assert "in your language already" in e.signs(K, tr)
try: e.change(e.BASE, [{"op": "take", "name": "top"}], "trails", d); raise AssertionError("taken without a trail")
except ValueError as x: assert "no trail of `top`" in str(x)
print("all checks passed")
