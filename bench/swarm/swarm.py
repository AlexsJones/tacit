"""The swarm. Every step can be stopped and started again, and nothing finished is run twice.
usage: swarm.py OUT grow|lone|together|merge|choose|exam|remove|cost|pilot|pilot-grow     MODEL_URL in the environment, default http://127.0.0.1:8131"""
import concurrent.futures as cf, csv, hashlib, json, os, random, re, secrets, shutil, subprocess, sys, time
here = os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0, here)
import books
OUT, DO = os.path.abspath(sys.argv[1]), sys.argv[2]; URL = os.environ.get("MODEL_URL", "http://127.0.0.1:8131"); T = f"{OUT}/tacit"; K = books.KINDS
RULES = open(f"{here}/rules.txt").read().strip()
LOOK = '''tool python(code: Text) "Run Python to explore and calculate. It can read the files but not change them. Print what you want to see." = python """
import sys
exec(compile(sys.argv[1], "code", "exec"))
"""
'''
FILES = "".join(f'    {n}: Text = file("{f}")\n' for n, f in (("period", "period.txt"), ("customers", "customers.csv"), ("invoices", "invoices.csv"), ("credits", "credits.csv"), ("bank", "bank.csv"), ("rates", "rates.csv")))
GROW = 'context Books {\n' + FILES + '    note: Text = file("note.txt")\n    wrong: Text = file("wrong.txt")\n}\nagent solve(b: Books) {\n    reach balances within 30 coins 10 {\n        waypoint balances: Text """' + RULES + '''
You are also growing a language that other workers will use, on books that may be messy in ways these are not. So your words must follow the rules above, not only the data in front of you. You can see every file already, so start making words at once: a word can be improved later, but a run that ends without words leaves nothing behind. Make small words that each do one job and build on them. A word can run without an error and still miss everything, so check what each one prints on real values from the files. The last word must be called month_end, take nothing, and print the whole answer.""" requires printed("month_end", balances)
    }
}
'''
PLAIN = LOOK + 'context Books {\n' + FILES + '}\nagent solve(b: Books) {\n    reach balances within 24 {\n        waypoint balances: Text """' + RULES + '''""" using python requires printed("python", "word", balances)
    }
}
'''
# Until a word called month_end exists, a check cannot name it. "word" accepts any word, and the runner insists on the name.
# An answer people have already marked wrong cannot be claimed again.
GROW = GROW.replace('requires printed("month_end", balances)', 'requires printed("word", balances), balances != b.wrong')
def put(f, s): os.makedirs(os.path.dirname(f), exist_ok=True); open(f + ".new", "w").write(s); os.replace(f + ".new", f)
def tacit(*a, **k): return subprocess.run([T, *a], capture_output=True, text=True, **k)
def events(f): return [json.loads(l) for l in open(f)] if os.path.exists(f) else []
def cut(f):
    """The service refused or could not be reached. That is no fault of the worker, so the run is wound back to just before it."""
    e = events(f); i = next((i for i, x in enumerate(e) if x["event"] == "turn" and x["tool"] == "!error"), None); why = str(e[i]["args"]) if i is not None else ""
    if not re.search(r"\b402\b|Insufficient Balance|no answer after|Too many requests|rate_limit", why): return ""
    put(f, "".join(json.dumps(x, ensure_ascii=False, separators=(",", ":")) + "\n" for x in e[:i])); return why
def done(f): e = events(f); return bool(e) and e[-1]["event"] == "end"
def read(s): return {re.sub(r"\s+", " ", n).strip(" ;,"): int(v.replace(",", "").replace(".", "")) for n, v in re.findall(r"([^;]+?)[\s:£]+(-?[\d,]+\.\d\d)\s*(?:;|$)", s or "")}
def answer(log): v = [e["value"] for e in events(log) if e["event"] == "commit" and e["name"] == "balances" and e["ok"]]; return str(v[-1]) if v else None
def mark(got, want): return "stopped" if got is None else "right" if read(got) == read(want) else "wrong"
def spent(logs):
    t = [e for f in logs for e in events(f) if e["event"] == "turn"]; p, c, o = (sum(e.get(k, 0) or 0 for e in t) for k in ("prompt", "cached", "output"))
    return {"runs": len(logs), "turns": len(t), "tokens": p + o, "dollars at peak": round(((p - c) * 1.32 + c * .044 + o * 3.96) / 1e6, 3)}
