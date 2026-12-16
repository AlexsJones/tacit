"""Does a language that agents evolve help them reach the right outcome, and can we show how?

usage: evolve.py OUT STAGE      stages, in order:  doctor  calibrate  plan  grow  exam  delta  again  report      (or: all)
SIZE=smoke|small|full   WORKERS=32 (runs at once)   MAX_RUNS=0 (no limit)   MODEL_URL=http://127.0.0.1:8140 (relay.py)
Every stage can be stopped and started again. Nothing finished is run twice.

The outcome   People's answers decide. An agent's run is right only if every customer's balance is right. Nothing else counts as success.
The language  A set of waypoints and words. Everyone starts from the same baseline template: one waypoint, which is the goal, and no words.
A generation  Authors see how fresh agents did with a language, and change it: add, change or remove waypoints and words. Good languages are
              forked more. Every version is then measured by fresh agents on books nobody has seen, and the best go on.
The control   The same loop, with the same money, where authors may only write plain notes for the next agent. If notes do as well,
              then it is the practice that helps and not the language.
The trails    The same loop again, with the same money, where a right outcome leaves a trail on every part that was there. Authors see the trails of the
              whole swarm, and may take a part from another branch. One author in four never sees them, so the swarm does not settle too soon.
The delta     What the winner has that the baseline does not. Each part is taken out of the winner, and put alone into the baseline, and measured."""
import ast, concurrent.futures as cf, gzip, hashlib, json, math, os, random, re, secrets, shutil, subprocess, sys, threading, time, urllib.request
here = os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0, f"{here}/../bench/swarm"); import books
if len(sys.argv) < 3: raise SystemExit(__doc__)
OUT, DO = os.path.abspath(sys.argv[1]), sys.argv[2]; URL = os.environ.get("MODEL_URL", "http://127.0.0.1:8140"); T = f"{OUT}/tacit"; KINDS = books.KINDS
WORKERS, MAX_RUNS, STEPS = int(os.environ.get("WORKERS", "32")), int(os.environ.get("MAX_RUNS", "0")), int(os.environ.get("STEPS", "24"))
SIZES = {  # pop: new versions a generation. keep: how many go on. race: books in each round; the worse half drops out after each
    "smoke": dict(pop=2, keep=1, gens=1, race=[1, 1], repeats=1, pick=2, exam=3, delta=2, level=2),
    "trial": dict(pop=4, keep=2, gens=2, race=[2, 2], repeats=1, pick=4, exam=6, delta=3, level=4),   # two generations, so that trails can be seen
    "small": dict(pop=10, keep=3, gens=4, race=[4, 8], repeats=1, pick=24, exam=120, delta=60, level=16),
    "medium": dict(pop=20, keep=5, gens=6, race=[6, 10, 16], repeats=2, pick=48, exam=240, delta=120, level=32),
    "full": dict(pop=32, keep=6, gens=8, race=[6, 12, 24], repeats=4, pick=96, exam=400, delta=240, level=48)}
SIZE = os.environ.get("SIZE", "small"); Z = SIZES[SIZE]; ARMS = tuple(os.environ.get("ARMS", "tacit,trails,notes").split(","))
RULES = open(f"{here}/../bench/swarm/rules.txt").read().strip()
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
FILES = "".join(f'    {n}: Text = file("{f}")\n' for n, f in (("period", "period.txt"), ("customers", "customers.csv"), ("invoices", "invoices.csv"), ("credits", "credits.csv"), ("bank", "bank.csv"), ("rates", "rates.csv")))
BASE = {"points": [], "words": [], "notes": ""}

# ---------------------------------------------------------------- files
AUTHOR, SEND = int(os.environ.get("AUTHOR", 20)), 8   # steps one author has, and how many of them are only for sending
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
    w = [x["name"] for x in L["words"]]; using = " using " + ", ".join(["python", *w]); s = PYTHON
    for x in L["words"]:
        if x.get("signature"): s += f'tool {x["signature"]} {lit(described(x), True)}' + (" always " + ", ".join(map(lit, x["always"])) if x["always"] else "") + f' = python {lit(x["code"])} alone\n'
        else: s += f'tool {x["name"]}({", ".join(p + ": Text" for p in x["takes"])}) {lit(described(x), True)} = python {lit(x["code"] + ALONE.replace("{}", x["name"]))} alone\n'   # from before words had signatures
    s += "context Books {\n" + FILES + "}\nagent solve(b: Books) {\n    reach balances within " + str(STEPS) + " {\n"
    for p in L["points"]: s += f'        waypoint {p["name"]}: {p.get("type") or "Text"} {lit(p["ask"], True)}' + (f' after {", ".join(p["after"])}' if p["after"] else "") + using + (f' by {p["by"]}' if p.get("by") else "") + f' requires {", ".join(p["checks"])}\n'
    ask = RULES + (f"\n\nNotes from agents who did this before you, on other books:\n{L['notes']}" if L["notes"] else "")
    after = [p["name"] for p in L["points"]]
    return s + f"        waypoint balances: Text {lit(ask, True)}" + (f' after {", ".join(after)}' if after else "") + using + ' requires printed("python", "word", balances)\n    }\n}\n'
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
    return {"points": [{**p, "after": [a for a in p["after"] if a in names], **({"by": p["by"] if given(p["by"]) <= set(names) else ""} if p.get("by") else {})} for p in L["points"] if p["name"] in names], "words": [w for w in L["words"] if w["name"] in names], "notes": L["notes"]}
def without(L, names): gone = set().union(*(leaves_with(L, n) for n in names)); return keep(L, {n for _, n in parts(L)} - gone)
NAME = re.compile(r"[a-z][a-z0-9_]{0,39}$"); TAKEN = {"python", "balances", "word", "words", "answer", "open", "search", "printed", "file", "b"}
def function(n, code):
    """The names of the values a word takes, from the code itself."""
    try: body = ast.parse(code).body; compile(code, n, "exec")
    except (SyntaxError, ValueError) as err: raise ValueError(f"the code of `{n}` is not valid Python: {err}")
    f = next((x for x in body if isinstance(x, ast.FunctionDef) and x.name == n), None)
    if not f: raise ValueError(f"the code of `{n}` must define a function called `{n}`, which returns its value")
    if not all(isinstance(x, (ast.Import, ast.ImportFrom, ast.FunctionDef, ast.ClassDef, ast.Assign, ast.AnnAssign)) or isinstance(x, ast.Expr) and isinstance(x.value, ast.Constant) for x in body): raise ValueError(f"outside its functions, the code of `{n}` may only import and set names. It must not run anything by itself")
    if f.args.vararg or f.args.kwarg or f.args.kwonlyargs: raise ValueError(f"`{n}` must take plain values, without * or **")
    return [a.arg for a in f.args.posonlyargs + f.args.args]
