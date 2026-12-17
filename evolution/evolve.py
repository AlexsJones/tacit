"""Can a swarm find out what nobody wrote down, keep it in a language, and can we show how?

usage: evolve.py OUT STAGE      stages, in order:  doctor  ceiling  plan  grow  exam  path  delta  join  report      (or: all)
SIZE=smoke|trial|small|full   WORKERS=32 (runs at once)   MAX_RUNS=0 (no limit)   MODEL_URL=http://127.0.0.1:8140 (relay.py)
Every stage can be stopped and started again. Nothing finished is run twice. What would count as success was written in PLAN.md before any of it ran.

The job       A month's books. The company has seven house rules that the goal does not state, so no agent can be completely right without learning them.
The outcome   People's signed-off balances decide. A run is right only if every balance is right. Nothing else counts as success.
The language  A set of waypoints and words. Every swarm starts from the same template: one waypoint, which is the goal, and no words.
Workers       Fresh agents who remember nothing. They see the goal, the books and the language. They never see a signed-off balance.
Authors       See past months with their signed-off balances, and how agents did on them. They work out what the rules must be, and change the language.
The control   The same loop with the same money, where authors may only write plain notes. If notes do as well for the same cost, it is the practice that helps and not the language.
The trails    The same loop, where every balance that agents got exactly right strengthens the trail of the parts they had. One author in four never sees trails.
The path      Every ancestor of a winner, on the same months, rule by rule: what each change taught the swarm. The delta: what is lost when a part is taken out."""
import ast, concurrent.futures as cf, csv, fcntl, gzip, hashlib, itertools, json, math, os, random, re, secrets, shutil, subprocess, sys, threading, time, urllib.request
here = os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0, f"{here}/../bench/house"); import books, perfect, solve
if len(sys.argv) < 3: raise SystemExit(__doc__)
OUT, DO = os.path.abspath(sys.argv[1]), sys.argv[2]; URL = os.environ.get("MODEL_URL", "http://127.0.0.1:8140"); T = f"{OUT}/tacit"
WORKERS, MAX_RUNS, STEPS = int(os.environ.get("WORKERS", "32")), int(os.environ.get("MAX_RUNS", "0")), int(os.environ.get("STEPS", "40"))
SIZES = {  # pop: new versions a generation. keep: how many go on. race: months in each round; the worse half drops out after each. show: past months an author is given
    "smoke": dict(ceiling=2, pop=2, keep=1, gens=2, race=[1, 1], repeats=1, pick=2, exam=2, path=1, delta=1, join=1, show=2),
    "trial": dict(ceiling=6, pop=3, keep=2, gens=2, race=[4], repeats=1, pick=4, exam=8, path=4, delta=4, join=1, show=4),
    "local": dict(ceiling=20, pop=6, keep=2, gens=4, race=[6], repeats=1, pick=10, exam=30, path=12, delta=12, join=1, show=5),   # one machine with one small model, overnight
    "small": dict(ceiling=60, pop=10, keep=3, gens=5, race=[6, 10], repeats=1, pick=24, exam=80, path=30, delta=40, join=2, show=6),
    "full": dict(ceiling=200, pop=16, keep=4, gens=7, race=[6, 14], repeats=3, pick=48, exam=200, path=60, delta=100, join=3, show=6)}
SIZE = os.environ.get("SIZE", "small"); Z = SIZES[SIZE]; ARMS = tuple(os.environ.get("ARMS", "tacit,trails,notes").split(",")); RULES = books.RULES
GOAL = open(f"{here}/../bench/house/goal.txt").read().strip()
# The goal's check is people's: an answer has one balance for every customer. Whether the balances are right is judged afterwards, where no agent can see it.
CHECK = '''tool every_customer_has_one_balance(balances: Map<Money>) -> Bool "Is there one balance for every customer in customers.csv, and nothing else?" = python """
import csv
def every_customer_has_one_balance(balances):
    return sorted(balances) == sorted(r["customer"] for r in csv.DictReader(open("customers.csv")))
""" alone
'''
# A waypoint whose author gave no check. Values from a column must stand in it, and the name of that check says that it looks at nothing else: agents took one called `missing_fits` for an oracle, and tried answers on it until their steps ran out.
KNOWN = '''tool {n}_stand_in_{f}_csv(answer: {t}) -> Bool "Looks only at whether every value stands in the column {c} of {f}.csv. It says nothing about whether the answer is right." = python """
import csv
def {n}_stand_in_{f}_csv(answer):
    return set(answer if isinstance(answer, list) else [answer]) <= {r["{c}"] for r in csv.DictReader(open("{f}.csv"))}
""" alone
'''
def column(p): return re.fullmatch(r"(?:List<)?(\w+)\.(\w+)>?", p.get("type") or "")
def known(p): c = column(p); return KNOWN.replace("{n}", p["name"]).replace("{t}", p["type"]).replace("{f}", c[1]).replace("{c}", c[2]) if c else ""
def checked(p): return p["checks"] or [f'{p["name"]}_stand_in_{column(p)[1]}_csv({p["name"]}) == "true"' if column(p) else f'{p["name"]} == {p["name"]}']
def follows(L, n): """What is worked out from this answer, without the agent: [(waypoint, word)]."""; return [(x, by.split("(")[0].strip()) for x, by in [*[(p["name"], p.get("by")) for p in L["points"]], ("balances", L.get("by"))] if n in given(by)]
def asked(L, p): z = follows(L, p["name"]); return p["ask"] + (f"\nThis is all that is asked of you here. As soon as it is answered, " + " and ".join(f"`{x}` is worked out from it by `{w}`" for x, w in z) + ", without you." if z and not p.get("by") else "")
PYTHON = '''tool python(code: Text) "Run Python to explore and calculate. The files are in the current folder: open them by name, and do not copy their contents into your code. They cannot be changed. Print what you want to see." = python """
import sys, traceback
src = sys.argv[1]
try: exec(compile(src, "code", "exec"), {"__name__": "__main__"})
except Exception as e:
    lines = {"code": src.splitlines(), **getattr(sys.modules.get("words"), "_code", {})}
    for f in traceback.extract_tb(e.__traceback__):
        if f.filename in lines: print(f"{f.filename}, line {f.lineno}: {lines[f.filename][f.lineno - 1].strip()}")
    print(f"{type(e).__name__}: {e}"); sys.exit(1)
"""
'''
# A word is a function. Called as a tool, it prints its value.
ALONE = "\n\nif __name__ == \"__main__\":\n    import sys\n    _it = {}(*sys.argv[1:])\n    print(_it if isinstance(_it, str) else repr(_it))"
def described(x):
    """What an agent reads about a word. The example was really run, so what a word gives back is never only claimed."""
    call = f"{x['name']}({', '.join(map(repr, x['example']))})"
    return x["says"] + (f" For example, words.{call} gives {x['gives']}." if x["example"] else f" On another set of books, words.{call} gave {x['gives']}.")
FILES = "".join(f'    {n}: Text = file("{f}")\n' for n, f in (("period", "period.txt"), ("customers", "customers.csv"), ("invoices", "invoices.csv"), ("bank", "bank.csv"), ("rates", "rates.csv"), ("messages", "messages.csv")))
BASE = perfect.BASE

# ---------------------------------------------------------------- files
AUTHOR, SEND = int(os.environ.get("AUTHOR", 40)), 8   # steps one author has, and how many of them are only for sending
def put(f, s): os.makedirs(os.path.dirname(f), exist_ok=True); t = f"{f}.{threading.get_ident()}.new"; open(t, "w").write(s); os.replace(t, f)
def get(f): return json.load(open(f))
def once(f, make):
    if not os.path.exists(f): put(f, json.dumps(make(), indent=1, ensure_ascii=False))
    return get(f)
def tacit(*a): return subprocess.run([T, *a], capture_output=True, text=True)
def events(f):
    if not os.path.exists(f): return []
    out = []
    for l in open(f):
        try: out.append(json.loads(l))
        except ValueError: break
    return out
room = threading.BoundedSemaphore(WORKERS)   # shared by every swarm, so WORKERS is the true limit
def pool(f, jobs):
    def one(j):
        with room: return f(*j)
    with cf.ThreadPoolExecutor(WORKERS) as ex: return list(ex.map(one, jobs))
def say(*a): print(time.strftime("%H:%M:%S"), *a, flush=True)
SEED = once(f"{OUT}/seed.json", lambda: secrets.randbelow(10 ** 12))
def dice(*k): return random.Random("/".join(map(str, (SEED, *k))))

# ---------------------------------------------------------------- the language, as data and as Tacit
def lit(s, holes=False): s = s.replace("\\", "\\\\").replace('"', '\\"').replace("\n", "\\n").replace("\t", "\\t"); return '"' + (s.replace("{", "\\{").replace("}", "\\}") if holes else s) + '"'
def show(L):
    """The goal, its check, the files and the step limit belong to people. No author can reach them from here."""
    w = [x["name"] for x in L["words"]]; using = " using " + ", ".join(["python", *w]); s = PYTHON + CHECK + "".join(known(p) for p in L["points"] if not p["checks"])
    for x in L["words"]:
        if x.get("signature"): s += f'tool {x["signature"]} {lit(described(x), True)}' + (" always " + ", ".join(map(lit, x["always"])) if x["always"] else "") + f' = python {lit(x["code"])} alone\n'
        else: s += f'tool {x["name"]}({", ".join(p + ": Text" for p in x["takes"])}) {lit(described(x), True)} = python {lit(x["code"] + ALONE.replace("{}", x["name"]))} alone\n'   # from before words had signatures
    s += "context Books {\n" + FILES + "}\nagent solve(b: Books) {\n    reach balances within " + str(STEPS) + " {\n"
    for p in L["points"]: s += f'        waypoint {p["name"]}: {p.get("type") or "Text"} {lit(asked(L, p), True)}' + (f' after {", ".join(p["after"])}' if p["after"] else "") + " using " + ", ".join(["python", *[x for x in w if x not in {y for _, y in follows(L, p["name"])}]]) + (f' by {p["by"]}' if p.get("by") else "") + f' requires {", ".join(checked(p))}\n'
    ask = GOAL + (f"\n\nNotes from agents who did this before you, on other months:\n{L['notes']}" if L["notes"] else "")
    after = [p["name"] for p in L["points"]]
    return s + f"        waypoint balances: Map<Money> {lit(ask, True)}" + (f' after {", ".join(after)}' if after else "") + using + (f" by {L['by']}" if L.get("by") else "") + ' requires every_customer_has_one_balance(balances) == "true"\n    }\n}\n'