def book(d, seed, kinds):
    if not os.path.exists(f"{d}.want"): put(f"{d}.want", books.make(d, seed, kinds) + "\n"); put(f"{d}.kinds", " | ".join(kinds))
    return open(f"{d}.want").read().strip()
def within_budget():
    """MOST is in dollars at the off-peak price, which is half the peak one. Reached: stop everything, and nothing is lost."""
    most = float(os.environ.get("MOST", "9")); now = spent([os.path.join(a, f) for a, _, fs in os.walk(OUT) for f in fs if f.endswith(".jsonl")])["dollars at peak"] / 2
    if now >= most: print(f"!! ${now:.2f} spent, and the agreed ceiling is ${most:.2f}. Stopped.", flush=True); os._exit(5)
def run(prog, data, log, temp=0.0):
    cut(log)
    if done(log): return
    within_budget()
    os.makedirs(os.path.dirname(log), exist_ok=True)
    for _ in range(3):
        p = tacit("run", prog, "--data", data, "--model", URL, "--out", log, "--temp", str(temp), "--policy", "eager", *(["--resume", log] if events(log) else []))
        why = cut(log)
        if "Insufficient" in why or "402" in why: print("!! the model service is out of credit. Everything so far is kept: run the same command again to carry on.", flush=True); os._exit(4)
        if done(log): return
        time.sleep(20 if why else 3)
    print("!! unfinished", log, p.stderr[-300:], flush=True)
def month_end(lang, data):
    """What the language's own last word says about some books. No model."""
    assert os.path.exists(lang) and os.path.exists(f"{data}/bank.csv"), f"missing: {lang} or {data}"
    p = tacit("call", lang, "month_end", "--data", data)
    if p.returncode == 2 and "no such word" not in p.stderr: raise SystemExit(f"{lang}: {p.stderr[:400]}")
    return p.stdout.strip() if p.returncode == 0 else None
def worker(name, jobs, upto=None):
    """One worker goes through its books in order, keeping its language. It is told which customers are wrong, never what is right.
    New words are kept only if month_end is right for at least as many customers, over all of this worker's books, as before."""
    lang = f"{OUT}/grow/{name}/0.tac"; put(lang, GROW) if not os.path.exists(lang) else None; rows, draft, code, last = [], "", "", ""; wants = {j: read(open(f"{j}.want").read()) for j in jobs}; best = 0; every = sum(map(len, wants.values()))
    for i, d in enumerate(jobs[:upto]):
        want, note = open(f"{d}.want").read().strip(), "These are your first books.\n" if i == 0 else "You already have words from earlier books. Make sure they hold on these books too.\n" + draft + f"Over all your practice books, month_end now gives {best} of {every} balances right.\n"
        last = ""
        for go in (1, 2):
            base = f"{OUT}/grow/{name}/{i + 1}.{go}"; data = f"{base}.books"
            if not os.path.exists(f"{data}/note.txt"): shutil.copytree(d, data, dirs_exist_ok=True); put(f"{data}/wrong.txt", last or "none yet"); put(f"{data}/note.txt", note)
            run(lang, data, f"{base}.jsonl", .6); g = tacit("grown", lang, f"{base}.jsonl")
            if g.returncode: print("!! cannot carry on", base, g.stderr[-300:], flush=True); return rows
            put(f"{base}.tac", g.stdout); new = f"{base}.tac"; score = sum(read(month_end(new, j)).get(c) == v for j, w in wants.items() for c, v in w.items()); undone = score < best
            if not undone: lang, best = new, score
            got = answer(f"{base}.jsonl"); res = mark(got, want)
            if res == "right" and mark(month_end(new, data), want) != "right": res = "right, but not by month_end"; note = "The total was right, but it must come from a word called month_end that takes nothing.\n"
            elif res == "wrong": bad = [c for c, v in wants[d].items() if read(got).get(c) != v]; note = f"Your last answer for these same books was wrong:\n{got}\nThese balances are wrong: {'; '.join(bad)}. Follow one of them through the files row by row, find which word does not follow the rules, and add a better version under the same name.\n"
            elif res == "stopped": note = "You ran out of steps on these same books before giving an answer. Your words are still here.\n"
            last = got if res == "wrong" else last
            rows.append((os.path.basename(d), go, res, score, undone)); e = events(f"{base}.jsonl")
            # A whole answer that was turned away is worth keeping as a draft. Otherwise it dies with the conversation.
            for i2, x in enumerate(e):
                if x["event"] == "turn" and x["tool"] == "coin" and x["args"].get("name") == "month_end": code = x["args"].get("code", "")
                if x["event"] == "refused word" and x["name"] == "month_end": draft = f"Your last draft of month_end was turned away: {x['why']}\nHere it is, to mend:\n{code}\n"
                if x["event"] == "coin" and x["name"] == "month_end": draft = ""
            if res != "right": note += draft
            note += f"Over all your practice books, month_end now gives {best} of {every} balances right.\n" + ("Your last changes made that worse, so they were undone.\n" if undone else "")
            print(f"{name} {os.path.basename(d)} try {go}: {res:8} turns {sum(x['event'] == 'turn' for x in e):2} words +{sum(x['event'] == 'coin' for x in e)} refused {sum(x['event'] == 'refused word' for x in e)} dropped {sum(x['event'] == 'dropped word' for x in e)} | {score} of {every} balances{' UNDONE' if undone else ''}", flush=True)
            if res == "right": break
        put(f"{OUT}/grow/{name}/kept-{i + 1:02}.tac", open(lang).read())
    put(f"{OUT}/grow/{name}/final.tac", open(lang).read()); return rows