SIGN = re.compile(r"\s*(\w+)\s*\((.*)\)\s*->\s*(.+?)\s*$", re.S); tried = {}
def attack(L, x, d):
    """Every promise a word makes, tried on many awkward values from the books the author was shown. No model."""
    f = f"{OUT}/tmp/{hashlib.sha256(show(L).encode()).hexdigest()[:16]}.tac"; k = (hashlib.sha256(show(keep(L, needs(L, [x["name"]]))).encode()).hexdigest(), x["name"], d)
    if k not in tried:
        put(f, show(L)); p = tacit("attack", f, x["name"], "--data", d, "--start", json.dumps([x["example"]] if x["takes"] else []), "--tries", "250", "--json")
        try: tried[k] = json.loads(p.stdout.strip().splitlines()[-1])[0]
        except (ValueError, IndexError): tried[k] = {"error": clip(p.stdout + p.stderr, 600)}
    return tried[k]
def change(L, edits, arm, d=None, tell=None, trail=()):
    """A new version, or why not. New words are run on their examples in the first folder of `d`, and attacked in all of them. What an author should think about goes into `tell`."""
    d = [d] if isinstance(d, str) else d or [book("sample", 0, {"kinds": 3, "size": 26})]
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
        if op not in ("word", "waypoint"): raise ValueError("`op` must be word, waypoint or remove")
        if op == "waypoint" and (n == "balances" or n.startswith("arrive")): raise ValueError(f"`{n}` cannot be used as a name: the goal, `balances`, is already there as the last waypoint, and is not yours to change. Name a waypoint after what it settles on the way there")
        if not NAME.match(n) or n in TAKEN: raise ValueError(f"`{n}` cannot be used as a name: lower case letters, digits and _, and not one of {sorted(TAKEN)}")
        if n in {x for k, x in parts(L) if k != op}: raise ValueError(f"`{n}` is already the name of another part")
        if op == "word":
            code = str(e.get("code") or "").strip("\n"); x = {"name": n, "says": str(e.get("says") or "").strip(), "code": code, "example": [str(v) for v in e.get("example") or []], "gives": "?"}
            if not x["says"] or not code.strip(): raise ValueError(f"the word `{n}` needs both `says` and `code`")
            x["takes"] = function(n, code)
            m = SIGN.match(str(e.get("signature") or "")); x["signature"], x["always"] = "", [str(r).strip() for r in e.get("always") or [] if str(r).strip()]
            if not m: raise ValueError(f"the word `{n}` needs a `signature`, like `{n}({', '.join(a + ': Text' for a in x['takes'])}) -> Text`")
            if m[1] != n: raise ValueError(f"the signature of `{n}` is for `{m[1]}`")
            named = re.findall(r"(\w+)\s*:", m[2])
            if named != x["takes"]: raise ValueError(f"the signature of `{n}` takes ({', '.join(named)}), and its code takes ({', '.join(x['takes'])}). They must be the same, in the same order")
            x["signature"] = f"{n}({' '.join(m[2].split())}) -> {' '.join(m[3].split())}"
            for r in x["always"]:
                try: compile(r, "rule", "eval")
                except (SyntaxError, ValueError) as err: raise ValueError(f"the rule `{r}` of `{n}` is not a Python expression: {err}")
            if len(x["example"]) != len(x["takes"]): raise ValueError(f"`example` of `{n}` must have {len(x['takes'])} value(s), one for each of: {', '.join(x['takes']) or 'nothing'}")
            if any(not NAME.match(t) for t in x["takes"]): raise ValueError(f"`takes` of `{n}` must be plain lower case names")
            lost = calls(x["code"]) - {w["name"] for w in L["words"]} - {str(d.get("name")) for d in edits if isinstance(d, dict) and d.get("op") == "word"}
            if lost: raise ValueError(f"`{n}` uses words that do not exist: {', '.join(sorted(lost))}")
            key = "words"
        else:
            x = {"name": n, "ask": str(e.get("ask") or "").strip(), "after": [str(a) for a in e.get("after") or []], "type": str(e.get("gives") or "Text").strip(), "by": str(e.get("by") or "").strip(), "checks": [str(c) for c in e.get("checks") or []] or [f'printed("python", "word", {n})']}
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
        if not out.startswith("IT GIVES ") and "\nIT GIVES " not in out: raise ValueError(f"`{x['name']}` failed on its example: {clip((out + ' ' + p.stderr).strip(), 900)}" + (". A rule may use `result`, the values the word takes, and other words as words.NAME" if "working it out failed: NameError" in out else ""))
        x["gives"] = ("\n" + out).split("\nIT GIVES ", 1)[1]
        if x["gives"] == "None": raise ValueError(f"`{x['name']}` gave back None on its example. It must return its value, and not print it")
        x["gives"] = x["gives"] if len(x["gives"]) <= 240 else x["gives"][:240] + " ..."
        if not x.get("signature"): continue
        seen = [attack(L, x, b) for b in d]; bad = next((a for a in seen if a.get("error") or a.get("broke")), None)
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
            except (ValueError, TypeError, AttributeError) as x: why[id(e)] = f"{e.get('name') if isinstance(e, dict) else e}: {x}"
    return ok
def lang(node): return get(f"{OUT}/nodes/{node}.json")["language"]
def program(node):
    f = f"{OUT}/nodes/{node}.tac"
    if not os.path.exists(f): put(f, show(lang(node)))
    return f

# ---------------------------------------------------------------- books, and how an agent did on them
def level(): return get(f"{OUT}/level.json")
def book(name, i, hard=None):
    d = f"{OUT}/books/{name}/{i:04}"; h = hard or level()
    if not os.path.exists(f"{d}.want"): r = dice("book", name, i); put(f"{d}.want", books.make(d, f"{SEED}/{name}/{i}", r.sample(KINDS, h["kinds"]), h["size"]) + "\n")
    return d