def parts(L): return [("waypoint", p["name"]) for p in L["points"]] + [("word", w["name"]) for w in L["words"]]
def calls(code): return set(re.findall(r"\bwords\.(\w+)", code))
def given(by): return set(re.findall(r"(?<![\w.\"])[a-z]\w*\b(?!\.)", re.sub(r'"[^"]*"', '""', by or "")))   # the word that answers a waypoint, and the waypoints it is given
def leaves_with(L, name):
    """A part, and everything that cannot work without it."""
    gone = {name}
    while True:
        more = {w["name"] for w in L["words"] if calls(w["code"]) & gone} | {p["name"] for p in L["points"] if any(re.search(rf"\b{g}\b", c) for g in gone if g != p["name"] for c in p["checks"])}
        if more <= gone: return gone
        gone |= more
def needs(L, names):
    """Some parts, and everything they cannot work without."""
    have = set(names); P = {p["name"]: p for p in L["points"]}; W = {w["name"]: w for w in L["words"]}
    while True:
        more = set()
        for n in have:
            if n in W: more |= calls(W[n]["code"]) & W.keys()
            if n in P: more |= {m for m in (*W, *P) if m != n and (any(re.search(rf"\b{m}\b", c) for c in P[n]["checks"]) or m in given(P[n].get("by")))}
        if more <= have: return have
        have |= more
def keep(L, names):
    """The same language with only these parts. A waypoint whose word is gone is asked again, not lost."""
    return {"points": [{**p, "after": [a for a in p["after"] if a in names], **({"by": p["by"] if given(p["by"]) <= set(names) else ""} if p.get("by") else {})} for p in L["points"] if p["name"] in names], "words": [w for w in L["words"] if w["name"] in names], "notes": L["notes"], "by": L.get("by", "") if given(L.get("by")) <= set(names) else ""}
def without(L, names): gone = set().union(*(leaves_with(L, n) for n in names)); return keep(L, {n for _, n in parts(L)} - gone)
NAME = re.compile(r"[a-z][a-z0-9_]{0,39}$"); TAKEN = {"python", "balances", "word", "words", "answer", "open", "search", "printed", "file", "b", "goal", "every_customer_has_one_balance"}
def function(n, code):
    """The names of the values a word takes, from the code itself."""
    try: body = ast.parse(code).body; compile(code, n, "exec")
    except (SyntaxError, ValueError) as err: raise ValueError(f"the code of `{n}` is not valid Python: {err}")
    f = next((x for x in body if isinstance(x, ast.FunctionDef) and x.name == n), None)
    if not f: raise ValueError(f"the code of `{n}` must define a function called `{n}`, which returns its value")
    if not all(isinstance(x, (ast.Import, ast.ImportFrom, ast.FunctionDef, ast.ClassDef, ast.Assign, ast.AnnAssign)) or isinstance(x, ast.Expr) and isinstance(x.value, ast.Constant) for x in body): raise ValueError(f"outside its functions, the code of `{n}` may only import and set names. It must not run anything by itself")
    if f.args.vararg or f.args.kwarg or f.args.kwonlyargs: raise ValueError(f"`{n}` must take plain values, without * or **")
    return [a.arg for a in f.args.posonlyargs + f.args.args]
def plain(n, code, others):
    """A word may call another word by its plain name. Written out, that is words.NAME, with `import words`."""
    try: own = {x.name for x in ast.walk(ast.parse(code)) if isinstance(x, (ast.FunctionDef, ast.ClassDef))} | {x.id for x in ast.walk(ast.parse(code)) if isinstance(x, ast.Name) and isinstance(x.ctx, ast.Store)} | {a.arg for a in ast.walk(ast.parse(code)) if isinstance(a, ast.arg)}
    except (SyntaxError, ValueError): return code
    for o in others - own - {n}: code = re.sub(rf"(?<![\w.\"']){o}(?=\s*\()", f"words.{o}", code)
    return "import words\n" + code if calls(code) and not re.search(r"^\s*import .*\bwords\b", code, re.M) else code
def sample(name, kind, d):
    """A value to try a word on, when its author gave none: the first one in a column of that name, or a plain one of that type."""
    for f in sorted(os.listdir(d)):
        if f.endswith(".csv"):
            for c, v in (next(csv.DictReader(open(f"{d}/{f}")), None) or {}).items():
                if kind in (f"{f[:-4]}.{c}", f"List<{f[:-4]}.{c}>") or kind == "Text" and c == name: return json.dumps([v]) if kind.startswith("List") else v
    return {"Money": "100.00", "Int": "3", "Count": "3", "Bool": "true", "Date": "2026-02-03"}.get(kind, "[]" if kind.startswith("List<") else "{}" if kind.startswith("Map<") else None)
SIGN = re.compile(r"\s*(\w+)\s*\((.*)\)\s*->\s*(.+?)\s*$", re.S); tried = {}
def attack(L, x, d):
    """Every promise a word makes, tried on many awkward values from the books the author was shown. No model."""
    f = f"{OUT}/tmp/{hashlib.sha256(show(L).encode()).hexdigest()[:16]}.tac"; k = (hashlib.sha256(show(keep(L, needs(L, [x["name"]]))).encode()).hexdigest(), x["name"], d)
    if k not in tried:
        put(f, show(L)); p = tacit("attack", f, x["name"], "--data", d, "--start", json.dumps([x["example"]] if x["takes"] else []), "--tries", "150", "--json")
        try: tried[k] = json.loads(p.stdout.strip().splitlines()[-1])[0]
        except (ValueError, IndexError): tried[k] = {"error": clip(p.stdout + p.stderr, 600)}
    return tried[k]
RATE = ". A rate, or any other fraction, has no type of its own. Give it back as Text, or better: let the word do the whole conversion, round to the penny, and give Money"
HINT = {"str": "Text", "int": "Int", "bool": "Bool", "Decimal": "Money", "date": "Date"}; ran = {}
def sign(L, n, e, code, takes, example, d):
    """The signature of a word, from what its author did say. One author had found two house rules, and lost them by sending 33 words without a signature that its code and its example had already settled."""
    said = str(e.get("signature") or "").strip(); m = re.fullmatch(r"(?:\w+\s*(?=\())?\(?(.*?)\)?\s*->\s*(.+)", said, re.S); types = dict((a, b.strip(" )")) for a, b in re.findall(r"(\w+)\s*:\s*([^,]+)", m[1] if m else said))
    back = (m[2] if m else str(e.get("gives") or "")).strip(); body = next(x for x in ast.parse(code).body if isinstance(x, ast.FunctionDef) and x.name == n)
    def hint(a): a = ast.unparse(a).split(".")[-1] if a else ""; return HINT.get(a)
    marks = {a.arg: hint(a.annotation) for a in body.args.posonlyargs + body.args.args}; back = back or hint(body.returns) or ""
    def may(a, v):     # text that reads as money or as a date probably is. A plain number is more often a name, such as a kind
        if types.get(a) or marks.get(a): return [types.get(a) or marks[a]]
        return ["Money", "Text"] if re.fullmatch(r"-?\d+\.\d\d", v) else ["Date", "Text"] if re.fullmatch(r"\d{4}-\d\d-\d\d", v) else ["Text", "Int"] if re.fullmatch(r"-?\d+", v) else ["Text", "Bool"] if v in ("true", "false") else ["Text"]
    if back and all(types.get(a) or marks.get(a) for a in takes): return [types.get(a) or marks[a] for a in takes], back
    if len(example) != len(takes): raise ValueError(f"the word `{n}` needs an `example`: one value for each of: {', '.join(takes)}")
    key = (code, *example, str(types), back, d)
    if key not in ran:
        f = f"{OUT}/tmp/{hashlib.sha256(('sign' + show(L)).encode()).hexdigest()[:16]}.tac"; put(f, show(L)); ran[key] = None, "it was not run"
        for kinds in itertools.product(*(may(a, v) for a, v in zip(takes, example))):
            p = tacit("call", f, "python", code + f"""
import datetime as _d, decimal as _m
def _is(v): return "Bool" if isinstance(v, bool) else "Int" if isinstance(v, int) else "Text" if isinstance(v, str) else "Date" if isinstance(v, _d.date) else ("Money" if v == round(v, 2) else "a rate") if isinstance(v, _m.Decimal) else "List<" + (_is(v[0]) if v else "Text") + ">" if isinstance(v, list) else "Map<" + (_is(next(iter(v.values()))) if v else "Text") + ">" if isinstance(v, dict) else type(v).__name__
_as = {{"Money": _m.Decimal, "Int": int, "Count": int, "Date": _d.date.fromisoformat, "Bool": lambda v: v == "true"}}
print("IT IS " + _is({n}(*[_as.get(k, str)(v) for k, v in zip({list(kinds)!r}, {list(example)!r})])))""", "--data", d); out = re.search(r"^IT IS (.+)$", p.stdout, re.M)
            if out: ran[key] = list(kinds), out[1]; break
            ran[key] = None, clip((p.stdout + p.stderr).strip(), 600)
    kinds, gave = ran[key]
    if kinds is None: raise ValueError(f"`{n}` failed on its example: {gave}")
    if not back and "a rate" in gave: raise ValueError(f"`{n}` gives a Decimal that is not whole pennies" + RATE)
    if not back and not re.fullmatch(r"(List<|Map<)*(Text|Int|Bool|Money|Date)>*", gave): raise ValueError(f"`{n}` gave back a {gave}. " + ("Money is a Decimal of whole pennies, such as round(Decimal(str(x)), 2)" if "float" in gave else "Give back text, a whole number, true or false, money (a Decimal), a date, a list or a dict"))
    return kinds, back or gave