def pool(f, jobs, n=8):
    with cf.ThreadPoolExecutor(n) as ex: return list(ex.map(lambda j: f(*j), jobs))
def freeze():
    if not os.path.exists(T): os.makedirs(OUT, exist_ok=True); shutil.copy(f"{here}/../../target/release/tacit", T)
    for n, s in (("grow.tac", GROW), ("plain.tac", PLAIN)):
        if not os.path.exists(f"{OUT}/{n}"): put(f"{OUT}/{n}", s); c = tacit("check", f"{OUT}/{n}"); print(n, c.stdout.strip(), c.stderr.strip())
freeze()
EVERY = '''tool on_books(word: Text, which: Text) "Run a word that takes nothing on sets of books in the folder `books`, and print what it says for each. `which` lists the sets, like \\"w3-0 w3-1\\"." = python """
import os, sys, words
for b in sys.argv[2].replace(",", " ").split():
    os.chdir("/work/books/" + b)
    try: print(b + ": " + getattr(words, sys.argv[1])())
    except Exception as e: print(b + ": FAILED " + str(e)[:150])
"""
'''
JOIN = 'context Books {\n' + FILES + '''    differences: Text = file("differences.txt")
    note: Text = file("note.txt")
}
agent solve(b: Books) {
    reach balances within 40 coins 12 {
        waypoint balances: Text """''' + RULES + '''
You are improving a language that other workers will use on new books. Its words are offered to you as tools. The folder `books` holds 32 sets of books, and `note` says where month_end is still wrong. `differences` says where other versions of the language gave different answers, when there are any. Many versions agreeing proves nothing: go back to the rules and the data. Put every improvement into words, and keep month_end as the word that takes nothing and prints the whole answer. When it is as good as you can make it, give its answer for the books in the main folder.""" using on_books requires printed("word", balances)
    }
}
'''
def tools(f): return [l for l in open(f).read().splitlines() if l.startswith("tool ")]
def words_of(f): return [l for l in tools(f) if " agrees python " in l]
def named(l): return re.match(r"tool (\w+)\(", l)[1]
def with_words(body, ws):
    """The same program, given some words."""
    n = ", ".join(named(w) for w in ws)
    return "\n".join(ws) + "\n" + (re.sub(r'""" using (\w+) requires', lambda m: f'""" using {m[1]}, {n} requires', body) if ws else body)
TRAIN = [(w, i) for w in range(8) for i in range(4)]
def sorts(w, i): a, b, c = K[w], K[(w + 1) % 8], K[(w + 3) % 8]; return [(), (a,), (b, c), (a, b, c)][i]   # clean books first, then one kind of mess, then more
def train():
    f = f"{OUT}/seeds.json"
    if not os.path.exists(f): put(f, json.dumps({"train": secrets.randbelow(10**9), "choose": secrets.randbelow(10**9)}))
    z = json.load(open(f)); [book(f"{OUT}/train/w{w}-{i}", f"{z['train']}/{w}/{i}", sorts(w, i)) for w, i in TRAIN]; return z
