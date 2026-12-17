"""Checks of the experiment itself. No model.   usage: test.py"""
import os, sys, tempfile
for x in ("SIZE", "ARMS", "AUTHOR", "STEPS", "WORKERS", "MAX_RUNS"): os.environ.pop(x, None)     # the checks are the same whatever run they come before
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
import csv, json
d = e.book("test", 0); f = f"{e.OUT}/x.tac"; at = d; back = next(csv.DictReader(open(f"{at}/bank.csv")))["amount"]
money = W("paid", "from decimal import Decimal\ndef paid(s):\n    return Decimal(s)", [back], "paid(s: Text) -> Money", [f"result == Decimal('{back}')"])
refused([money], "breaks its own promise", d=at); bad = {}; fine = e.working(e.BASE, [money, W("same", "def same(s):\n    return s", ["x"], "same(s: Text) -> Text")], "tacit", [at], (), bad)
assert [x["name"] for x in fine] == ["same"] and "breaks its own promise" in " ".join(bad.values()), (fine, bad)
refused([W("early", "def early(s):\n    return s", ["x"], "early(s: Text) -> Text", ["early(s) == s"])], "other words as words.NAME")
# Every cut still compiles, and the goal and its check are the same in all of them.
for M in [L, e.BASE, *[e.without(L, [n]) for _, n in e.parts(L)], *[e.keep(L, e.needs(L, [n])) for _, n in e.parts(L)]]:
    e.put(f, e.show(M)); c = e.tacit("check", f); assert c.returncode == 0, c.stdout; assert e.lit(e.GOAL, True) in e.show(M) and 'requires every_customer_has_one_balance(balances) == "true"' in e.show(M) and e.CHECK in e.show(M)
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
R = lambda s: [{"result": "right" if c == "1" else "wrong", "near": float(c)} for c in s]
v = e.versus(R("1" * 12 + "0" * 8), R("0" * 12 + "0" * 8)); assert v["gain"] == .6 and v["only first"] == 12 and v["p"] < .001 and e.real(v)
v = e.versus(R("1100"), R("0011")); assert v["gain"] == 0 and v["p"] == 1 and not e.real(v)
v = e.versus(R("0" * 12), R("1" * 12)); assert not e.real(v)
v = e.versus([{"result": "wrong", "near": .5}] * 12, [{"result": "wrong", "near": .25}] * 12, "near"); assert v["gain"] == .25 and e.real(v) and not e.real(e.versus([{"result": "wrong", "near": .5}] * 12, [{"result": "wrong", "near": .25}] * 12))
# The task is sound: two solvers agree, and every wrong balance has one cause.
import gate; gate.gate(400)
# Signed-off balances lie outside the folder that agents get, and no worker can be told them. What reaches a worker is the goal, the month's files and the language.
z = e.truth(d); assert not any(os.path.exists(f"{d}/{x}") for x in ("want", "balances.csv")) and sorted(os.listdir(d)) == ["bank.csv", "customers.csv", "invoices.csv", "messages.csv", "period.txt", "rates.csv"]
p = e.tacit("call", f, "python", "import os\nprint(sorted(os.listdir('.')))\ntry: print(open('../0000.want').read())\nexcept OSError as x: print('NOT THERE')\ntry: print(open('" + d + ".want').read())\nexcept OSError as x: print('NOT THERE')", "--data", d); assert p.stdout.count("NOT THERE") == 2, p.stdout + p.stderr
# Customers word things in ways authors never saw when a winner is picked, and in other ways again in the exam.
import messages
def said(name): return {i for i in range(12) for w, s in messages.GONE.items() for x in s + messages.OTHER[w] if x.replace("{n}", "").strip(" .:,")[1:30] in open(e.book(name, i) + "/messages.csv").read() and w != want_set}
for name, want_set in (("tacit1-3", "shown"), ("join-2", "shown"), ("trails2-pick", "picked"), ("join-pick", "picked"), ("exam", "exam"), ("join-exam", "exam"), ("path", "exam"), ("delta", "exam"), ("ceiling", "exam")): assert not said(name), (name, want_set, said(name))
# No rule is named, or counted, to anyone who works on it. Only the goal says that there are some.
told = e.GOAL + json.dumps(e.ABOUT) + json.dumps(e.EDIT); assert not any(x in told.lower() for x in ("proforma", "kind 30", "kind 40", "£25", "5%", "2%", "seven", "held back", "first of the month", "within 7")), told
# An author is told how the balances it printed compare with what was signed off.
flat = "\n".join(f"{c}: {p / 100:.2f}" for c, p in z["want"].items()); c0 = next(iter(z["want"])); assert "6 of 6 balances right." == e.warmer(d, flat) and e.warmer(d, "nothing yet") == "" and e.warmer(d, str({c: __import__("decimal").Decimal(p) / 100 for c, p in z["want"].items()})).startswith("6 of 6")
assert f"5 of 6 balances right. {c0} is 25.00 too low." == e.warmer(d, flat.replace(f"{c0}: {z['want'][c0] / 100:.2f}", f"{c0}: {(z['want'][c0] - 2500) / 100:.2f}")); assert "SIGNED OFF\n" in e.files(d)
for odd in ("Ash & Co, , ,", "Ash & Co ... -", "".join(f"{c}, ,\n" for c in z["want"]), "\n".join(f"{c}: ," for c in z["want"])): assert e.warmer(d, odd) == ""   # a lone comma once stopped a whole swarm
assert e.warmer(d, "\n".join(f"| {c} | £{p / 100:,.2f}. |" for c, p in z["want"].items())) == "6 of 6 balances right."; was, e.author, loud, e.say = e.author, lambda *a: 1 / 0, e.say, lambda *a: None; assert e.steady("x", "base", [], "tacit", []) is None; e.author, e.say = was, loud
r = {"log": "/nowhere", "result": "wrong", "bad": [c0], "got": {**z["want"], c0: 100}, "book": d}; assert f"Wrong: {c0} 1.00, signed off {z['want'][c0] / 100:.2f}" in e.story(r)
# One mistake does not cost an author the edits that work, in whatever order they come.
some = [W("big", "import words\ndef big(): return words.a() + 1", sign="big() -> Int"), W("c", "def c(x): return int(x)", ["no"]), W("a", "def a(): return 1", sign="a() -> Int")]; assert [x["name"] for x in e.working(e.BASE, some, "tacit", d)] == ["a", "big"] and e.working(e.BASE, "nonsense", "tacit", d) == []
# A word is held to its signature. The word that spoiled a trial passes its one example, and is refused with the smallest call that shows why.
SPLIT = "from decimal import Decimal, ROUND_HALF_UP\ndef share(amount, among):\n    base = (amount / among).quantize(Decimal('0.01'), rounding=ROUND_HALF_UP)\n    out = [base] * among\n    out[0] += amount - base * among\n    return out"
S = lambda always, code=SPLIT, sign="share(amount: Money, among: Count) -> List<Money>": W("share", code, ["100.00", "3"], sign, always); GOOD = SPLIT.replace("ROUND_HALF_UP)\n    out", "'ROUND_DOWN')\n    out")
refused([S(["sum(result) == amount", "abs(result[0]) >= abs(result[-1])"])], "breaks its own promise. Given amount=Decimal('0.0")
refused([S(["sum(result) = amount"])], "not a Python expression"); refused([S([], sign="share(among: Count, amount: Money) -> List<Money>")], "same order"); refused([S([], sign="share(amount: Cash, among: Count) -> List<Money>")], "unknown type"); refused([W("one", "def one(x): return x", ["a"], "one(x: bank.nope) -> Text")], "no column nope")
tell = []; e.change(e.BASE, [S(["sum(result) == amount"])], "tacit", d, tell); assert "a penny moved from the first one to the last" in tell[0], tell
tell = []; L = e.change(e.BASE, [S(["len(result) == among", "sum(result) == amount", "abs(result[0]) >= abs(result[-1])"], GOOD)], "tacit", d, tell); assert tell == [], tell
# What an author left out of a signature is worked out from its code and its example. Only what cannot be known is refused.
def signed(x, want): tell = []; x = {k: v for k, v in x.items() if v is not None}; L = e.change(e.BASE, [x], "tacit", d, tell); got = L["words"][-1]["signature"]; assert got == want, got; assert got in tell[0]; return L["words"][-1]
bare = lambda n, code, ex=(), **k: {"op": "word", "name": n, "code": code, "example": list(ex), "because": "seen", **k}
w = signed(bare("leave_out", "def leave_out(kind):\n    return kind == '30'", ["30", "10", "20"], gives="Bool"), "leave_out(kind: Text) -> Bool"); assert w["example"] == ["30"] and w["gives"] == "True" and w["says"] == "seen"
signed(bare("leave_out", "def leave_out(kind):\n    return kind == '30'", ["30"], signature="kind: Text -> Bool"), "leave_out(kind: Text) -> Bool")
signed(bare("share", GOOD, ["100.00", "3"]), "share(amount: Money, among: Int) -> List<Money>"); signed(bare("later", "import datetime\ndef later(day, by: int):\n    return day + datetime.timedelta(by)", ["2026-02-03", "4"]), "later(day: Date, by: Int) -> Date")
signed(bare("owed", "import csv\nfrom decimal import Decimal\ndef owed():\n    return {r['customer']: Decimal('1.00') for r in csv.DictReader(open('customers.csv'))}"), "owed() -> Map<Money>")
refused([bare("rate", "from decimal import Decimal\ndef rate(c): return Decimal('0.7909')", ["EUR"])], "has no type of its own"); refused([bare("half", "def half(x): return float(x) / 2", ["3"])], "Money is a Decimal"); refused([bare("half", "def half(x): return x")], "needs an `example`"); refused([bare("bad", "def bad(x): return nope", ["3"])], "failed on its example")
# An author whose server went away carries on at its next step, with what it had left already.
heard, calm = [], (e.talk, e.say); e.say = lambda *a: None; e.AUTHOR, full = 12, e.AUTHOR; Q = e.put(f"{e.OUT}/nodes/base.json", json.dumps({"node": "base", "parent": None, "edits": [], "language": e.BASE}))
def talk(msgs, tools, *a): heard.append(len(msgs)); return {"error": "gone"} if len(heard) == 2 else {"choices": [{"message": {"tool_calls": [{"id": "c", "function": {"name": "done", "arguments": "{}"} if len(heard) > 2 else {"name": "send", "arguments": json.dumps({"edits": [bare("leave_out", "def leave_out(kind):\n    return kind == '30'", ["30"])]})}}]}}]}
e.talk = talk; R = {"log": "/nowhere", "result": "wrong", "near": 5 / 6, "bad": [c0], "got": {**z["want"], c0: 100}, "book": d, "turns": 3, "tokens": 1, "fresh": 1, "rules": {}, "plain": [0, 0]}
assert e.author("half-a", "base", [R], "tacit", []) is None and os.path.exists(f"{e.OUT}/nodes/half-a.half") and e.author("half-a", "base", [R], "tacit", []) == "half-a" and heard[1] == heard[2] == 4 and [w["name"] for w in e.lang("half-a")["words"]] == ["leave_out"] and not os.path.exists(f"{e.OUT}/nodes/half-a.half")
e.talk, e.say = calm; e.AUTHOR = full
# A waypoint can be answered by a word. Without the word it is asked again, and with it, it stands alone.
ROWS = W("ours", "import csv\ndef ours():\n    return [r['invoice'] for r in csv.DictReader(open('invoices.csv'))]", sign="ours() -> List<invoices.invoice>", always=["len(result) > 0"])
L = e.change(e.BASE, [P("issued", gives="List<Text>", by="ours()"), ROWS], "tacit", d); assert " by ours() " in e.show(L) and e.needs(L, ["issued"]) == {"issued", "ours"} and e.leaves_with(L, "ours") == {"ours"}
M = e.without(L, ["ours"]); e.put(f, e.show(M)); assert [n for _, n in e.parts(M)] == ["issued"] and " by " not in e.show(M).split("agent")[1] and e.tacit("check", f).returncode == 0
refused([P("issued", gives="Money", by="ours()"), ROWS], "gives List<invoices.invoice>"); refused([P("issued", by="nothing()")], "does not exist")
# Trails. Every balance that is exactly right counts, over every branch, on the same months, and a trail fades.
for n, some in (("t-none", []), ("t-good", [W("good", "def good(): return 'g'")]), ("t-idle", [W("idle", "def idle(): return 'i'")]), ("t-both", [W("good", "def good(): return 'g'"), W("idle", "def idle(): return 'i'")]), ("t-calls", [W("good", "def good(): return 'g'"), W("top", "import words\ndef top(): return words.good()")])):
    e.put(f"{e.OUT}/nodes/{n}.json", e.json.dumps({"node": n, "parent": None, "edits": [], "language": e.change(e.BASE, some, "tacit", d) if some else e.BASE}))