def change(L, edits, arm, d=None, tell=None, trail=()):
    """A new version, or why not. New words are run on their examples in the first folder of `d`, and attacked in all of them. What an author should think about goes into `tell`."""
    d = [d] if isinstance(d, str) else d or [book("sample", 0)]
    L = json.loads(json.dumps(L))
    if not edits: raise ValueError("there are no edits")
    for e in edits:
        if not isinstance(e, dict): raise ValueError("each edit must be an object with an `op`")
        op, n = e.get("op"), str(e.get("name") or "")
        if arm == "notes":
            if op != "notes": raise ValueError("the only edit is `notes`")
            if len(str(e.get("text") or "")) > 16000: raise ValueError("the notes may have 16,000 characters at most")
            L["notes"] = str(e.get("text") or "").strip(); continue
        if op == "remove":
            if n not in {x for _, x in parts(L)}: raise ValueError(f"there is no `{n}` to remove")
            L = without(L, [n]); continue
        if op == "take":
            x = next((x for x in trail if x["name"] == n), None)
            if not x: raise ValueError(f"there is no trail of `{n}` to take" + (f". There are: {', '.join(x['name'] for x in trail)}" if trail else ""))
            S = json.loads(json.dumps(keep(x["language"], needs(x["language"], [n])))); mine = {y for _, y in parts(S)}; kind = dict((y, k) for k, y in parts(L))
            if any(kind.get(y, k) != k for k, y in parts(S)): raise ValueError(f"`{n}` cannot be taken: one of its names is already the name of another kind of part here")
            for key in ("points", "words"): L[key] = [o for o in L[key] if o["name"] not in mine] + S[key]
            continue
        if op == "goal":
            x = str(e.get("by") or "").strip(); lost = given(x) - {o for _, o in parts(L)} - {str(d.get("name")) for d in edits if isinstance(d, dict)}
            if lost: raise ValueError(f"`by` of the goal uses what does not exist: {', '.join(sorted(lost))}")
            L["by"] = x; continue
        if op not in ("word", "waypoint"): raise ValueError("`op` must be word, waypoint, goal or remove")
        if op == "waypoint" and (n == "balances" or n.startswith("arrive")): raise ValueError(f"`{n}` cannot be used as a name: the goal, `balances`, is already there as the last waypoint. Its question and its check are not yours to change, and the edit `goal` says which word works it out. Name a waypoint after what it settles on the way there")
        if not NAME.match(n) or n in TAKEN: raise ValueError(f"`{n}` cannot be used as a name: lower case letters, digits and _, and not one of {sorted(TAKEN)}")
        if n in {x for k, x in parts(L) if k != op}: raise ValueError(f"`{n}` is already the name of another part")
        if op == "word":
            code = str(e.get("code") or "").strip("\n"); x = {"name": n, "says": str(e.get("says") or e.get("because") or "").strip(), "code": plain(n, code, {w["name"] for w in L["words"]} | {str(o.get("name")) for o in edits if isinstance(o, dict) and o.get("op") == "word"}), "example": [v if isinstance(v, str) else json.dumps(v, ensure_ascii=False) for v in e.get("example") or []], "gives": "?"}
            if not x["says"] or not code.strip(): raise ValueError(f"the word `{n}` needs both `says` and `code`")
            x["takes"] = function(n, code); x["example"] = x["example"][:1] if len(x["takes"]) == 1 and len(x["example"]) > 1 else x["example"]     # several examples: the first will do
            m = SIGN.match(str(e.get("signature") or "")); x["signature"], x["always"] = "", [str(r).strip() for r in e.get("always") or [] if str(r).strip()]
            if not m:
                kinds, back = sign(L, n, e, x["code"], x["takes"], x["example"], d[0]); s = f"{n}({', '.join(f'{a}: {k}' for a, k in zip(x['takes'], kinds))}) -> {back}"; m = SIGN.match(s)
                if tell is not None: tell.insert(0, f"`{n}` came without a whole signature, so this one was written for it: {s}. Send the word again with your own if that is wrong.")
            if m[1] != n: raise ValueError(f"the signature of `{n}` is for `{m[1]}`")
            given_as = [(a.strip(), b.strip()) for a, b in re.findall(r"(\w+)\s*:\s*([^,]+)", m[2])]; kinds = [b for _, b in given_as]
            if len(kinds) != len(x["takes"]): raise ValueError(f"the signature of `{n}` takes ({', '.join(a for a, _ in given_as)}), and its code takes ({', '.join(x['takes'])})")
            if {a for a, _ in given_as} == set(x["takes"]) and [a for a, _ in given_as] != x["takes"]: raise ValueError(f"the signature of `{n}` takes ({', '.join(a for a, _ in given_as)}), and its code takes ({', '.join(x['takes'])}). They must be in the same order")
            if any(k == "Table" or k.startswith("List<Table") for k in kinds): raise ValueError(f"`{n}` takes a whole table. A word reads the files itself, with open('invoices.csv') and so on: leave that value out, and take only what does not stand in the files")
            for (a, _), b in zip(given_as, x["takes"]): x["always"] = [re.sub(rf"(?<![\w.]){a}\b", b, r) for r in x["always"]]     # the code's own names are used
            x["signature"] = f"{n}({', '.join(f'{a}: {k}' for a, k in zip(x['takes'], kinds))}) -> {' '.join(m[3].split())}"
            if len(x["example"]) != len(kinds) and None not in (made_up := [sample(a, k, d[0]) for a, k in zip(x["takes"], kinds)]): x["example"] = made_up
            for r in x["always"]:
                try: compile(r, "rule", "eval")
                except (SyntaxError, ValueError) as err: raise ValueError(f"the rule `{r}` of `{n}` is not a Python expression: {err}")
            if len(x["example"]) != len(x["takes"]): raise ValueError(f"`example` of `{n}` must have {len(x['takes'])} value(s), one for each of: {', '.join(x['takes']) or 'nothing'}")
            if any(not NAME.match(t) for t in x["takes"]): raise ValueError(f"`takes` of `{n}` must be plain lower case names")
            lost = calls(x["code"]) - {w["name"] for w in L["words"]} - {str(d.get("name")) for d in edits if isinstance(d, dict) and d.get("op") == "word"}
            if lost: raise ValueError(f"`{n}` uses words that do not exist: {', '.join(sorted(lost))}")
            key = "words"
        else:
            x = {"name": n, "ask": str(e.get("ask") or "").strip(), "after": [str(a) for a in e.get("after") or []], "type": str(e.get("gives") or "Text").strip(), "by": str(e.get("by") or "").strip(), "checks": [str(c) for c in e.get("checks") or []]}
            lost = given(x["by"]) - {o for _, o in parts(L)} - {str(d.get("name")) for d in edits if isinstance(d, dict)}
            if lost: raise ValueError(f"`by` of `{n}` uses what does not exist: {', '.join(sorted(lost))}")
            if not x["ask"]: raise ValueError(f"the waypoint `{n}` needs an `ask`")
            key = "points"
        i = next((i for i, o in enumerate(L[key]) if o["name"] == n), None)
        if i is None: L[key].append(x)
        else: L[key][i] = x
    if len(L["points"]) > 8 or len(L["words"]) > 16: raise ValueError("at most 8 waypoints and 16 words")
    f = f"{OUT}/tmp/{hashlib.sha256(show(L).encode()).hexdigest()[:16]}.tac"; put(f, show(L)); c = tacit("check", f)
    if c.returncode: raise ValueError("it does not compile: " + re.sub(r"\S*/tmp/\w+\.tac:", "line ", c.stdout + c.stderr)[:900])
    new = {str(e.get("name")) for e in edits if e.get("op") == "word"}
    for x in [w for w in L["words"] if leaves_with(L, w["name"]) and needs(L, [w["name"]]) & new]:
        p = tacit("call", f, "python", f"import words\nprint('IT GIVES ' + repr(words.{x['name']}(*{x['example']!r})))", "--data", d[0]); out = p.stdout.strip()
        if not out.startswith("IT GIVES ") and "\nIT GIVES " not in out: raise ValueError(f"`{x['name']}` failed on its example: {clip((out + ' ' + p.stderr).strip(), 900)}" + (". A rule may use `result`, the values the word takes, and other words as words.NAME" if "working it out failed: NameError" in out else "") + (RATE if "must be Money, not Decimal" in out else ""))
        x["gives"] = ("\n" + out).split("\nIT GIVES ", 1)[1]
        if x["gives"] == "None": raise ValueError(f"`{x['name']}` gave back None on its example. It must return its value, and not print it")
        x["gives"] = x["gives"] if len(x["gives"]) <= 240 else x["gives"][:240] + " ..."
        if not x.get("signature"): continue
        seen = [attack(L, x, b) for b in d[:3]]; bad = next((a for a in seen if a.get("error") or a.get("broke")), None)
        if bad and bad.get("error"): raise ValueError(f"`{x['name']}` could not be tried: {bad['error']}")
        if bad: b = bad["broke"]; raise ValueError(f"`{x['name']}` breaks its own promise. Given {b['given']}, it gave {b['gave']}, which breaks this: {b['rule']}. That happened {b['times']} time(s) in {bad['tried']}. Correct the code if the rule is right, or the rule if the code is right")
        if tell is not None and x["name"] in new:
            fails = sorted((f for a in seen for f in a["failed"]), key=lambda f: -f["times"])[:2]; missed = [w for w in seen[0]["unnoticed"] if all(w in a["unnoticed"] for a in seen)]
            if fails: tell.append(f"`{x['name']}` gave nothing for some values it says it takes: " + "; ".join(f"given {f['given']}: {f['why']} ({f['times']} times)" for f in fails) + ".")
            tell += [f"`{x['name']}`: {w}." for w in dict.fromkeys(w for a in seen for w in a.get("notes", []))] if not any(not a.get("notes") for a in seen) else []
            if missed: tell.append(f"If `{x['name']}` were wrong, none of its rules would notice if " + "; or if ".join(missed[:5]) + ".")
    return L