def judge(lang, ds):
    """How many books a language's own month_end gets right. No model."""
    return [mark(month_end(lang, d), open(f"{d}.want").read()) for d in ds]
BOOKS = [f"{OUT}/train/w{w}-{i}" for w, i in TRAIN]
if DO == "grow":
    train(); jobs = lambda w: [f"{OUT}/train/w{w}-{i}" for i in range(4)]
    first = sum(any(x[2] == "right" for x in rows) for rows in pool(lambda w: worker(f"w{w}", jobs(w), 1), [(w,) for w in range(8)]))
    print(f"== {first} of 8 workers got their first, clean set right", flush=True)
    if first < 3: print("!! fewer than three. Stopped, as agreed.", flush=True); sys.exit(3)
    pool(worker, [(f"w{w}", jobs(w)) for w in range(8)]); print("== grown", flush=True)
if DO == "lone": train(); worker("lone", [f"{OUT}/train/w{w}-{i}" for i in range(4) for w in range(8)])
def together():
    """Every worker's month_end on every worker's books, and where they part ways. Nothing here says who is right."""
    f = f"{OUT}/together.json"
    if not os.path.exists(f):
        L = [f"{OUT}/grow/w{w}/final.tac" for w in range(8)]; out = pool(month_end, [(l, d) for l in L for d in BOOKS]); put(f, json.dumps([out[i * 32:i * 32 + 32] for i in range(8)]))
    out = json.load(open(f)); s = []
    for j, (w, i) in enumerate(TRAIN):
        say = [read(o[j]) for o in out]; who = list(next((x for x in say if x), {}))
        for c in who:
            v = {}
            for k, x in enumerate(say): v.setdefault(x.get(c), []).append(f"w{k}")
            if len(v) > 1: s.append(f"books w{w}-{i}, {c}: " + "; ".join(f"{', '.join(ws)} {'say ' + format(a / 100, '.2f') if a is not None else 'give no answer'}" for a, ws in v.items()))
    t = f"Eight workers (w0 to w7) each grew a version of this language. These are the books where their month_end words disagree ({len(s)} lines), and then every word they made.\n\n" + "\n".join(s) + "\n"
    for k in range(8):
        for l in words_of(f"{OUT}/grow/w{k}/final.tac"):
            m = re.match(r'tool (\w+)\((.*?)\) ("(?:[^"\\]|\\.)*") = python ("(?:[^"\\]|\\.)*")', l)
            t += f"\n=== w{k}: {m[1]}({m[2]})\n{plain_text(m[3])}\n{plain_text(m[4])}\n"
    return out, t
def plain_text(q): return re.sub(r"\\(.)", lambda m: {"n": "\n", "t": "\t"}.get(m[1], m[1] if m[1] in "\"\\{}" else "\\" + m[1]), q[1:-1])
def improve(name, start, differences):
    """Up to four rounds. A round is kept only if the language is right on more of the practice books than before."""
    lang, best = start, judge(start, BOOKS); print(f"{name} starts at {best.count('right')} of 32", flush=True); hist = [best.count("right")]
    for n in range(1, 5):
        if best.count("right") == 32: break
        base = f"{OUT}/join/{name}/{n}"; data = f"{base}.books"
        if not os.path.exists(f"{data}/note.txt"):
            shutil.copytree(BOOKS[3], data, dirs_exist_ok=True); [shutil.copytree(d, f"{data}/books/{os.path.basename(d)}", dirs_exist_ok=True) for d in BOOKS]; put(f"{data}/differences.txt", differences)
            put(f"{data}/note.txt", f"month_end is right on {best.count('right')} of the 32 sets of books. It is wrong, or gives no answer, on: {', '.join(os.path.basename(d) for d, b in zip(BOOKS, best) if b != 'right')}.\n" + ("" if n == 1 else f"Round {n - 1} {'helped' if kept else 'did not help, so its changes were dropped'}.\n"))
        put(f"{base}.start.tac", EVERY + with_words(JOIN, words_of(lang))); run(f"{base}.start.tac", data, f"{base}.jsonl", .6)
        g = tacit("grown", f"{base}.start.tac", f"{base}.jsonl"); put(f"{base}.tac", g.stdout); now = judge(f"{base}.tac", BOOKS); kept = now.count("right") > best.count("right")
        print(f"{name} round {n}: {now.count('right')} of 32, {'kept' if kept else 'dropped'}", flush=True); hist.append(now.count("right"))
        if kept: lang, best = f"{base}.tac", now
    put(f"{OUT}/join/{name}.tac", with_words(PLAIN, words_of(lang))); put(f"{OUT}/join/{name}.json", json.dumps(hist))