def read(s): return {re.sub(r"\s+", " ", n).strip(" ;,"): int(v.replace(",", "").replace(".", "")) for n, v in re.findall(r"([^;]+?)[\s:£]+(-?[\d,]+\.\d\d)\s*(?:;|$)", s or "")}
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
    want, got = read(open(f"{d}.want").read()), read(str(v[-1])) if v else None
    r = {"result": "stopped" if got is None else "right" if got == want else "wrong", "near": sum((got or {}).get(c) == x for c, x in want.items()) / len(want), "bad": [c for c, x in want.items() if (got or {}).get(c) != x] if got else [],
         "turns": len(t), "tokens": sum((x.get("prompt") or 0) + (x.get("output") or 0) for x in t), "fresh": sum((x.get("prompt") or 0) - (x.get("cached") or 0) + (x.get("output") or 0) for x in t), "book": d, "log": log}
    put(res, json.dumps(r)); return r
def measure(nodes, name, lo, hi, hard=None):
    """Every version on the same books."""
    ds = [book(name, i, hard) for i in range(lo, hi)]; jobs = [(n, d) for n in nodes for d in ds]; order = list(range(len(jobs))); random.Random(1).shuffle(order)
    out = dict(zip(order, pool(run, [jobs[i] for i in order]))); k = len(ds); return {n: [out[j * k + i] for i in range(k)] for j, n in enumerate(nodes)}
def score(rs): rs = [r for r in rs if r]; n = max(1, len(rs)); return (sum(r["result"] == "right" for r in rs) / n, sum(r["near"] for r in rs) / n, -sum(r["tokens"] for r in rs) / n)
def brief(rs): s = score(rs); return f"right {s[0]:4.0%}  balances right {s[1]:4.0%}  tokens {-s[2]:,.0f}"

# ---------------------------------------------------------------- authors: agents who change the language
ABOUT = {"tacit": '''You improve a language that other AI agents use to do a job. The language is a set of waypoints and words.
- A WAYPOINT is something an agent has to reach on its way to the goal. It has a question (`ask`), which can also say how to go about it and what to watch out for, and checks the program makes before it accepts an answer. The goal, `balances`, is already there as the last waypoint, and you cannot change it. A waypoint of your own is worth having when it makes agents settle something they otherwise get wrong, or puts the work in a better order.
- A WORD is a Python function that agents can call from their own Python, with `import words; words.name(...)`, or by name like a tool. It returns a value, and may read the files in the current folder. Words may use other words the same way. Standard library only.
  It has a signature, such as `share(amount: Money, among: Count) -> List<Money>`, and rules that must ALWAYS be true of its result, such as `sum(result) == amount`. Both are checked every time it is used, and a word that breaks its promise is stopped, so agents can rely on what it gives. Before a word is accepted it is tried on hundreds of awkward values. Write the rules from the rules of the job, and not from your code: a good rule is one that a careless version of this word would break. `result is not None` and the like do nothing, because the type says that already.
- A waypoint can be answered `by` a word, such as `by: share_out(dates)`. Then it is worked out before any agent starts on it, and costs no steps. Agents are only asked if the word fails. That is the best end for a step you are sure of.
Fresh agents, who remember nothing, will use your version on books that they and you have never seen, with other kinds of mess. They see the goal, the files, the waypoints and the words, and they have a Python tool and a limited number of steps. Only one thing counts: how often their final answer is completely right.
Follow the rules of the job, and not only the cases in front of you. A word can be small, or do a whole part of the job: what counts is that agents get further in fewer steps. Remove what does not help: every waypoint costs steps, and so does every word that agents have to find out about. Look at what went wrong before you decide, and try your code on the real books with `try` before you send it.''',
"notes": '''You improve the notes that other AI agents are given before they do a job. You may write anything that helps: advice, warnings, a method, code to copy.
Fresh agents, who remember nothing, will read your notes and work on books that they and you have never seen, with other kinds of mess. They see the goal, the files and your notes, and they have a Python tool and a limited number of steps. Only one thing counts: how often their final answer is completely right.
Follow the rules of the job, and not only the cases in front of you. Look at what went wrong before you decide, and try any code on the real books with `try` before you send it.'''}
EDIT = {"tacit": {"type": "object", "properties": {"op": {"type": "string", "enum": ["word", "waypoint", "remove"], "description": "word or waypoint: add it, or replace the one with that name. remove: take it out"}, "name": {"type": "string"},
    "signature": {"type": "string", "description": "word: NAME(value: TYPE, ...) -> TYPE. Types: Text, Int, Count (1 or more), Bool, Money (a Decimal of whole pennies), Date (a datetime.date), Table (a list of rows, each a dict of text), List<TYPE>, Map<TYPE> (a dict from text to TYPE), or a column written file.column: bank.reference is a value as it stands in that column of bank.csv, and as a result it must really be there"},
    "always": {"type": "array", "items": {"type": "string"}, "description": "word: what must be true of `result` for EVERY value it could be given, and not only for your example. Python expressions that use `result` and the values it takes, such as sum(result) == amount. A wrong rule stops a good word, and a rule that is true of any answer does nothing. Leave it out if you know of none"},
    "says": {"type": "string", "description": "word: what it does, for an agent deciding whether to use it"}, "code": {"type": "string", "description": "word: Python that defines a function with the word's own name, with any imports and helpers it needs. It returns its value"},
    "example": {"type": "array", "items": {"type": "string"}, "description": "word: values to call it with, as text, one for each it takes. Needed whenever the function takes anything. Use values that really stand in the files: then the word is also tried on every other value in the same columns. It is run, and agents are shown what it really gave back"},
    "ask": {"type": "string", "description": "waypoint: what has to be settled here"}, "gives": {"type": "string", "description": "waypoint: the type of its answer, from the types above. Text if left out"}, "by": {"type": "string", "description": "waypoint: the word that answers it, with what it is given: earlier waypoints, b.period, b.customers, b.invoices, b.credits, b.bank or b.rates (the whole text of that file), or text in double quotes. Its result must be the type in `gives`. Leave it out to have agents asked"}, "after": {"type": "array", "items": {"type": "string"}, "description": "waypoint: waypoints that come first"},
    "checks": {"type": "array", "items": {"type": "string"}, "description": "waypoint: Tacit checks on the answer. Usually leave this out. The answer must then have been printed by Python or a word"}, "because": {"type": "string", "description": "what you saw that calls for this"}}, "required": ["op", "name", "because"]},
  "notes": {"type": "object", "properties": {"op": {"type": "string", "enum": ["notes"]}, "text": {"type": "string", "description": "the complete new notes"}, "because": {"type": "string", "description": "what you saw that calls for this"}}, "required": ["op", "text", "because"]}}