def working(L, edits, arm, d, trail=(), why=None):
    """The edits that can be used, each on top of the ones before it. One mistake should not cost an author everything else. `why` gets what is wrong with each of the others."""
    ok = []; why = {} if why is None else why
    for _ in range(2):   # a word may use one that comes after it
        for e in edits if isinstance(edits, list) else []:
            if any(e is o for o in ok): continue
            try: change(L, ok + [e], arm, d, None, trail); ok.append(e); why.pop(id(e), None)
            except (ValueError, TypeError, AttributeError) as x: why[id(e)] = f"{(e.get('name') or e.get('op')) if isinstance(e, dict) else e}: {x}"
    return ok
def lang(node): return get(f"{OUT}/nodes/{node}.json")["language"]
def program(node):
    f = f"{OUT}/nodes/{node}.tac"
    if not os.path.exists(f): put(f, show(lang(node)))
    return f

# ---------------------------------------------------------------- books, and how an agent did on them
def book(name, i):
    """One month. Its signed-off balances lie beside its folder and never in it. Sets of months differ in how customers word things: authors' months, months that winners are picked on, and the exam."""
    d = f"{OUT}/books/{name}/{i:04}"; words = "exam" if re.search("exam|path|delta|ceiling", name) else "picked" if name.endswith("pick") else "shown"
    if not os.path.exists(f"{d}.want"): put(f"{d}.want", json.dumps(books.make(d, f"{SEED}/{name}/{i}", words), ensure_ascii=False))
    return d
def truth(d): return get(f"{d}.want")
def pence(v):
    try: return {re.sub(r"\s+", " ", c).strip(): round(float(x) * 100) for c, x in json.loads(v).items()}
    except (ValueError, TypeError, AttributeError): return None
lock, count = threading.Lock(), {"runs": 0, "broken": 0}
BLAME = re.compile(r"no answer after|Too many requests|rate.?limit|Insufficient|model call failed|\b(401|402|403|404|429|5\d\d)\b", re.I)
def finished(f):
    """Done, unless the service let it down: then it is wound back to just before, and carried on later."""
    e = events(f); i = next((i for i, x in enumerate(e) if x["event"] == "turn" and x["tool"] == "!error"), None)
    if i is not None and BLAME.search(str(e[i]["args"])): put(f, "".join(json.dumps(x, ensure_ascii=False, separators=(",", ":")) + "\n" for x in e[:i])); return False
    return bool(e) and e[-1]["event"] == "end"
def run(node, d):
    """A fresh agent, this language, these books. What it reached, judged by people's answer."""
    log = f"{OUT}/runs/{node}/{os.path.basename(os.path.dirname(d))}-{os.path.basename(d)}.jsonl"; res = log[:-6] + ".json"
    if os.path.exists(res): return get(res)
    if not finished(log):
        with lock:
            if MAX_RUNS and count["runs"] >= MAX_RUNS: say(f"MAX_RUNS reached ({MAX_RUNS}). Everything so far is kept."); os._exit(5)
            count["runs"] += 1
        os.makedirs(os.path.dirname(log), exist_ok=True); p = None
        for k in range(4):
            p = tacit("run", program(node), "--data", d, "--model", URL, "--out", log, "--temp", "0.6", "--policy", "eager", *(["--resume", log] if events(log) else []))
            if finished(log): break
            time.sleep(5 * 2 ** k)
        else:
            with lock: count["broken"] += 1
            say("!! could not finish", log, (p.stderr or "")[-200:].replace("\n", " "))
            if count["broken"] >= 10 and count["broken"] > count["runs"] / 10: say("!! more than one run in ten cannot finish. Run `doctor`, then start this stage again."); os._exit(6)
            return None
    e = events(log); t = [x for x in e if x["event"] == "turn"]; v = [x["value"] for x in e if x["event"] == "commit" and x["name"] == "balances" and x["ok"]]
    z = truth(d); want, got = z["want"], pence(v[-1]) if v else None; ok = {c: (got or {}).get(c) == x for c, x in want.items()}
    # For people's report only, and never for an author: on customers that a house rule touches, was the balance right, or just what someone who does not know that rule would say?
    rules = {}
    for c, rule in z["where"].items():
        x = rules.setdefault(rule, [0, 0, 0]); x[1] += 1; x[0] += ok[c]; x[2] += (got or {}).get(c) == solve.solve(d, z["missing"], set(solve.ALL) - {rule})[c]
    r = {"result": "stopped" if got is None else "right" if all(ok.values()) and len(got) == len(want) else "wrong", "near": sum(ok.values()) / len(want), "bad": [c for c in want if not ok[c]] if got else [], "got": got, "rules": rules,
         "plain": [sum(ok[c] for c in want if c not in z["where"]), sum(c not in z["where"] for c in want)], "turns": len(t), "seconds": sum(x.get("ms") or 0 for x in t) / 1000,
         "tokens": sum((x.get("prompt") or 0) + (x.get("output") or 0) for x in t), "fresh": sum((x.get("prompt") or 0) - (x.get("cached") or 0) + (x.get("output") or 0) for x in t), "book": d, "log": log}
    put(res, json.dumps(r, ensure_ascii=False)); return r
def measure(nodes, name, lo, hi):
    """Every version on the same months."""
    ds = [book(name, i) for i in range(lo, hi)]; jobs = [(n, d) for n in nodes for d in ds]; order = list(range(len(jobs))); random.Random(1).shuffle(order)
    out = dict(zip(order, pool(run, [jobs[i] for i in order]))); k = len(ds); return {n: [out[j * k + i] for i in range(k)] for j, n in enumerate(nodes)}
def score(rs):
    """Completely right; balances right; tokens for each completely right answer; tokens a run; steps a run."""
    rs = [r for r in rs if r]; n = max(1, len(rs)); right = sum(r["result"] == "right" for r in rs); tokens = sum(r["tokens"] for r in rs); return {"n": len(rs), "right": right / n, "near": sum(r["near"] for r in rs) / n, "each": tokens / right if right else None, "tokens": tokens / n, "steps": sum(r["turns"] for r in rs) / n}
def rank(rs): s = score(rs); return s["near"], s["right"], -s["tokens"]   # balances exactly right first: with seven rules to find, that shows the first one long before a whole month comes out right
def brief(rs): s = score(rs); return f"completely right {s['right']:4.0%}  balances right {s['near']:4.0%}  tokens {s['tokens']:,.0f}  steps {s['steps']:.0f}"
def learnt(rs):
    """For each house rule: of the customers it touches, how many balances were right, how many there were, and how many were just what ignoring the rule gives."""
    z = {r: [0, 0, 0] for r in RULES}
    for x in rs:
        for r, v in (x or {}).get("rules", {}).items(): z[r] = [a + b for a, b in zip(z[r], v)]
    return z
def found(rs, than=None): """The rules that were found: right for at least 80% of the customers they touch, and the template was not."""; z, o = learnt(rs), learnt(than or []); return [r for r, v in z.items() if v[1] and v[0] / v[1] >= .8 and not (o[r][1] and o[r][0] / o[r][1] >= .5)]

# ---------------------------------------------------------------- authors: agents who change the language
JOB = '''The company they work for has house rules that nobody wrote down, so agents who only know the goal get some balances wrong. You are shown past months with the balances that people signed off. Those are right. Work out from them what the house rules must be, and leave what you learn behind for the next agents.
How to find a rule: take one customer whose signed-off balance is not what the stated rules give. Look at the exact difference in pounds and pence, and at what is special about that customer's invoices, payments and messages. Then test your idea on every month with `try`, where you are told at once which balances are right and how far off the others are. A rule is right when it explains balances in several months and breaks none.
Not every month has every rule in it, and nobody knows how many there are. Never put a balance, an invoice number or a name from a past month into what you leave behind: the next agents get new months.'''
FRESH = '''Fresh agents, who remember nothing, will use your version on months that they and you have never seen, where customers word things in ways you have not seen either. They see the goal, the files and what you leave them, and they have a Python tool and a limited number of steps. What counts is how many balances they get exactly right, and how often the whole month is.'''
ABOUT = {"tacit": f'''You improve a language that other AI agents use to do a job. The language is a set of waypoints and words.
{JOB}
- A WORD is a Python function that agents can call from their own Python, with `import words; words.name(...)`, or by name like a tool. It returns a value, and may read the files in the current folder. Words may use other words the same way. Standard library only.
  It has a signature, such as `share(amount: Money, among: Count) -> List<Money>`, and rules that must ALWAYS be true of its result, such as `sum(result) == amount`. Both are checked every time it is used, and a word that breaks its promise is stopped, so agents can rely on what it gives. Before a word is accepted it is tried on many awkward values.
- A WAYPOINT is something an agent has to settle on its way to the goal. It has a question (`ask`), which can also say how to go about it and what to watch out for, and a type for its answer. Use one for what has to be read and understood, because code that looks for words in free text fails as soon as somebody writes it another way. A waypoint can also be answered `by` a word, such as `by: share_out(dates)`. Then it is worked out before any agent starts on it, and costs no steps.
- THE GOAL, `balances`, is there already. Its question and its check belong to people. But you may say which word works it out, with the edit `goal`, such as `by: total(rows)`. The word can be given the answers of waypoints. It must give Map<Money>: every customer's name with a balance. Then agents only do what is left to them, and nobody has to copy numbers by hand.
- Words read the files themselves, with `open("invoices.csv")` and so on. A word should take only what does not stand in the files, such as the answer of a waypoint.
{FRESH}
One word can do a whole part of the job, or all the arithmetic. Small words, one for each thing you learnt, are easier to correct, to share and to judge. Remove what does not help.''',
"notes": f'''You improve the notes that other AI agents are given before they do a job. You may write anything that helps: rules, advice, warnings, a method, code to copy.
{JOB}
{FRESH}'''}
EDIT = {"tacit": {"type": "object", "properties": {"op": {"type": "string", "enum": ["word", "waypoint", "goal", "remove"], "description": "word or waypoint: add it, or replace the one with that name. goal: say in `by` which word works out the goal, or leave `by` empty to have agents asked. remove: take a word or waypoint out"}, "name": {"type": "string"},
    "signature": {"type": "string", "description": "word: NAME(value: TYPE, ...) -> TYPE. If you leave it out, it is written for you from the code and the example. Types: Text, Int, Count (1 or more), Bool, Money (a Decimal of whole pennies), Date (a datetime.date), Table (a list of rows, each a dict of text), List<TYPE>, Map<TYPE> (a dict from text to TYPE), or a column written file.column: invoices.invoice is a value as it stands in that column of invoices.csv, and as a result it must really be there"},
    "always": {"type": "array", "items": {"type": "string"}, "description": "word: what must be true of `result` for EVERY value it could be given, and not only for your example. Python expressions that use `result` and the values it takes, such as sum(result) == amount. A wrong rule stops a good word, and a rule that is true of any answer does nothing. Leave it out if you know of none"},
    "says": {"type": "string", "description": "word: what it does, for an agent deciding whether to use it"}, "code": {"type": "string", "description": "word: Python that defines a function with the word's own name, with any imports and helpers it needs. It returns its value"},
    "example": {"type": "array", "items": {"type": "string"}, "description": "word: values to call it with, as text, one for each it takes. Needed whenever the function takes anything. Use values that really stand in the files: then the word is also tried on every other value in the same columns. It is run, and agents are shown what it really gave back"},
    "ask": {"type": "string", "description": "waypoint: what has to be settled here"}, "gives": {"type": "string", "description": "waypoint: the type of its answer, from the types above, such as List<invoices.invoice>. Text if left out"}, "by": {"type": "string", "description": "waypoint or goal: the word that answers it, with what it is given: earlier waypoints, b.period, b.customers, b.invoices, b.bank, b.rates or b.messages (the whole text of that file), or text in double quotes. Its result must be the type in `gives`, and for the goal Map<Money>. Leave it out to have agents asked"}, "after": {"type": "array", "items": {"type": "string"}, "description": "waypoint: waypoints that come first"},
    "checks": {"type": "array", "items": {"type": "string"}, "description": "waypoint: Tacit checks on the answer. Usually leave this out. Then the answer must have the type you gave, and values from a column must really be in it"}, "because": {"type": "string", "description": "what you saw that calls for this"}}, "required": ["op", "name", "because"]},
  "notes": {"type": "object", "properties": {"op": {"type": "string", "enum": ["notes"]}, "text": {"type": "string", "description": "the complete new notes"}, "because": {"type": "string", "description": "what you saw that calls for this"}}, "required": ["op", "text", "because"]}}