def started():
    """The combined language starts from the worker that does best on everyone's practice books."""
    out, t = together(); n = [sum(mark(o, open(f"{d}.want").read()) == "right" for o, d in zip(x, BOOKS)) for x in out]; return n, t
if DO in ("together", "merge"): train()
if DO == "together": n, t = started(); put(f"{OUT}/differences.txt", t); print("right on the 32 practice sets, by worker:", n); print(t[:3000])
if DO == "merge":
    n, t = started(); w = max(range(8), key=lambda k: n[k]); print("starting from", f"w{w}", n)
    pool(improve, [("combined", f"{OUT}/grow/w{w}/final.tac", t), ("lone", f"{OUT}/grow/lone/final.tac", "There was only one worker, so there are no other versions to compare.\n")])
def arms():
    a = json.load(open(f"{OUT}/frozen.json")); assert all(hashlib.sha256(open(f"{OUT}/{f}", "rb").read()).hexdigest() == h for f, h in a["files"].items()), "something changed after the freeze"; return a
if DO == "choose":
    z = train(); r = random.Random(z["choose"]); ds = [f"{OUT}/choose/{i:02}" for i in range(40)]; [book(d, f"{z['choose']}/{i}", r.sample(K, 4)) for i, d in enumerate(ds)]
    L = {**{f"w{w}": f"{OUT}/grow/w{w}/final.tac" for w in range(8)}, "lone before improving": f"{OUT}/grow/lone/final.tac", "lone": f"{OUT}/join/lone.tac", "combined": f"{OUT}/join/combined.tac"}
    res = dict(zip(L, pool(lambda f: judge(f, ds), [(f,) for f in L.values()]))); [print(f"{k:22} {v.count('right'):2} of 40") for k, v in res.items()]
    best = max((f"w{w}" for w in range(8)), key=lambda k: res[k].count("right")); P = {"plain": PLAIN, "single": with_words(PLAIN, words_of(L[best])), "lone": open(L["lone"]).read(), "combined": open(L["combined"]).read()}
    if not os.path.exists(f"{OUT}/frozen.json"):
        for k, t in P.items(): put(f"{OUT}/exam/{k}.tac", t); print(k, tacit("check", f"{OUT}/exam/{k}.tac").stdout.strip(), tacit("id", f"{OUT}/exam/{k}.tac").stdout.split()[0][:16])
        put(f"{OUT}/frozen.json", json.dumps({"frozen": time.strftime("%F %T"), "best single": best, "chosen on": {k: v.count("right") for k, v in res.items()}, "files": {f: hashlib.sha256(open(f"{OUT}/{f}", "rb").read()).hexdigest() for f in ["tacit"] + [f"exam/{k}.tac" for k in P]}}, indent=1))
def exam_books():
    f = f"{OUT}/exam/seed.json"
    if not os.path.exists(f): put(f, json.dumps({"made": time.strftime("%F %T"), "seed": secrets.randbelow(10**9)}))
    z = json.load(open(f))["seed"]; r = random.Random(z); ds = [f"{OUT}/exam/books/{i:03}" for i in range(224)]; [book(d, f"{z}/{i}", r.sample(K, 4)) for i, d in enumerate(ds)]; return ds[:24], ds[24:]
def sit(arm, ds, prog=None):
    prog = prog or f"{OUT}/exam/{arm}.tac"; logs = [f"{OUT}/exam/runs/{arm}.{os.path.basename(d)}.jsonl" for d in ds]; pool(run, [(prog, d, l) for d, l in zip(ds, logs)], 6)
    return [mark(answer(l), open(f"{d}.want").read()) for d, l in zip(ds, logs)], logs