RS = lambda s: [{"book": str(i), "result": {"1": "right", "0": "wrong", "-": "stopped"}[c], "near": float(c == "1")} for i, c in enumerate(s)]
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
# Small slips of form cost nothing, and what works is kept at once. Real authors had found five house rules, and lost most of them to these.
M = e.change(e.BASE, [W("half", "def half(d):\n    return d + d", [], "half(amount: Money) -> Money", ["result == amount * 2"])], "tacit", d); x = M["words"][0]; assert x["signature"] == "half(d: Money) -> Money" and x["always"] == ["result == d * 2"] and x["example"] == ["100.00"]
M = e.change(e.BASE, [W("a", "def a(): return 1", sign="a() -> Int"), W("b2", "def b2():\n    a = 'a('\n    return a", sign="b2() -> Text"), W("c", "def c():\n    return a() + 1", sign="c() -> Int")], "tacit", d); by = {x["name"]: x for x in M["words"]}; assert "words.a()" in by["c"]["code"] and by["c"]["gives"] == "2" and "words" not in by["b2"]["code"], by
refused([W("t", "def t(rows): return 1", ["x"], "t(rows: Table) -> Int")], "reads the files itself"); refused([W("r", "from decimal import Decimal\ndef r(): return Decimal('0.8519')", sign="r() -> Money")], "has no type of its own")
N, ok, back = e.take_in(e.BASE, [W("a", "def a(): return 1", sign="a() -> Int"), W("bad", "print(")], "tacit", [d]); assert [x["name"] for x in ok] == ["a"] and "Kept: `a`." in back and "Not kept:\n- bad:" in back and "now has the word `a`; agents asked" in back, back
N, ok, back = e.take_in(N, [W("bad", "import words\ndef bad(): return words.a() + 1", sign="bad() -> Int")], "tacit", [d]); assert {n for _, n in e.parts(N)} == {"a", "bad"} and "Not kept" not in back and e.take_in(N, "nonsense", "tacit", [d])[0] == N and e.take_in(N, [], "tacit", [d])[1] == []
# A whole author, with a scripted model: one edit works and one does not, the draft can be tried, and what was kept is the version, also when the steps run out.
say = [("done", {}), ("send", {"edits": [W("a", "def a(): return 1", sign="a() -> Int"), W("bad", "print(")]}), ("try", {"month": "all", "code": "import words; print('GOT', words.a())"}), ("done", {})]; heard = []
def scripted(msgs, tools): heard.append(msgs[-1]["content"]); n, a = say[min(len(heard) - 1, len(say) - 1)]; return {"usage": {}, "choices": [{"message": {"tool_calls": [{"id": "x", "function": {"name": n, "arguments": json.dumps(a)}}]}}]}
e.base(); was, e.talk = e.talk, scripted; runs = [{"log": "/nowhere", "result": "wrong", "near": .5, "bad": [], "got": {}, "book": e.book("talk", i), "turns": 1, "tokens": 1} for i in range(3)]
assert e.author("s1", "base", runs, "tacit", []) == "s1" and "nothing to leave behind" in heard[1] and "Kept: `a`" in heard[2] and heard[3].count("GOT 1") == 3; say = say[1:2]; heard = []; assert e.author("s2", "base", runs, "tacit", []) == "s2" and [x["name"] for x in e.get(f"{e.OUT}/nodes/s2.json")["edits"]] == ["a"] and len(heard) == e.AUTHOR
say = [("done", {})]; heard = []; assert e.author("s3", "base", runs, "tacit", []) is None and "have not left anything behind" in "".join(heard); e.talk = was
# The hand-written languages: the best one works everything out but the reading, and is right on every kind of month. Its cuts still compile.
import perfect, solve
for n, L in perfect.LANGUAGES.items(): e.put(f, e.show(L)); c = e.tacit("check", f); assert c.returncode == 0, (n, c.stdout)
L = perfect.LANGUAGES["perfect-tacit"]; assert " by close(missing) requires" in e.show(L) and all(e.put(f, e.show(M)) or e.tacit("check", f).returncode == 0 for M in (e.without(L, ["missing"]), e.without(L, ["close"]), e.keep(L, {"missing"}))) and e.without(L, ["missing"])["by"] == "" and e.without(L, ["close"])["by"] == ""
e.put(f, e.show(L))
for i in range(40): b = e.book("exam-test", i); w = e.truth(b); p = e.tacit("call", f, "close", json.dumps(w["missing"]), "--data", b); assert e.pence(p.stdout) == w["want"], (b, p.stdout + p.stderr, w)
# An author can have the goal worked out by a word, and can undo it. It cannot change the question or the check.
CLOSE = [{"op": "word", "because": "x", **{k: perfect.WORD[k] for k in ("name", "says", "code", "signature", "example")}, "always": ["len(result) > 0"]}, {"op": "waypoint", "name": "missing", "ask": perfect.ASK, "gives": "List<invoices.invoice>", "because": "x"}, {"op": "goal", "by": "close(missing)", "because": "x"}]
M = e.change(e.BASE, CLOSE, "tacit", d); assert M["by"] == "close(missing)" and " by close(missing) requires" in e.show(M) and e.lit(e.GOAL, True) in e.show(M); assert e.change(M, [{"op": "goal", "by": "", "because": "x"}], "tacit", d)["by"] == ""; assert e.change(M, [{"op": "remove", "name": "missing"}], "tacit", d)["by"] == ""
refused([{"op": "goal", "by": "nothing()"}], "does not exist"); refused([CLOSE[0], {"op": "goal", "by": "close(7)"}], "does not compile"); refused([ROWS, {"op": "goal", "by": "ours()"}], "does not compile"); refused([{"op": "goal", "by": "x"}], "only edit", "notes")
# What was found is judged on the customers a rule touches, and against the template.
Q = lambda a, b: [{"rules": {"kind 30": [a, 10, 0], "rate": [b, 10, 0]}}]; assert e.found(Q(9, 5), Q(0, 0)) == ["kind 30"] and e.found(Q(9, 5), Q(6, 0)) == [] and e.learnt(Q(1, 2) + Q(3, 4))["rate"] == [6, 20, 0]
# The relay, against a gateway like the real one that closed every connection silent for too long. In pieces the same slow answer gets through.
import http.server, socket, threading, time
class Gate(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def do_POST(self):
        q = json.loads(self.rfile.read(int(self.headers["Content-Length"]))); asked.append(bool(q.get("stream")))
        if mode == "cannot" and q.get("stream"): self.send_response(400); self.end_headers(); self.wfile.write(b'{"error":"stream is not supported"}'); return
        if mode == "gate" and not q.get("stream"): time.sleep(.3); self.connection.shutdown(socket.SHUT_RDWR); return
        call = lambda a, **k: {"index": 0, "function": {"arguments": a, **k}}
        if not q.get("stream"): b = json.dumps({"choices": [{"message": {"tool_calls": [{"id": "c", "function": {"name": "go", "arguments": "{}"}}]}}]}).encode(); self.send_response(200); self.send_header("Content-Type", "application/json"); self.send_header("Content-Length", str(len(b))); self.end_headers(); self.wfile.write(b); return
        self.send_response(200); self.send_header("Content-Type", "text/event-stream; charset=utf-8"); self.end_headers()
        for x in [{"reasoning_content": "hm"}] * 5 + ([] if mode == "pings" else [{"content": "so"}, {"tool_calls": [{**call("", name="go"), "id": "c7"}]}, {"tool_calls": [call('{"a":')]}, {"tool_calls": [call(' "\u00e9"}')]}]): time.sleep(.1); self.wfile.write(b"data: " + json.dumps({"choices": [{"delta": x}]}).encode() + b"\n\n")
        if mode == "cut" and len(asked) < 2: return
        if mode == "pings":
            for _ in range(12): time.sleep(.1); self.wfile.write(b": ping\n\n")
            return
        self.wfile.write(b'data: {"choices":[{"delta":{},"finish_reason":"tool_calls"}]}\n\ndata: {"choices":[],"usage":{"prompt_tokens":9,"completion_tokens":4}}\n\ndata: [DONE]\n\n')
srv = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Gate); srv.handle_error = lambda *a: None; threading.Thread(target=srv.serve_forever, daemon=True).start(); os.environ.update(BASE_URL=f"http://127.0.0.1:{srv.server_port}/v1", MODEL="m"); os.environ.pop("STREAM", None); import relay
nap = time.sleep; relay.time = type("T", (), {"sleep": staticmethod(lambda s: None), "time": staticmethod(time.time), "strftime": staticmethod(time.strftime), "gmtime": staticmethod(time.gmtime)}); q = {"messages": [{"role": "user", "content": "x"}], "tools": []}
for mode, tries in (("gate", [True]), ("cut", [True, True]), ("cannot", [True, False])):
    asked = []; z = relay.ask(q); f1 = z["choices"][0]["message"]["tool_calls"][0]; assert asked == tries and f1["function"]["name"] == "go" and (mode == "cannot" or json.loads(f1["function"]["arguments"]) == {"a": "é"} and f1["id"] == "c7" and z["usage"]["prompt_tokens"] == 9), (mode, asked, z)
# Lines that only keep a connection open do not count as an answer, and each failed try leaves one line in the log without an address or a text.
relay.QUIET, relay.LOG, mode, asked = .4, tempfile.mktemp(), "pings", []; z = relay.ask(q, 2); log = open(relay.LOG).read(); assert z["error"].count("TimeoutError") == 2 and log.count("5 pieces came") == 2 and "127.0.0.1" not in log and "hm" not in log, (z, log); relay.QUIET, relay.LOG = 300, None
mode, relay.STREAM, asked = "gate", False, []; z = relay.ask(q, 3); assert len(asked) == 3 and z["error"].count("0s RemoteDisconnected") == 3, z
# A swarm whose authors never got an answer is not a verdict on Tacit.
import report
H = lambda m: [{"generation": 0}, {"generation": 1, "made": m}]; X = {"swarms": {"tacit1": {"gap closed": 0, "found": []}}}; assert "No answer yet" in report.verdict(X, None, [{"tag": "tacit1", "arm": "tacit", "history": H(0)}]) and "Rethink" in report.verdict(X, None, [{"tag": "tacit1", "arm": "tacit", "history": H(3)}])
print("all checks passed")
