"""Checks of the experiment itself. No model.   usage: test.py"""
import os, sys, tempfile
sys.argv = ["evolve.py", tempfile.mkdtemp(prefix="tacit-test-"), "none"]; import evolve as e
W = lambda n, code, example=(): {"op": "word", "name": n, "example": list(example), "says": f"prints {n} {{odd}} \"text\"", "code": code, "because": "x"}
P = lambda n, **k: {"op": "waypoint", "name": n, "ask": f"What is {n} {{here}}?", "because": "x", **k}
def refused(edits, what, arm="tacit", L=None):
    try: e.change(L or e.BASE, edits, arm)
    except ValueError as x: assert what in str(x), x; return
    raise AssertionError(f"should have been refused: {edits}")
L = e.change(e.BASE, [W("pence", "def pence(text):\n    return int(float(text.replace(',', '')) * 100)", ["1,2.50"]), W("twice", "import words\ndef twice(text):\n    return 2 * words.pence(text)", ["2"]), P("rows"), P("dates", after=["rows"])], "tacit")
assert [n for _, n in e.parts(L)] == ["rows", "dates", "pence", "twice"]
# What comes out with a part, and what it needs.
assert e.leaves_with(L, "pence") == {"pence", "twice"} and e.needs(L, ["twice"]) == {"twice", "pence"} and e.leaves_with(L, "rows") == {"rows"}
assert e.without(L, ["rows"])["points"][0]["after"] == [] and e.show(e.without(L, [n for _, n in e.parts(L)])) == e.show(e.BASE)
# Every cut still compiles, and the goal and its check are the same in all of them.
d = e.book("test", 0, {"kinds": 3, "size": 26}); f = f"{e.OUT}/x.tac"
for M in [L, e.BASE, *[e.without(L, [n]) for _, n in e.parts(L)], *[e.keep(L, e.needs(L, [n])) for _, n in e.parts(L)]]:
    e.put(f, e.show(M)); c = e.tacit("check", f); assert c.returncode == 0, c.stdout; assert e.lit(e.RULES, True) in e.show(M) and 'requires printed("python", "word", balances)' in e.show(M)
e.put(f, e.show(L)); p = e.tacit("call", f, "twice", "1,000.50", "--data", d); assert p.stdout.strip() == "200100", p.stdout + p.stderr
p = e.tacit("call", f, "python", "import words; print(words.twice('3'))", "--data", d); assert p.stdout.strip() == "600", p.stdout + p.stderr
# What authors may not do.
refused([P("balances")], "cannot be used"); refused([P("arrive_balances")], "already there"); refused([W("python", "print(1)")], "cannot be used"); refused([W("a", "print(")], "not valid Python"); refused([W("a", "import words\ndef a(): return words.b()")], "do not exist")
refused([W("a", "print(1)")], "must define a function"); refused([W("a", "def a(): return 1\nprint(a())")], "must not run"); refused([W("a", "def a(x): return x")], "must have 1 value"); refused([W("a", "def a(): print(1)")], "gave back None"); refused([W("a", "def a(x): return int(x)", ["b"])], "failed on its example")
# What a word gives back is shown to agents from a real run, and is a real value in their Python.
M = e.change(e.BASE, [W("day", "def day(s):\n    return tuple(int(x) for x in s.split('-'))", ["2026-02-03"])], "tacit"); assert "words.day('2026-02-03') gives (2026, 2, 3)" in e.show(M)
e.put(f, e.show(M)); p = e.tacit("call", f, "python", "import words; y, m, d = words.day('2025-10-31'); print(y + 1, type(y).__name__)", "--data", d); assert p.stdout.strip() == "2026 int", p.stdout + p.stderr
p = e.tacit("call", f, "day", "2025-10-31", "--data", d); assert p.stdout.strip() == "(2025, 10, 31)", p.stdout + p.stderr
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
some = [W("big", "import words\ndef big(): return words.a() + 1"), W("c", "def c(x): return int(x)", ["no"]), W("a", "def a(): return 1")]; assert [x["name"] for x in e.working(e.BASE, some, "tacit", d)] == ["a", "big"] and e.working(e.BASE, "nonsense", "tacit", d) == []
print("all checks passed")