def sign(a, b):
    from math import comb
    x, y = sum(p == "right" != q for p, q in zip(a, b)), sum(q == "right" != p for p, q in zip(a, b)); n = x + y; return f"{x}-{y}", min(1, 2 * sum(comb(n, i) for i in range(min(x, y) + 1)) / 2 ** n) if n else 1
if DO == "exam":
    arms(); few, many = exam_books(); A = ("plain", "single", "lone", "combined"); R = dict(zip(A, pool(lambda a: sit(a, few), [(a,) for a in A], 4))); out = {}
    for a in A: v, l = R[a]; out[a] = {"right": v.count("right"), "wrong": v.count("wrong"), "stopped": v.count("stopped"), "each": v, **spent(l)}; print(f"{a:9} right {v.count('right'):2} wrong {v.count('wrong'):2} stopped {v.count('stopped'):2}", spent(l), "".join(x[0] for x in v))
    for a in ("plain", "single", "lone"): out[f"combined vs {a}"] = sign(R["combined"][0], R[a][0]); print("combined against", a, *out[f"combined vs {a}"])
    W = dict(zip(A[1:], pool(lambda a: judge(f"{OUT}/exam/{a}.tac", many), [(a,) for a in A[1:]], 3)))
    for a, v in W.items(): out[f"{a}, 200 books, no model"] = {k: v.count(k) for k in ("right", "wrong", "stopped")}; print(f"{a:9} month_end alone on 200 books: right {v.count('right')} wrong {v.count('wrong')} failed {v.count('stopped')}")
    for a in ("single", "lone"): out[f"combined vs {a}, 200 books"] = sign(W["combined"], W[a]); print("  combined against", a, *out[f"combined vs {a}, 200 books"])
    put(f"{OUT}/exam/result.json", json.dumps(out, indent=1))
if DO == "remove":
    arms(); few, _ = exam_books(); few = few[:12]; c = f"{OUT}/exam/combined.tac"; full = sit("combined", few)[0]; print("everything", "".join(x[0] for x in full)); out = {"everything": full}
    size = {named(w): tacit("without", c, named(w)) for w in words_of(c)}; order = sorted(size, key=lambda w: (size[w].stderr.count(","), w))[:5]
    for w in order: put(f"{OUT}/exam/without-{w}.tac", size[w].stdout)
    for w, (v, l) in zip(order, pool(lambda w: sit(f"without-{w}", few), [(w,) for w in order], 3)): out[w] = {"gone": size[w].stderr.strip(), "each": v, **spent(l)}; print(f"without {w:20} right {v.count('right'):2} wrong {v.count('wrong'):2} stopped {v.count('stopped'):2} {''.join(x[0] for x in v)}  {size[w].stderr.strip()}")
    put(f"{OUT}/exam/removed.json", json.dumps(out, indent=1))
if DO == "cost":
    L = [os.path.join(r, f) for r, _, fs in os.walk(OUT) for f in fs if f.endswith(".jsonl")]; print(spent(L)); p = tacit("replay", *L); print(p.stdout.strip().splitlines()[-1] if p.stdout else p.stderr[-300:])
if DO == "pilot":
    r = random.Random(OUT); n = int(sys.argv[3]) if len(sys.argv) > 3 else 4
    ds = [f"{OUT}/pilot/k{n}-{i}" for i in range(8)]; [book(d, f"{OUT}{d}", r.sample(K, n)) for d in ds]
    pool(lambda d: run(f"{OUT}/plain.tac", d, f"{d}.plain.jsonl"), [(d,) for d in ds])
    for d in ds: print(os.path.basename(d), mark(answer(f"{d}.plain.jsonl"), open(f"{d}.want").read()), "|", open(f"{d}.kinds").read(), "| turns", sum(e["event"] == "turn" for e in events(f"{d}.plain.jsonl")))
    print("plain", spent([f"{d}.plain.jsonl" for d in ds]))
if DO == "pilot-grow":
    for w in (0, 1, 2): [book(f"{OUT}/pilot/w{w}-{i}", f"{OUT}w{w}{i}", sorts(w, i)) for i in range(3)]
    pool(worker, [(f"p{w}", [f"{OUT}/pilot/w{w}-{i}" for i in range(3)]) for w in (0, 1, 2)])
    print("grow", spent([f"{OUT}/grow/p{w}/{f}" for w in (0, 1, 2) for f in os.listdir(f"{OUT}/grow/p{w}") if f.endswith(".jsonl")]))