ABOUT["trails"] = ABOUT["tacit"] + "\nYou are one of a swarm. Every balance that its agents get exactly right strengthens the trail of the parts they had, and you may be shown the trails. You can `take` a part that another branch made, exactly as it is."
EDIT["trails"] = json.loads(json.dumps(EDIT["tacit"])); EDIT["trails"]["properties"]["op"] = {"type": "string", "enum": ["word", "waypoint", "goal", "remove", "take"], "description": "word or waypoint: add it, or replace the one with that name. goal: say in `by` which word works out the goal, or leave `by` empty to have agents asked. remove: take a word or waypoint out. take: add a part you were shown a trail of, with whatever it needs, exactly as it is"}
def clip(s, n): s = str(s); return s if len(s) <= n else s[:n * 2 // 3] + f"\n… {len(s) - n} characters left out …\n" + s[-n // 3:]
def story(r):
    """What one agent did, for an author to read, with what people signed off. Workers never see this."""
    s = []
    for x in events(r["log"]):
        if x["event"] == "turn": a = x["args"]; s.append(f"> {'the answer' if x['tool'] == 'arrive_balances' else x['tool'].replace('arrive_', 'reached ')}: " + clip(a.get("code") or a.get("value") or json.dumps(a, ensure_ascii=False), 900))
        if x["event"] == "arrive" and str(x["by"]).startswith("computed"): s.append(f"({x['name']} was {x['by'].replace('computed', 'worked out')}, with no step)"); continue
        if x["event"] == "not computed": s.append(f"({x['by']} could not work out {x['name']}: {clip(x['why'], 300)})")
        if x["event"] == "act" and s and s[-1].startswith("> "): s.append("  printed: " + clip(x.get("output") or "(nothing)", 500))
    z = truth(r["book"])["want"]; end = {"right": "Every balance was right.", "stopped": "It ran out of steps before its answer was accepted.", "wrong": "Wrong: " + "; ".join(f"{c} {(r['got'] or {}).get(c, 0) / 100:.2f}, signed off {z[c] / 100:.2f}" for c in r["bad"]) + ". The others were right."}[r["result"]]
    return f"MONTH {os.path.basename(r['book'])}. {end}\n" + clip("\n".join(s), 9000)
def files(d): return "\n".join(f"--- {n}\n" + open(f"{d}/{n}").read().strip() for n in sorted(os.listdir(d)) if os.path.isfile(f"{d}/{n}")) + "\n--- SIGNED OFF\n" + "\n".join(f"{c} {p / 100:.2f}" for c, p in truth(d)["want"].items())
def warmer(d, said):
    """How the printed balances compare with what was signed off. Silent unless every customer was printed."""
    want, got = truth(d)["want"], {}
    for c in want:
        m = re.findall(re.escape(c) + r"[^\w\-\n]{1,12}(?:Decimal\(')?(-?\d[\d,]*(?:\.\d+)?)(?![\d.]*\d)", said)
        if not m: return ""
        got[c] = round(float(m[-1].replace(",", "")) * 100)
    bad = [f"{c} is {abs(got[c] - want[c]) / 100:.2f} too {'high' if got[c] > want[c] else 'low'}" for c in want if got[c] != want[c]]; return f"{len(want) - len(bad)} of {len(want)} balances right." + (" " + "; ".join(bad) + "." if bad else "")
def talk(msgs, tools):
    q = {"messages": msgs, "tools": tools, "temperature": 0.9, "max_tokens": 16000}
    return json.load(urllib.request.urlopen(urllib.request.Request(URL + "/v1/chat/completions", json.dumps(q).encode(), {"Content-Type": "application/json"}), timeout=3600))
# ---------------------------------------------------------------- trails
def mark(L, k, n):
    """What a part is, whatever branch it is in. A word with other code is another word."""
    x = next(x for x in L["points" if k == "waypoint" else "words"] if x["name"] == n); return hashlib.sha256(json.dumps([k, n, *[x.get(a) for a in ("signature", "always", "code", "ask", "type", "by", "checks")]]).encode()).hexdigest()[:16]
FADE, DOUBT = .5, 4   # what is left of a trail after a generation that does not confirm it; how many sets of books of doubt each one starts with
def lay(trail, rs, g):
    """Every balance that is exactly right counts, and nothing that is only close. For each part: on the same months, what share of balances was right with it and without it, over every branch?"""
    for x in trail.values(): x["sum"] *= FADE; x["books"] *= FADE
    have = {n: {mark(lang(n), k, p): (k, p) for k, p in parts(lang(n))} for n in rs}; on = {}
    for n, r in rs.items():
        for x in r:
            if x: on.setdefault(x["book"], {})[n] = x["near"]
    for m, (k, p, n) in {m: (*kp, n) for n, h in have.items() for m, kp in h.items()}.items():
        x = trail.setdefault(m, {"kind": k, "name": p, "node": n, "sum": 0, "books": 0, "with": [0, 0], "without": [0, 0], "first": g})
        for d, got in on.items():
            a, b = [v for n, v in got.items() if m in have[n]], [v for n, v in got.items() if m not in have[n]]
            if not a or not b: continue
            x["sum"] += sum(a) / len(a) - sum(b) / len(b); x["books"] += 1; x["last"] = g
            for key, v in (("with", a), ("without", b)): x[key][0] += sum(v); x[key][1] += len(v)
    for x in trail.values(): x["strength"] = x["sum"] / (x["books"] + DOUBT)
    return trail
def strongest(trail, most=10):
    """The trails worth showing, strongest first. One name once: where two branches made a part of the same name, the stronger one."""
    out = []
    for m, x in sorted(trail.items(), key=lambda i: -i[1]["strength"]):
        if x["strength"] > .02 and len(out) < most and all(o["name"] != x["name"] for o in out): out.append({**x, "mark": m, "language": lang(x["node"])})
    return out
def signs(L, trail):
    """The trails, as an author reads them."""
    mine = {mark(L, k, p) for k, p in parts(L)}; s = ""
    for x in trail:
        what = next(y for y in x["language"]["points" if x["kind"] == "waypoint" else "words"] if y["name"] == x["name"]); extra = sorted(needs(x["language"], [x["name"]]) - {x["name"]})
        s += f"- {x['kind']} `{x['name']}`, strength {x['strength']:+.0%}: {x['with'][0] / max(1, x['with'][1]):.0%} of balances were right with it, and {x['without'][0] / max(1, x['without'][1]):.0%} without it." + (" It is in your language already.\n" if x["mark"] in mine else (f" It needs {', '.join(extra)}, which would come with it." if extra else "") + "\n" + json.dumps({k: v for k, v in what.items() if v}, indent=1, ensure_ascii=False) + "\n")
    return "TRAILS IN THIS SWARM\nEach is a part that some version has. The strength says how many more balances were right with it than without it, on the same months, over every branch. It fades unless new runs confirm it. It is a clue and not a proof: a part can look good because of what it came with. `take` adds one to your language exactly as it is.\n" + s
def take_in(L, edits, arm, d, trail=()):
    """Keep every edit that works, at once. Real authors had found five house rules and then lost most of them, because one small mistake meant that everything had to be sent again."""
    if not isinstance(edits, list) or not edits: return L, [], "`edits` must be a list with at least one edit in it."
    bad, tell = {}, []; ok = working(L, edits, arm, d, trail, bad); new = change(L, ok, arm, d, tell, trail) if ok else L; name = lambda e: "`" + str(e.get("name") or e.get("op")) + "`"
    now = "" if arm == "notes" else "\nYour version now has " + ("; ".join(x for x in (", ".join(f"the {k} `{n}`" for k, n in parts(new)), f"the goal worked out by `{new['by']}`" if new.get("by") else "agents asked for the goal") if x)) + "."
    return new, ok, "\n".join(x for x in ("Kept: " + ", ".join(map(name, ok)) + "." if ok else "", "Not kept:\n" + "\n".join(f"- {w}" for w in bad.values()) if bad else "", "Worth a look, if it matters:\n" + "\n".join(tell[:4]) if tell else "") if x) + (now if ok else "") + ("\nWhat is kept stays. `send` only what is new or still wrong." if bad else "")
def steady(node, *a):
    """One author's bad luck, or a mistake of ours, must not stop a swarm overnight. Nothing is saved, so that author is asked again if the stage is started again."""
    try: return author(node, *a)
    except Exception as e:
        with lock: count["authors lost"] = count.get("authors lost", 0) + 1
        import traceback; at = traceback.extract_tb(e.__traceback__)[-1]; why = f"{type(e).__name__}: {str(e)[:200]} (line {at.lineno})"; say(f"!! author {node} was lost: {why}"); put(f"{OUT}/nodes/{node}.lost", why); return None
def author(node, parent, runs, arm, past, trail=()):
    """One author, one parent, one child. Everything said is kept. Returns the child, or None if nothing usable came of it."""
    f = f"{OUT}/nodes/{node}.json"
    if os.path.exists(f): return node if get(f).get("language") else None
    L, r = lang(parent), dice("author", node); runs = [x for x in runs if x]; bad, good = [x for x in runs if x["result"] != "right"], [x for x in runs if x["result"] == "right"]
    see = r.sample(bad, min(2, len(bad))) + r.sample(good, min(1 if bad else 2, len(good))); rest = [x for x in bad + good if x not in see]; months = see + rest[:max(0, Z["show"] - len(see))]; at = {os.path.basename(x["book"]): x["book"] for x in sorted(months, key=lambda x: x["book"])}
    now = (L["notes"] or "(none yet)") if arm == "notes" else json.dumps({"waypoints": L["points"], "words": L["words"], "the goal is worked out by": L.get("by") or "(nothing yet: agents are asked)"}, indent=1, ensure_ascii=False)
    tried = "".join(f"- {h}\n" for h in past[-10:]); trail = [] if dice("blind", node).random() < .25 else list(trail); s = score(runs)
    ask = f"THE JOB\n{GOAL}\n\nTHE {'NOTES' if arm == 'notes' else 'LANGUAGE'} NOW\n{now}\n\nHOW FRESH AGENTS DID WITH IT, on {s['n']} months: {s['near']:.0%} of balances right, {s['right']:.0%} of months completely right. {sum(x['result'] == 'stopped' for x in runs)} ran out of steps (the limit is {STEPS}). They used {s['steps']:.0f} steps on average.\n" + (f"\nCHANGES MADE BEFORE, AND WHAT THEY DID\n{tried}" if tried else "") + (f"\n{signs(L, trail)}" if trail else "") + "\nSOME OF THOSE RUNS\n\n" + "\n\n".join(story(x) for x in see) + "\n\nPAST MONTHS, WITH WHAT PEOPLE SIGNED OFF\n\n" + "\n\n".join(f"MONTH {b}\n{files(d)}" for b, d in at.items()) + f"\n\nFind out what makes balances wrong, and change that. Keep what is already right. `try` runs your Python in the folder of one month, or of every month above at once. When it prints every customer with a balance, you are told which are right and how far off the others are. `send` what you have learnt as soon as you know it, one edit or several at a time: what works is kept at once, and you are told what is wrong with the rest. From then on `try` has your new words in it, so you can see what they do on every month. Give a reason for each edit: what you saw, and in which months. Call `done` when you have nothing to add. You have {AUTHOR} steps, and in the last {SEND} you can no longer `try`."
    tools = [{"type": "function", "function": {"name": "try", "description": "Run Python in the folder of a past month, or of all of them, one after the other. The files are there by name, and so are the words of the language with everything you have sent so far (`import words`). Print every customer with a balance to have them compared with what was signed off.", "parameters": {"type": "object", "properties": {"month": {"type": "string", "enum": ["all", *at]}, "code": {"type": "string"}}, "required": ["month", "code"]}}},
             {"type": "function", "function": {"name": "send", "description": "Make one edit or several. Each one that works is kept at once. You are told what is wrong with the others, and can send those again.", "parameters": {"type": "object", "properties": {"edits": {"type": "array", "items": EDIT[arm]}}, "required": ["edits"]}}},
             {"type": "function", "function": {"name": "done", "description": "You have nothing to add. What you sent, and what was kept, is your version.", "parameters": {"type": "object", "properties": {}}}}]
    msgs = [{"role": "system", "content": ABOUT[arm]}, {"role": "user", "content": ask}]; tokens = 0; kid = json.loads(json.dumps(L)); kept = []; shown = list(at.values()); why = "sent nothing that works"; half = f"{OUT}/nodes/{node}.half"; first = 0
    if os.path.exists(half): z = get(half); msgs, tokens, kid, kept, first = z["said"], z["tokens"], z["language"], z["kept"], z["step"]; say(f"author {node} carries on at step {first + 1}")
    for step in range(first, AUTHOR):
        if step > first: put(half, json.dumps({"step": step, "said": msgs, "tokens": tokens, "language": kid, "kept": kept}, ensure_ascii=False))     # the dearest thing to lose is an author at step 39
        last = step >= AUTHOR - SEND; left = AUTHOR - 1 - step
        try: m = talk(msgs, tools[1:] if last else tools)
        except Exception as e: m = {"error": type(e).__name__}
        if m.get("error"): say("!! author", node, str(m["error"])[:600]); put(f"{OUT}/nodes/{node}.lost", str(m["error"])); return None   # not saved, so it is tried again next time
        u = m.get("usage") or {}; tokens += (u.get("prompt_tokens") or 0) + (u.get("completion_tokens") or 0); m = m["choices"][0]["message"]; c = (m.get("tool_calls") or [None])[0]
        if not c: msgs += [{"role": "assistant", "content": m.get("content") or "(nothing)"}, {"role": "user", "content": "Call `send` or `done` now." if last else "Call `try`, `send` or `done`."}]; continue
        msgs.append({"role": "assistant", "content": m.get("content") or "", "tool_calls": [c]}); name = c["function"]["name"]
        try: a = json.loads(c["function"]["arguments"] or "{}"); a = a if isinstance(a, dict) else {}
        except ValueError: a = {}
        if name == "done" and kept: msgs.append({"role": "tool", "tool_call_id": c["id"], "content": "Thank you."}); break
        if name == "done": back = "Nothing you sent has been kept yet, so there is nothing to leave behind. `send` one thing you learnt first."
        elif name == "send":
            edits = a.get("edits")
            if isinstance(edits, str):
                try: edits = json.loads(edits)
                except ValueError: edits = None
            kid, ok, back = take_in(kid, edits, arm, shown, trail); kept += ok
        elif last: back = "There are no more tries. `send` what you learnt. One rule that is right is enough."
        else:
            f2 = f"{OUT}/tmp/{node}.tac"; put(f2, show(kid)); go = [(str(a.get("month")), at[str(a.get("month"))])] if str(a.get("month")) in at else list(at.items()); back = []
            for b, d in go: p = tacit("call", f2, "python", str(a.get("code") or ""), "--data", d); w = warmer(d, p.stdout); back.append(f"MONTH {b}. {w}\n" + clip((p.stdout + p.stderr).strip() or "(it printed nothing)", 6000 if len(go) == 1 else 1500))
            back = "\n\n".join(back)
        if left and not kept and step + 1 in (AUTHOR // 2, AUTHOR - SEND): back += "\n\nYou have not left anything behind yet. `send` what you are sure of now. You can go on after that."
        msgs.append({"role": "tool", "tool_call_id": c["id"], "content": back + (f"\n\n{left} steps left." + (" From now on you can only `send`, or call `done`." if left == SEND else "") if step >= AUTHOR // 2 else "")})
    if kept and show(kid) == show(L): kept, why = [], "changed nothing"
    final = list({(e.get("op"), e.get("name")): e for e in kept}.values())     # the last word on each part
    for e in final:
        if e.get("op") == "take": e["from"] = next(x["node"] for x in trail if x["name"] == e["name"])
    kid = kid if kept else None; put(f, json.dumps({"node": node, "parent": parent, "edits": final, "language": kid, "why not": "" if kid else why, "steps": step + 1, "tokens": tokens, "saw trails": [x["name"] for x in trail]}, indent=1, ensure_ascii=False)); put(f[:-5] + ".author.json", json.dumps(msgs, indent=1, ensure_ascii=False))
    for x in (half, f[:-5] + ".lost"):
        if os.path.exists(x): os.remove(x)
    return node if kid else None

# ---------------------------------------------------------------- generations
def base(): once(f"{OUT}/nodes/base.json", lambda: {"node": "base", "parent": None, "edits": [], "language": BASE}); return "base"
def lineage(n):
    out = []
    while n: x = get(f"{OUT}/nodes/{n}.json"); out.append(x); n = x["parent"]
    return out[::-1]
def evolve(tag, arm, start, gens, trail=None):
    """One swarm. It starts from one language, and is measured against that same start all the way."""
    f = f"{OUT}/grown/{tag}.json"
    if os.path.exists(f): return get(f)
    pop = Z["pop"]; hist, effect, trail = [], {}, trail or {}; m = measure([start], f"{tag}-0", 0, max(Z["show"], sum(Z["race"]))); elite, runs = [start], m
    hist.append({"generation": 0, "best": score(m[start]), "start": score(m[start]), "elite": [start]}); say(f"{tag} generation 0: {brief(m[start])}")
    for g in range(1, gens + 1):
        jobs = []
        for i in range(pop):
            p = elite[min(len(elite) - 1, int(dice(tag, g, i).expovariate(0.7)))]      # the better it did, the more often it is forked
            jobs.append((f"{tag}-g{g}-{i:02}", p, runs[p], arm, [effect[x["node"]] for x in lineage(p) if x["node"] in effect], strongest(trail) if arm == "trails" else ()))
        kids = [k for k in pool(steady, jobs) if k]; gone = [j[0] for j in jobs if not os.path.exists(f"{OUT}/nodes/{j[0]}.json")]
        if len(gone) > pop / 2:     # a swarm without authors cannot learn, and its report would say that Tacit failed
            say(f"!! STOP: {len(gone)} of {pop} authors of {tag} generation {g} never got an answer. Nothing is lost. When the server is right, start again: each carries on at the step where it was."); os._exit(7)
        alive = list(dict.fromkeys([start, *elite, *kids])); rs = {n: [] for n in alive}; done = 0
        for n in Z["race"]:
            got = measure(list(dict.fromkeys([start, *alive])), f"{tag}-{g}", done, done + n); done += n; [rs[k].extend(v) for k, v in got.items()]
            alive = sorted(alive, key=lambda k: rank(rs[k]), reverse=True)[:max(Z["keep"], math.ceil(len(alive) / 2))]
        for k in kids:
            x = get(f"{OUT}/nodes/{k}.json"); a, b = score(rs[k]), score([r for r in (rs.get(x["parent"]) or [])[:len(rs[k])]]); effect[k] = f"{'; '.join(str(e.get('op')) + ' ' + str(e.get('name') or '') + ' (' + clip(e.get('because') or '', 160) + ')' for e in x['edits'])}: balances right went from {b['near']:.0%} to {a['near']:.0%}, and completely right months from {b['right']:.0%} to {a['right']:.0%}, on the same {len(rs[k])} months"
        elite = alive[:Z["keep"]]; runs = {k: rs[k] for k in rs}
        if arm != "notes": lay(trail, rs, g)   # every language swarm is measured, and only one kind is told
        top = strongest(trail)
        if top: say(f"{tag} trails: " + ", ".join(f"{x['name']} {x['strength']:+.0%}" for x in top))
        hist.append({"generation": g, "best": score(rs[elite[0]]), "start": score(rs[start]), "elite": elite, "made": len(kids), "of": pop, "all": {k: score(v) for k, v in rs.items()}})
        say(f"{tag} generation {g}: {len(kids)} of {pop} new versions, best {elite[0]}  {brief(rs[elite[0]])}   | start: {brief(rs[start])}")
    m = measure(list(dict.fromkeys([start, *elite])), f"{tag}-pick", 0, Z["pick"]); best = max(m, key=lambda k: rank(m[k])); say(f"{tag} winner {best}  {brief(m[best])}   | start: {brief(m[start])}")
    z = {"tag": tag, "arm": arm, "start": start, "winner": best, "history": hist, "picked on": {k: score(v) for k, v in m.items()}, "effects": effect, "trails": dict(sorted(trail.items(), key=lambda x: -x[1].get("strength", 0)))}; put(f, json.dumps(z, indent=1, ensure_ascii=False)); return z
def swarms(): return [(f"{a}{r}", a) for r in range(1, Z["repeats"] + 1) for a in ARMS]

# ---------------------------------------------------------------- is a difference real?
def versus(a, b, what="right"):
    """How much better a is than b on the same months, with its 95% range, and an exact sign test over the months. `right`: months completely right. `near`: balances right."""
    v = (lambda x: float(x["result"] == "right")) if what == "right" else (lambda x: x["near"]); p = [v(x) - v(y) for x, y in zip(a, b) if x and y]; n = len(p); up, down = sum(x > 0 for x in p), sum(x < 0 for x in p); k = up + down
    r = random.Random(5); boot = sorted(sum(r.choices(p, k=n)) / n for _ in range(2000)) if n else [0]
    return {"n": n, "gain": sum(p) / max(1, n), "low": boot[int(.025 * len(boot))], "high": boot[min(len(boot) - 1, int(.975 * len(boot)))], "only first": up, "only second": down, "p": min(1, 2 * sum(math.comb(k, i) for i in range(min(up, down) + 1)) / 2 ** k) if k else 1}
def real(v, tests=1): return v["p"] < .05 / tests and v["gain"] > 0   # several tests at once share the 5%, or luck gets in
def gain(v): return f"{v['gain']:+.0%} ({v['low']:+.0%} to {v['high']:+.0%}), p={v['p']:.2g}"

# ---------------------------------------------------------------- stages
def doctor():
    """Can this machine and this model do it? Asks for nothing that the real run does not need."""
    ok = True
    def line(good, what, fix=""): nonlocal ok; ok &= bool(good); print(("  ok    " if good else "  FAIL  ") + what + ("" if good or not fix else f"\n          {fix}"), flush=True)
    put(f"{OUT}/tmp/hello.tac", show(BASE)); d = book("doctor", 0); c = tacit("check", f"{OUT}/tmp/hello.tac"); line(c.returncode == 0, "the template compiles", c.stdout + c.stderr)
    p = tacit("call", f"{OUT}/tmp/hello.tac", "python", "print(6*7, open('period.txt').read()[:9])", "--data", d); line("42 Month end" in p.stdout, "agents' Python runs in its sandbox", "It needs bubblewrap (`bwrap`) and unprivileged user namespaces. In Docker: --security-opt seccomp=unconfined --security-opt apparmor=unconfined.  " + (p.stdout + p.stderr)[-300:])
    tools = [{"type": "function", "function": {"name": n, "description": w, "parameters": {"type": "object", "properties": {"value": {"type": "string"}}, "required": ["value"]}}} for n, w in (("add", "Add two numbers, written like 2+2"), ("say", "Say something"))]
    def one(i):
        t = time.time()
        try: q = talk([{"role": "system", "content": "Always call exactly one tool."}, {"role": "user", "content": f"Work out {i}+{i}."}], tools)
        except Exception as e: q = {"error": type(e).__name__}
        c = ((q.get("choices") or [{}])[0].get("message") or {}).get("tool_calls"); return c and c[0]["function"]["name"] == "add" and "value" in c[0]["function"]["arguments"], time.time() - t, str(q.get("error") or q)[:400], (q.get("usage") or {}).get("completion_tokens") or 0
    a = one(1); line(a[0], f"the model calls a tool when asked ({a[1]:.1f}s)", f"The server said: {a[2]}\n          If it refuses tool_choice, set CHOICE=auto. If it needs a switch to stop thinking aloud, put it in EXTRA.")
    if a[0]: print(f"        a one-line answer took {a[3]} tokens." + (" It seems to be reasoning first. That is fine, but slower: see EXTRA in relay.py." if a[3] > 150 else ""))
    t = time.time(); many = pool(one, [(i,) for i in range(WORKERS * 2)]) if a[0] else []; good = sum(bool(x[0]) for x in many); line(a[0] and good >= min(len(many) * .97, len(many) - 1), f"{good} of {len(many)} calls came back right with {WORKERS} at once ({time.time() - t:.0f}s)", "Lower WORKERS, or look at the server's log. " + next((x[2] for x in many if not x[0]), ""))
    if a[0] and ok: once(f"{OUT}/nodes/base.json", lambda: {"node": "base", "parent": None, "edits": [], "language": BASE}); r = run("base", d); line(r, f"one whole run finished: {r and r['result']}, {r and r['turns']} steps, {r and r['tokens']:,} tokens"); x = r and tacit("replay", r["log"]); line(r and x.returncode == 0, "and it replays exactly with no model", x and x.stdout + x.stderr)
    if a[0] and ok:     # authors think longest and send most, so a limit that workers never meet can stop every one of them
        t = time.time(); n = steady("doctor-author", "base", [r], "tacit", []); x = f"{OUT}/nodes/doctor-author.json"; x = get(x) if os.path.exists(x) else None; line(x, f"one whole author finished: {(x or {}).get('steps', 0)} steps, {(x or {}).get('tokens', 0):,} tokens, {time.time() - t:.0f}s" + (", and left " + ", ".join(str(e.get("name") or e.get("op")) for e in x["edits"]) if n else ", and left nothing that works. That can happen"), "See the line above. If every try lasted equally long, something between here and the server closes long or silent connections.")
    print("ready" if ok else "not ready", flush=True); return ok
def hand():
    for n, L in perfect.LANGUAGES.items(): made(n, L, "written by hand, to see how far any swarm could get")
    return list(perfect.LANGUAGES)
def ceiling():
    """Before anything evolves: is there room to improve, can the best possible language use it, and does the form matter? Stops the experiment if the instrument is broken."""
    base(); m = measure(["base", *hand()], "ceiling", 0, Z["ceiling"]); s = {n: score(r) for n, r in m.items()}; [say(f"{n:19}", brief(r), "| rules right:", ", ".join(learnt_line(r))) for n, r in m.items()]
    T, B = s["base"], s["perfect-tacit"]; bad = []
    if B["right"] < .8: bad.append(f"the best possible language is completely right only {B['right']:.0%} of the time. Below 80%, answers are being lost to something other than missing knowledge, and no swarm could show what it learnt")
    if T["right"] > .2: bad.append(f"the template is completely right {T['right']:.0%} of the time. Above 20%, the house rules can be guessed, so finding them shows nothing")
    v = {n: {"right": versus(m["perfect-tacit"], m[n]), "near": versus(m["perfect-tacit"], m[n], "near")} for n in m if n != "perfect-tacit"}; put(f"{OUT}/ceiling.json", json.dumps({"score": s, "rules": {n: learnt(r) for n, r in m.items()}, "perfect-tacit against": v, "stop": bad}, indent=1))
    for n in ("perfect-notes", "perfect-notes-code", "perfect-word"): say(f"perfect tacit against {n}: completely right {gain(v[n]['right'])}; tokens for a right answer {s['perfect-tacit']['each'] or 0:,.0f} against {s[n]['each'] or 0:,.0f}")
    for b in bad: say("!! STOP:", b)
    return not bad or SIZE in ("smoke", "trial") or bool(os.environ.get("FORCE"))
def learnt_line(rs): return [f"{r} {v[0] / v[1]:.0%}" for r, v in learnt(rs).items() if v[1]]
def plan():
    one = sum((Z["pop"] + Z["keep"] + 1) / 2 ** j * n for j, n in enumerate(Z["race"])); S = len(swarms()); N = {"grow": S * (one * Z["gens"] + sum(Z["race"]) + Z["pick"] * (Z["keep"] + 1)), "exam": (5 + S) * Z["exam"], "path": S * 4 * Z["path"], "delta": 16 * Z["delta"], "join": one * Z["join"] + Z["pick"] * (Z["keep"] + 1) + 3 * Z["exam"]}; n = sum(N.values()); au = Z["pop"] * (S * Z["gens"] + Z["join"])
    done = [get(os.path.join(a, f)) for a, _, fs in os.walk(f"{OUT}/runs") for f in fs if f.endswith(".json")]; mean = lambda k: sum(r[k] for r in done) / max(1, len(done)); say(f"SIZE={SIZE}: about {n:,.0f} runs still to come ({', '.join(f'{k} {v:,.0f}' for k, v in N.items())}), and {au:,} authors.")
    if done: say(f"From {len(done)} runs so far: a run takes {mean('seconds'):.0f} seconds of model time and {mean('tokens'):,.0f} tokens, {mean('fresh'):,.0f} of them not cached. So about {n * mean('tokens') / 1e9:.1f} billion tokens, and {n * mean('seconds') / WORKERS / 3600:.1f} hours with {WORKERS} at once. Authors come on top: each has up to {AUTHOR} longer steps. Ours used about 800,000 tokens each, nearly all of them repeats that a prefix cache already has.")
def grow(): base(); jobs = [(t, a, "base", Z["gens"]) for t, a in swarms()]; list(cf.ThreadPoolExecutor(len(jobs)).map(lambda s: evolve(*s), jobs))
def winners(): return {t: get(f"{OUT}/grown/{t}.json")["winner"] for t, _ in swarms()}
def freeze(name="frozen", W=None):
    """Fingerprints of every language, taken before the exam months exist."""
    W = W or winners(); z = once(f"{OUT}/{name}.json", lambda: {"frozen": time.strftime("%F %T"), "winners": W, "languages": {n: hashlib.sha256(show(lang(n)).encode()).hexdigest() for n in ["base", *hand(), *W.values()]}})
    assert z["winners"] == W and all(hashlib.sha256(show(lang(n)).encode()).hexdigest() == h for n, h in z["languages"].items()), "a language changed after the freeze"
def closed(x, T, P): return (x["right"] - T["right"]) / (P["right"] - T["right"]) if P["right"] > T["right"] else 0
def exam():
    """The question that matters: fresh agents, months and messages nobody has seen. Each swarm's winner against the template, against notes, and against the best that is possible."""
    freeze(); W = winners(); H = hand(); m = measure(list(dict.fromkeys(["base", *H, *W.values()])), "exam", 0, Z["exam"]); T, P = score(m["base"]), score(m["perfect-tacit"]); out = {"languages": {n: score(m[n]) for n in ["base", *H]}, "rules": {n: learnt(r) for n, r in m.items()}, "swarms": {}}
    for n in ["base", *H]: say(f"{n:19}", brief(m[n]))
    for t, n in W.items():
        x = out["swarms"][t] = {"winner": n, "score": score(m[n]), "gap closed": closed(score(m[n]), T, P), "found": found(m[n], m["base"]), "against template": versus(m[n], m["base"]), "near against template": versus(m[n], m["base"], "near")}; say(f"{t:19}", brief(m[n]), f"| {x['gap closed']:.0%} of the gap closed, {len(x['found'])} of 7 rules found: {', '.join(x['found']) or 'none'}")
    for r in range(1, Z["repeats"] + 1):
        for a, b in (("tacit", "notes"), ("trails", "notes"), ("trails", "tacit")):
            if a in ARMS and b in ARMS: A, B = m[W[f"{a}{r}"]], m[W[f"{b}{r}"]]; v = out["swarms"][f"{a}{r}"][f"against {b}"] = {"right": versus(A, B), "near": versus(A, B, "near")}; say(f"{a}{r} against {b}{r}: completely right {gain(v['right'])}")
    put(f"{OUT}/exam.json", json.dumps(out, indent=1, ensure_ascii=False))
def best_tacit(): return max((t for t, a in swarms() if a != "notes"), key=lambda t: max((x["near"], x["right"]) for x in get(f"{OUT}/grown/{t}.json")["picked on"].values()))
def made(name, L, why): once(f"{OUT}/nodes/{name}.json", lambda: {"node": name, "parent": None, "edits": [], "language": L, "made by": why}); return name
def origin(n, part):
    """The edits that made this part what it is in the winner, oldest first."""
    return [{"node": x["node"], "because": (f"(taken from {e['from']}) " if e.get("from") else "") + str(e.get("because")), "op": e["op"]} for x in lineage(n) for e in x["edits"] if e.get("name") == part]
def path():
    """How did each winner get there? Every ancestor, from the template on, on the same months: which house rule did each change teach the swarm?"""
    W = winners(); L = {t: [x["node"] for x in lineage(n)] for t, n in W.items()}; m = measure(list(dict.fromkeys(n for l in L.values() for n in l)), "path", 0, Z["path"]); out = {}
    for t, l in L.items():
        out[t] = [{"node": n, "score": score(m[n]), "rules": learnt(m[n]), "found": found(m[n], m["base"]), "edits": [{k: e.get(k) for k in ("op", "name", "because", "from") if e.get(k)} for e in get(f"{OUT}/nodes/{n}.json")["edits"]]} for n in l]
        say(f"{t}: " + " -> ".join(f"{x['score']['near']:.0%} ({len(x['found'])} rules)" for x in out[t]))
    put(f"{OUT}/path.json", json.dumps(out, indent=1, ensure_ascii=False))
def delta():
    """What is each part worth? Taken out of the best winner, one at a time, and tried alone in the template."""
    freeze(); t = best_tacit(); w = winners()[t]; L = lang(w); P = parts(L)
    if not P: say("the winner is the template: there is no delta"); return put(f"{OUT}/delta.json", json.dumps({"swarm": t, "winner": w, "parts": []}))
    V = {}
    for k, n in P: V["without", n] = made(f"{w}.without.{n}", without(L, [n]), f"{w} without {n}"); V["only", n] = made(f"{w}.only.{n}", keep(L, needs(L, [n])), f"the template with {n}")
    if L.get("by"): V["without", "the goal worked out by a word"] = made(f"{w}.asked", {**L, "by": ""}, f"{w}, but agents are asked for the goal")
    m = measure(list(dict.fromkeys(["base", w, *V.values()])), "delta", 0, Z["delta"]); rows, tests = [], len(V); say("template", brief(m["base"])); say("winner  ", brief(m[w])); full = learnt(m[w])
    for k, n in [*P, *[("step", n) for _, n in V if n.startswith("the goal")]]:
        a = versus(m[w], m[V["without", n]], "near"); b = versus(m[V["only", n]], m["base"], "near") if ("only", n) in V else None; less = learnt(m[V["without", n]])
        lost = [r for r in RULES if full[r][1] and full[r][0] / full[r][1] - less[r][0] / max(1, less[r][1]) >= .4]   # the house rules that this part carries
        rows.append({"kind": k, "name": n, "lost without it": a, "gained alone": b, "matters": real(a, tests) or bool(b and real(b, tests)), "carries": lost, "tokens without it": score(m[V["without", n]])["tokens"], "goes with it": sorted(leaves_with(L, n) - {n}) if k != "step" else [], "needs": sorted(needs(L, [n]) - {n}) if k != "step" else [], "history": origin(w, n)})
        say(f"{k:9} {n:24} balances lost without it {gain(a)}" + (f"   gained alone {gain(b)}" if b else "") + (f"   carries: {', '.join(lost)}" if lost else "") + ("   MATTERS" if rows[-1]["matters"] else ""))
    put(f"{OUT}/delta.json", json.dumps({"swarm": t, "winner": w, "tests": tests, "template": score(m["base"]), "score": score(m[w]), "parts": rows}, indent=1, ensure_ascii=False))
def join():
    """The swarms come together. Starting from the best winner, authors are shown what left a trail in every other swarm, and may take it. Does that reach further than any swarm alone?"""
    G = {t: get(f"{OUT}/grown/{t}.json") for t, a in swarms() if a != "notes"}; start = winners()[best_tacit()]; all_trails = {}
    for g in G.values():
        for k, x in g["trails"].items():
            if k not in all_trails or x.get("strength", 0) > all_trails[k].get("strength", 0): all_trails[k] = x
    z = evolve("join", "trails", start, Z["join"], all_trails); n = z["winner"]; freeze("frozen-join", {**winners(), "join": n}); m = measure(list(dict.fromkeys(["base", "perfect-tacit", start, n])), "join-exam", 0, Z["exam"]); v = versus(m[n], m[start]); u = versus(m[n], m[start], "near")
    say("best swarm alone", brief(m[start])); say("together        ", brief(m[n])); say(f"together against alone: completely right {gain(v)}")
    put(f"{OUT}/join.json", json.dumps({"start": start, "winner": n, "score": {k: score(r) for k, r in m.items()}, "rules": {k: learnt(r) for k, r in m.items()}, "found": {k: found(r, m["base"]) for k, r in m.items()}, "against alone": v, "near against alone": u, "took": [{"name": e["name"], "from": e["from"]} for x in lineage(n) for e in x["edits"] if e.get("from")]}, indent=1, ensure_ascii=False))
def report():
    import report as r; r.write(sys.modules[__name__])
freeze_binary = f"{here}/../target/release/tacit"
if not os.path.exists(T):
    if not os.path.exists(freeze_binary): raise SystemExit("build Tacit first: cargo build --release")
    os.makedirs(OUT, exist_ok=True); shutil.copy(freeze_binary, T)
if __name__ == "__main__":
    only = open(f"{OUT}/lock", "w")
    try: fcntl.flock(only, fcntl.LOCK_EX | fcntl.LOCK_NB)
    except OSError: raise SystemExit(f"another run is already at work in {OUT}")
    sys.modules["evolve"] = sys.modules[__name__]; S = {f.__name__: f for f in (doctor, ceiling, plan, grow, exam, path, delta, join, report)}
    if DO == "all":
        if not doctor(): sys.exit(1)
        for s in (ceiling, plan, grow, exam, path, delta, join, report):
            say("=====", s.__name__)
            if s() is False: say("Stopped, as PLAN.md says. Send back what there is."); report(); break
    elif DO in S: sys.exit(1) if S[DO]() is False else None
    else: raise SystemExit(__doc__)