ABOUT["trails"] = ABOUT["tacit"] + "\nYou are one of a swarm. Where its agents were completely right, the parts they had leave a trail, and you may be shown the trails. You can `take` a part that another branch made, exactly as it is."
EDIT["trails"] = json.loads(json.dumps(EDIT["tacit"])); EDIT["trails"]["properties"]["op"] = {"type": "string", "enum": ["word", "waypoint", "remove", "take"], "description": "word or waypoint: add it, or replace the one with that name. remove: take it out. take: add a part you were shown a trail of, with whatever it needs, exactly as it is"}
def clip(s, n): s = str(s); return s if len(s) <= n else s[:n * 2 // 3] + f"\n… {len(s) - n} characters left out …\n" + s[-n // 3:]
def story(r):
    """What one agent did, for an author to read. People's answer is never in it, only which balances are wrong."""
    s = []
    for x in events(r["log"]):
        if x["event"] == "turn": a = x["args"]; s.append(f"> {'the answer' if x['tool'] == 'arrive_balances' else x['tool'].replace('arrive_', 'reached ')}: " + clip(a.get("code") or a.get("value") or json.dumps(a, ensure_ascii=False), 900))
        if x["event"] == "arrive" and str(x["by"]).startswith("computed"): s.append(f"({x['name']} was {x['by'].replace('computed', 'worked out')}, with no step)"); continue
        if x["event"] == "not computed": s.append(f"({x['by']} could not work out {x['name']}: {clip(x['why'], 300)})")
        if x["event"] == "act" and s and s[-1].startswith("> "): s.append("  printed: " + clip(x.get("output") or "(nothing)", 500))
    end = {"right": "Its answer was completely right.", "stopped": "It ran out of steps before its answer was accepted.", "wrong": f"Its answer was wrong for: {', '.join(r['bad'])}."}[r["result"]]
    return f"BOOKS {os.path.basename(r['book'])}. {end}\n" + clip("\n".join(s), 9000)
def files(d): return "\n".join(f"--- {n}\n" + clip(open(f"{d}/{n}").read().strip(), 4000) for n in sorted(os.listdir(d)) if os.path.isfile(f"{d}/{n}"))
def warmer(d, said):
    """How close the printed balances are: which are right and which are wrong, never what they should be. Silent unless every customer was printed."""
    want = read(open(f"{d}.want").read()); got = {}
    for c in want:
        m = re.findall(re.escape(c) + r"[^\w\-\n]{1,12}(?:Decimal\(')?(-?[\d,]+\.\d\d)(?!\d)", said)
        if not m: return ""
        got[c] = int(m[-1].replace(",", "").replace(".", ""))
    bad = [c for c in want if got[c] != want[c]]
    return f"\n\nBALANCES RIGHT: {len(want) - len(bad)} of {len(want)}." + (f" Wrong for: {', '.join(bad)}." if bad else " All right.")
class Think(Exception): """Good enough to keep, with something worth a second look."""
def talk(msgs, tools):
    q = {"messages": msgs, "tools": tools, "temperature": 0.9, "max_tokens": 12000}
    return json.load(urllib.request.urlopen(urllib.request.Request(URL + "/v1/chat/completions", json.dumps(q).encode(), {"Content-Type": "application/json"}), timeout=3600))
# ---------------------------------------------------------------- trails
def mark(L, k, n):
    """What a part is, whatever branch it is in. A word with other code is another word."""
    x = next(x for x in L["points" if k == "waypoint" else "words"] if x["name"] == n); return hashlib.sha256(json.dumps([k, n, *[x.get(a) for a in ("signature", "always", "code", "ask", "type", "by", "checks")]]).encode()).hexdigest()[:16]
FADE, DOUBT = .5, 4   # what is left of a trail after a generation that does not confirm it; how many sets of books of doubt each one starts with
def lay(trail, rs, g):
    """Only a completely right outcome counts. For each part: on the same books, how much more often were agents right with it than without it, over every branch?"""
    for x in trail.values(): x["sum"] *= FADE; x["books"] *= FADE
    have = {n: {mark(lang(n), k, p): (k, p) for k, p in parts(lang(n))} for n in rs}; on = {}
    for n, r in rs.items():
        for x in r:
            if x: on.setdefault(x["book"], {})[n] = x["result"] == "right"
    for m, (k, p, n) in {m: (*kp, n) for n, h in have.items() for m, kp in h.items()}.items():
        x = trail.setdefault(m, {"kind": k, "name": p, "node": n, "sum": 0, "books": 0, "with": [0, 0], "without": [0, 0], "first": g})
        for d, got in on.items():
            a, b = [v for n, v in got.items() if m in have[n]], [v for n, v in got.items() if m not in have[n]]
            if not a or not b: continue
            x["sum"] += sum(a) / len(a) - sum(b) / len(b); x["books"] += 1; x["last"] = g
            for key, v in (("with", a), ("without", b)): x[key][0] += sum(v); x[key][1] += len(v)
    for x in trail.values(): x["strength"] = x["sum"] / (x["books"] + DOUBT)
    return trail
def strongest(trail, most=6):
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
        s += f"- {x['kind']} `{x['name']}`, strength {x['strength']:+.0%}: agents were right {x['with'][0]} of {x['with'][1]} times with it, and {x['without'][0]} of {x['without'][1]} without it." + (" It is in your language already.\n" if x["mark"] in mine else (f" It needs {', '.join(extra)}, which would come with it." if extra else "") + "\n" + json.dumps({k: v for k, v in what.items() if v}, indent=1, ensure_ascii=False) + "\n")
    return "TRAILS IN THIS SWARM\nEach is a part that some version has. The strength says how much more often agents were completely right with it than without it, on the same books, over every branch. It fades unless new runs confirm it. It is a clue and not a proof: a part can look good because of what it came with. `take` adds one to your language exactly as it is.\n" + s
def author(node, parent, runs, arm, past, trail=()):
    """One author, one parent, one child. Everything said is kept. Returns the child, or None if nothing usable came of it."""
    f = f"{OUT}/nodes/{node}.json"
    if os.path.exists(f): return node if get(f).get("language") else None
    L, r = lang(parent), dice("author", node); runs = [x for x in runs if x]; bad, good = [x for x in runs if x["result"] != "right"], [x for x in runs if x["result"] == "right"]
    see = r.sample(bad, min(2, len(bad))) + r.sample(good, min(1 if bad else 2, len(good))); at = {os.path.basename(x["book"]): x["book"] for x in see}
    now = (L["notes"] or "(none yet)") if arm == "notes" else json.dumps({"waypoints": L["points"], "words": L["words"]}, indent=1, ensure_ascii=False)
    tried = "".join(f"- {h}\n" for h in past[-8:]); trail = [] if dice("blind", node).random() < .25 else list(trail)
    ask = f"THE JOB\n{RULES}\n\nTHE {'NOTES' if arm == 'notes' else 'LANGUAGE'} NOW\n{now}\n\nHOW FRESH AGENTS DID WITH IT, on {len(runs)} sets of books: {sum(x['result'] == 'right' for x in runs)} completely right, {sum(x['result'] == 'wrong' for x in runs)} wrong, {sum(x['result'] == 'stopped' for x in runs)} out of steps (the limit is {STEPS}). They used {sum(x['turns'] for x in runs) / max(1, len(runs)):.0f} steps on average.\n" + (f"\nCHANGES MADE BEFORE, AND WHAT THEY DID\n{tried}" if tried else "") + (f"\n{signs(L, trail)}" if trail else "") + "\nSOME OF THOSE RUNS\n\n" + "\n\n".join(story(x) for x in see) + "\n\nTHE FILES THEY WORKED ON\n\n" + "\n\n".join(f"BOOKS {b}\n{files(d)}" for b, d in at.items()) + f"\n\nFind out what stops agents from being right more often, and change that. Your job is to leave something behind that helps the next agent, and not to do these books yourself. One {'piece of advice' if arm == 'notes' else 'word or waypoint'} that settles one thing agents get wrong is worth sending. When code you `try` prints every customer's balance, you are told which are right. You have {AUTHOR} steps, and the last {SEND} are only for sending. `send` your edits as soon as you have something: you are told everything that is wrong with them, and can send again. One to four edits, each with a reason."
    tools = [{"type": "function", "function": {"name": "try", "description": "Run Python in the folder of one of the sets of books above, with the current words. Print what you want to see.", "parameters": {"type": "object", "properties": {"books": {"type": "string", "enum": list(at)}, "code": {"type": "string"}}, "required": ["books", "code"]}}},
             {"type": "function", "function": {"name": "send", "description": "Make your edits. If they do not compile you are told why, and can send again.", "parameters": {"type": "object", "properties": {"edits": {"type": "array", "items": EDIT[arm]}}, "required": ["edits"]}}}]
    msgs = [{"role": "system", "content": ABOUT[arm]}, {"role": "user", "content": ask}]; tokens = 0; kid = sent = warned = None; why = "ran out of steps"; shown = list(at.values())
    for step in range(AUTHOR):
        last = step >= AUTHOR - SEND
        try: d = talk(msgs, tools[1:] if last else tools)
        except Exception as e: d = {"error": type(e).__name__}
        if d.get("error"): say("!! author", node, str(d["error"])[:200]); return None   # not saved, so it is tried again next time
        u = d.get("usage") or {}; tokens += (u.get("prompt_tokens") or 0) + (u.get("completion_tokens") or 0); m = d["choices"][0]["message"]; c = (m.get("tool_calls") or [None])[0]
        if not c: msgs += [{"role": "assistant", "content": m.get("content") or "(nothing)"}, {"role": "user", "content": "Call `send` now." if last else "Call `try` or `send`."}]; continue
        msgs.append({"role": "assistant", "content": m.get("content") or "", "tool_calls": [c]})
        try: a = json.loads(c["function"]["arguments"] or "{}"); a = a if isinstance(a, dict) else {}
        except ValueError: a = {}
        if c["function"]["name"] == "send":
            try:
                edits = a.get("edits"); edits = json.loads(edits) if isinstance(edits, str) else edits; sent = edits or sent
                tell = []; kid = change(L, edits, arm, shown, tell, trail)
                if show(kid) == show(L): raise ValueError("that changes nothing")
                why = ""
                if tell and not warned and step < AUTHOR - 2: warned = kid, edits; raise Think("\n".join(tell)) 
                msgs.append({"role": "tool", "tool_call_id": c["id"], "content": "accepted"}); break
            except Think as e: back = f"This works, and is kept as it is if you send nothing better. Before you settle:\n{e}\nSend your edits once more, with a better rule or better code if one of these matters, or exactly as they are."
            except (ValueError, TypeError, AttributeError) as e:
                # Everything that is wrong, at once. Told one mistake at a time, authors ran out of steps, and wrote empty rules to get past.
                kid = None; bad = {}; fine = working(L, edits, arm, shown, trail, bad) if isinstance(edits, list) else []
                back = "Not accepted yet.\n" + ("\n".join(f"- {w}" for w in bad.values()) if bad else f"- {e}") + (f"\nNothing is wrong with: {', '.join(str(x.get('name')) for x in fine)}. Send those again with the rest." if fine and bad else "")
        elif last: back = "There are no more tries. `send` the edits that help most. One word or one piece of advice that works is enough."
        else:
            d = at.get(str(a.get("books")), next(iter(at.values()))); p = tacit("call", program(parent), "python", str(a.get("code") or ""), "--data", d); back = clip((p.stdout + p.stderr).strip() or "(it printed nothing)", 5000) + warmer(d, p.stdout)
        msgs.append({"role": "tool", "tool_call_id": c["id"], "content": back + (f"\n\n{AUTHOR - 1 - step} steps left." + (" From now on you can only `send`." if step >= AUTHOR - SEND - 1 else "") if step >= AUTHOR // 2 else "")})
    if not kid and warned: kid, edits = warned; why = ""
    if not kid and sent:
        edits = working(L, sent, arm, shown, trail)
        if edits and show(now := change(L, edits, arm, shown, None, trail)) != show(L): kid, why = now, f"{len(sent) - len(edits)} of {len(sent)} edits did not work and were left out"
    for e in edits if kid else []:
        if e.get("op") == "take": e["from"] = next(x["node"] for x in trail if x["name"] == e["name"])
    put(f, json.dumps({"node": node, "parent": parent, "edits": edits if kid else [], "language": kid, "why not": why, "tokens": tokens, "saw trails": [x["name"] for x in trail]}, indent=1, ensure_ascii=False)); put(f[:-5] + ".author.json", json.dumps(msgs, indent=1, ensure_ascii=False))
    return node if kid else None

# ---------------------------------------------------------------- generations
def base(): once(f"{OUT}/nodes/base.json", lambda: {"node": "base", "parent": None, "edits": [], "language": BASE}); return "base"
def lineage(n):
    out = []
    while n: x = get(f"{OUT}/nodes/{n}.json"); out.append(x); n = x["parent"]
    return out[::-1]
def evolve(tag, arm, start, gens, hard=None, pop=None):
    """One swarm. It starts from one language, and is measured against that same start all the way."""
    f = f"{OUT}/grown/{tag}.json"
    if os.path.exists(f): return get(f)
    pop = pop or Z["pop"]; hist, effect, trail = [], {}, {}; m = measure([start], f"{tag}-0", 0, sum(Z["race"][:2]), hard); elite, runs = [start], m
    hist.append({"generation": 0, "best": score(m[start]), "start": score(m[start]), "elite": [start]}); say(f"{tag} generation 0: {brief(m[start])}")
    for g in range(1, gens + 1):
        jobs = []
        for i in range(pop):
            p = elite[min(len(elite) - 1, int(dice(tag, g, i).expovariate(0.7)))]      # the better it did, the more often it is forked
            jobs.append((f"{tag}-g{g}-{i:02}", p, runs[p], arm, [effect[x["node"]] for x in lineage(p) if x["node"] in effect], strongest(trail) if arm == "trails" else ()))
        kids = [k for k in pool(author, jobs) if k]; alive = list(dict.fromkeys([start, *elite, *kids])); rs = {n: [] for n in alive}; done = 0
        for n in Z["race"]:
            got = measure(list(dict.fromkeys([start, *alive])), f"{tag}-{g}", done, done + n, hard); done += n; [rs[k].extend(v) for k, v in got.items()]
            alive = sorted(alive, key=lambda k: score(rs[k]), reverse=True)[:max(Z["keep"], math.ceil(len(alive) / 2))]
        for k in kids:
            x = get(f"{OUT}/nodes/{k}.json"); a, b = score(rs[k]), score([r for r in (rs.get(x["parent"]) or [])[:len(rs[k])]]); effect[k] = f"{'; '.join(str(e.get('op')) + ' ' + str(e.get('name') or '') + ' (' + clip(e.get('because') or '', 160) + ')' for e in x['edits'])}: completely right went from {b[0]:.0%} to {a[0]:.0%} on the same {len(rs[k])} sets"
        elite = alive[:Z["keep"]]; runs = {k: rs[k] for k in rs}
        if arm != "notes": lay(trail, rs, g)   # every language swarm is measured, and only one kind is told
        top = strongest(trail)
        if top: say(f"{tag} trails: " + ", ".join(f"{x['name']} {x['strength']:+.0%}" for x in top))
        hist.append({"generation": g, "best": score(rs[elite[0]]), "start": score(rs[start]), "elite": elite, "made": len(kids), "of": pop, "all": {k: [len(v), *score(v)] for k, v in rs.items()}})
        say(f"{tag} generation {g}: {len(kids)} of {pop} new versions, best {elite[0]}  {brief(rs[elite[0]])}   | start: {brief(rs[start])}")
    m = measure(list(dict.fromkeys([start, *elite])), f"{tag}-pick", 0, Z["pick"], hard); best = max(m, key=lambda k: score(m[k])); say(f"{tag} winner {best}  {brief(m[best])}   | start: {brief(m[start])}")
    z = {"tag": tag, "arm": arm, "start": start, "winner": best, "history": hist, "picked on": {k: score(v) for k, v in m.items()}, "effects": effect, "trails": sorted(trail.values(), key=lambda x: -x.get("strength", 0))}; put(f, json.dumps(z, indent=1, ensure_ascii=False)); return z
def swarms(): return [(f"{a}{r}", a) for r in range(1, Z["repeats"] + 1) for a in ARMS]

# ---------------------------------------------------------------- is a difference real?
def versus(a, b):
    """Right with a, minus right with b, on the same books. With its 95% range, and an exact sign test."""
    p = [((x["result"] == "right") - (y["result"] == "right")) for x, y in zip(a, b) if x and y]; n = len(p); up, down = p.count(1), p.count(-1); k = up + down
    r = random.Random(5); boot = sorted(sum(r.choices(p, k=n)) / n for _ in range(2000)) if n else [0]
    return {"n": n, "gain": (up - down) / max(1, n), "low": boot[int(.025 * len(boot))], "high": boot[min(len(boot) - 1, int(.975 * len(boot)))], "only first": up, "only second": down, "p": min(1, 2 * sum(math.comb(k, i) for i in range(min(up, down) + 1)) / 2 ** k) if k else 1}
def real(v, tests=1): return v["p"] < .05 / tests and v["gain"] > 0   # several tests at once share the 5%, or luck gets in

# ---------------------------------------------------------------- stages
def doctor():
    """Can this machine and this model do it? Asks for nothing that the real run does not need."""
    ok = True
    def line(good, what, fix=""): nonlocal ok; ok &= bool(good); print(("  ok    " if good else "  FAIL  ") + what + ("" if good or not fix else f"\n          {fix}"), flush=True)
    put(f"{OUT}/tmp/hello.tac", show(BASE)); d = book("doctor", 0, {"kinds": 2, "size": 26}); c = tacit("check", f"{OUT}/tmp/hello.tac"); line(c.returncode == 0, "the baseline template compiles", c.stdout + c.stderr)
    p = tacit("call", f"{OUT}/tmp/hello.tac", "python", "print(6*7, open('period.txt').read()[:9])", "--data", d); line("42 Month end" in p.stdout, "agents' Python runs in its sandbox", "It needs bubblewrap (`bwrap`) and unprivileged user namespaces. In Docker: --security-opt seccomp=unconfined --security-opt apparmor=unconfined.  " + (p.stdout + p.stderr)[-300:])
    tools = [{"type": "function", "function": {"name": n, "description": w, "parameters": {"type": "object", "properties": {"value": {"type": "string"}}, "required": ["value"]}}} for n, w in (("add", "Add two numbers, written like 2+2"), ("say", "Say something"))]
    def one(i):
        t = time.time()
        try: q = talk([{"role": "system", "content": "Always call exactly one tool."}, {"role": "user", "content": f"Work out {i}+{i}."}], tools)
        except Exception as e: q = {"error": type(e).__name__}
        c = ((q.get("choices") or [{}])[0].get("message") or {}).get("tool_calls"); return c and c[0]["function"]["name"] == "add" and "value" in c[0]["function"]["arguments"], time.time() - t, str(q.get("error") or q)[:400], (q.get("usage") or {}).get("completion_tokens") or 0
    a = one(1); line(a[0], f"the model calls a tool when asked ({a[1]:.1f}s)", f"The server said: {a[2]}\n          If it refuses tool_choice, set CHOICE=auto. If it needs a switch to stop thinking aloud, put it in EXTRA.")
    if a[0]: print(f"        a one-line answer took {a[3]} tokens." + (" It seems to be reasoning first. That is fine, but slower: see EXTRA in relay.py." if a[3] > 150 else ""))
    t = time.time(); many = pool(one, [(i,) for i in range(WORKERS * 2)]) if a[0] else []; good = sum(bool(x[0]) for x in many); line(a[0] and good >= len(many) * .97, f"{good} of {len(many)} calls came back right with {WORKERS} at once ({time.time() - t:.0f}s)", "Lower WORKERS, or look at the server's log. " + next((x[2] for x in many if not x[0]), ""))
    if a[0] and ok: once(f"{OUT}/nodes/base.json", lambda: {"node": "base", "parent": None, "edits": [], "language": BASE}); r = run("base", d); line(r, f"one whole run finished: {r and r['result']}, {r and r['turns']} steps, {r and r['tokens']:,} tokens"); x = r and tacit("replay", r["log"]); line(r and x.returncode == 0, "and it replays exactly with no model", x and x.stdout + x.stderr)
    print("ready" if ok else "not ready", flush=True); return ok
LEVELS = [(2, 26), (4, 26), (6, 26), (8, 26), (8, 50), (8, 90), (8, 150)]
def calibrate():
    """Find books that are hard enough. If the baseline is nearly always right, or never, no language could be seen to help."""
    if os.path.exists(f"{OUT}/level.json"): return say("level", level())
    base(); seen, i = {}, 1
    while i not in seen:
        k, n = LEVELS[i]; m = measure(["base"], f"level{i}", 0, Z["level"], {"kinds": k, "size": n})["base"]; seen[i] = score(m)[0]; say(f"level {i}: {k} kinds of mess, {n} invoices: {brief(m)}")
        i = min(i + 1, len(LEVELS) - 1) if seen[i] > .6 else max(i - 1, 0) if seen[i] < .3 else i
    i = min(seen, key=lambda j: abs(seen[j] - .45)); hard = min(i + 1, len(LEVELS) - 1)
    put(f"{OUT}/level.json", json.dumps({"kinds": LEVELS[i][0], "size": LEVELS[i][1], "baseline": seen[i], "tried": seen, "harder": {"kinds": LEVELS[hard][0], "size": LEVELS[hard][1]}})); say("chosen:", level())
    if not .2 <= seen[i] <= .75: say("!! WARNING: the baseline is outside 20% to 75%, so a better language may not show. Changing STEPS is another way to set the difficulty.")
def plan():
    one = sum((Z["pop"] + Z["keep"] + 1) / 2 ** j * n for j, n in enumerate(Z["race"])); grow = len(ARMS) * Z["repeats"] * (one * Z["gens"] + sum(Z["race"][:2]) + Z["pick"] * Z["keep"]); ex = (1 + len(swarms())) * Z["exam"]; de = 24 * Z["delta"]; ag = 2 * one * max(1, Z["gens"] // 2); n = grow + ex + de + ag
    done = [get(os.path.join(a, f)) for a, _, fs in os.walk(f"{OUT}/runs") for f in fs if f.endswith(".json")]; t = sum(r["tokens"] for r in done) / max(1, len(done)); w = sum(r["fresh"] for r in done) / max(1, len(done))
    say(f"SIZE={SIZE}: about {n:,.0f} runs (grow {grow:,.0f}, exam {ex:,.0f}, delta up to {de:,.0f}, again {ag:,.0f}), and {len(ARMS) * Z['repeats'] * Z['gens'] * Z['pop']:,} authors.")
    if done: say(f"From {len(done)} runs so far, a run uses {t:,.0f} tokens, of which {w:,.0f} are not already in the server's cache. In all about {n * t / 1e9:.2f} billion, {n * w / 1e9:.2f} billion uncached. Authors come on top.")
def grow(): base(); pool_of_swarms = [(t, a, "base", Z["gens"]) for t, a in swarms()]; [evolve(*s) for s in pool_of_swarms] if SIZE == "smoke" else list(cf.ThreadPoolExecutor(len(pool_of_swarms)).map(lambda s: evolve(*s), pool_of_swarms))
def winners(): return {t: get(f"{OUT}/grown/{t}.json")["winner"] for t, _ in swarms()}
def freeze():
    """Fingerprints of every language, taken before the exam books exist."""
    W = winners(); z = once(f"{OUT}/frozen.json", lambda: {"frozen": time.strftime("%F %T"), "winners": W, "languages": {n: hashlib.sha256(show(lang(n)).encode()).hexdigest() for n in ["base", *W.values()]}})
    assert z["winners"] == W and all(hashlib.sha256(show(lang(n)).encode()).hexdigest() == h for n, h in z["languages"].items()), "a language changed after the freeze"
def exam():
    """The question that matters: fresh agents, unseen books, the evolved language against the baseline and against notes."""
    freeze(); W = winners(); m = measure(list(dict.fromkeys(["base", *W.values()])), "exam", 0, Z["exam"]); out = {"baseline": score(m["base"]), "swarms": {}}; say("baseline   ", brief(m["base"]))
    for t, n in W.items(): v = versus(m[n], m["base"]); out["swarms"][t] = {"winner": n, "score": score(m[n]), "against baseline": v}; say(f"{t:11}", brief(m[n]), f"| against baseline {v['gain']:+.0%} ({v['low']:+.0%} to {v['high']:+.0%}), p={v['p']:.2g}")
    for r in range(1, Z["repeats"] + 1):
        for a, b in (("tacit", "notes"), ("trails", "notes"), ("trails", "tacit")):
            if a in ARMS and b in ARMS: v = versus(m[W[f"{a}{r}"]], m[W[f"{b}{r}"]]); out["swarms"][f"{a}{r}"][f"against {b}"] = v; say(f"{a}{r} against {b}{r}: {v['gain']:+.0%} ({v['low']:+.0%} to {v['high']:+.0%}), p={v['p']:.2g}")
    put(f"{OUT}/exam.json", json.dumps(out, indent=1))
def best_tacit(): return max((t for t, a in swarms() if a != "notes"), key=lambda t: max(x[0] for x in get(f"{OUT}/grown/{t}.json")["picked on"].values()))
def made(name, L, why): once(f"{OUT}/nodes/{name}.json", lambda: {"node": name, "parent": None, "edits": [], "language": L, "made by": why}); return name
def origin(n, part):
    """The edits that made this part what it is in the winner, oldest first."""
    return [{"node": x["node"], "because": (f"(taken from {e['from']}) " if e.get("from") else "") + str(e.get("because")), "op": e["op"]} for x in lineage(n) for e in x["edits"] if e.get("name") == part]
def delta():
    """How did the winner get there? Each difference from the baseline is removed from the winner, and tried alone in the baseline."""
    freeze(); t = best_tacit(); w = winners()[t]; L = lang(w); P = parts(L)
    if not P: say("the winner is the baseline: there is no delta"); return put(f"{OUT}/delta.json", json.dumps({"swarm": t, "winner": w, "parts": []}))
    V = {}
    for k, n in P: V["without", n] = made(f"{w}.without.{n}", without(L, [n]), f"{w} without {n}"); V["only", n] = made(f"{w}.only.{n}", keep(L, needs(L, [n])), f"the baseline with {n}")
    for k, name in (("word", "all words"), ("waypoint", "all waypoints")):
        g = [n for q, n in P if q == k]
        if g: V["without", name] = made(f"{w}.without.{name.replace(' ', '-')}", without(L, g), f"{w} without {name}")
    m = measure(list(dict.fromkeys(["base", w, *V.values()])), "delta", 0, Z["delta"]); rows, tests = [], len(V); say("baseline", brief(m["base"])); say("winner  ", brief(m[w]))
    for k, n in [*P, *[("group", n) for x, n in V if n.startswith("all ")]]:
        a = versus(m[w], m[V["without", n]]); b = versus(m[V["only", n]], m["base"]) if ("only", n) in V else None
        rows.append({"kind": k, "name": n, "lost without it": a, "gained alone": b, "matters": real(a, tests) or bool(b and real(b, tests)), "goes with it": sorted(leaves_with(L, n) - {n}) if k != "group" else [], "needs": sorted(needs(L, [n]) - {n}) if k != "group" else [], "history": origin(w, n)})
        say(f"{k:9} {n:24} lost without it {a['gain']:+.0%} ({a['low']:+.0%} to {a['high']:+.0%})" + (f"   gained alone {b['gain']:+.0%} ({b['low']:+.0%} to {b['high']:+.0%})" if b else "") + ("   MATTERS" if rows[-1]["matters"] else ""))
    core = needs(L, [r["name"] for r in rows if r["matters"] and r["kind"] != "group"]); c = made(f"{w}.core", keep(L, core), f"only the parts of {w} that were shown to matter, and what they need")
    mc = measure([c], "delta", 0, Z["delta"]); v = versus(mc[c], m[w]); u = versus(mc[c], m["base"]); say(f"core ({len(core)} of {len(P)} parts)", brief(mc[c]), f"| against winner {v['gain']:+.0%}, against baseline {u['gain']:+.0%}")
    put(f"{OUT}/delta.json", json.dumps({"swarm": t, "winner": w, "tests": tests, "baseline": score(m["base"]), "score": score(m[w]), "parts": rows, "core": {"node": c, "parts": sorted(core), "score": score(mc[c]), "against winner": v, "against baseline": u}}, indent=1, ensure_ascii=False))
def again():
    """Does knowing the delta make the next swarm better? Two new swarms on harder books: one from the baseline, one from what was shown to matter."""
    d = get(f"{OUT}/delta.json")
    if not (d.get("core") or {}).get("parts"): return say("nothing was shown to matter, so there is nothing to start the next swarm from")
    h = level()["harder"]; g = max(1, Z["gens"] // 2); r = [evolve(n, "tacit", s, g, h, max(2, Z["pop"] // 2)) for n, s in (("again-cold", "base"), ("again-warm", d["core"]["node"]))]
    m = measure(list(dict.fromkeys(["base", *[x["winner"] for x in r], d["core"]["node"]])), "again-exam", 0, Z["delta"], h); a, b = (m[x["winner"]] for x in r); v = versus(b, a); say(f"next swarm, warm against cold: {v['gain']:+.0%} ({v['low']:+.0%} to {v['high']:+.0%})")
    put(f"{OUT}/again.json", json.dumps({"books": h, "baseline": score(m["base"]), "core, before any more growing": score(m[d["core"]["node"]]), "cold": {"winner": r[0]["winner"], "score": score(a)}, "warm": {"winner": r[1]["winner"], "score": score(b)}, "warm against cold": v, "cold runs": sum(len(x["all"][k]) and x["all"][k][0] for x in r[0]["history"] if "all" in x for k in x["all"])}, indent=1))
def report():
    import report as r; r.write(sys.modules[__name__])
freeze_binary = f"{here}/../target/release/tacit"
if not os.path.exists(T):
    if not os.path.exists(freeze_binary): raise SystemExit("build Tacit first: cargo build --release")
    os.makedirs(OUT, exist_ok=True); shutil.copy(freeze_binary, T)
if __name__ == "__main__":
    sys.modules["evolve"] = sys.modules[__name__]; S = {f.__name__: f for f in (doctor, calibrate, plan, grow, exam, delta, again, report)}
    if DO == "all":
        if not doctor(): sys.exit(1)
        for s in (calibrate, plan, grow, exam, delta, again, report): say("=====", s.__name__); s()
    elif DO in S: sys.exit(1) if S[DO]() is False else None
    else: raise SystemExit(__doc__)
