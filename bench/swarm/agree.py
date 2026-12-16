"""Does comparing the languages beat using one of them? No model is used here.
usage: agree.py OUT freeze|test        (after `swarm.py OUT grow` and `lone`)

Everything below was written and committed before the swarm ran.

WHO COUNTS    A language counts if its own month_end gets at least one of its worker's own practice sets completely right.
THE RULE      An answer is every customer's balance. It is given when at least two languages that count give exactly the same one,
              and no other answer has as many. Otherwise: no answer.
AGAINST       best    the worker's language with the most right on 40 choosing sets (ties: fewer wrong)
              careful the worker's language with the fewest wrong there, of those with at least half as many right as `best`
              lone    the language of one worker who practised on all 32 sets
PASS          SAFE    the swarm gives at most 2 wrong answers on the 200 test sets
              BETTER  against each of the three: clearly better on one of (more right, fewer wrong), and not clearly worse on the other.
                      "Clearly" is an exact sign test on the sets where they differ, p < 0.05.
ALSO SHOWN    old-lone  the same rule over eight versions of the lone language (after 4, 8 ... 32 sets). They are not independent.
                        If that does as well, then it is not independence that helps.
BOOKS         200 test sets, 40 each with 0, 1, 2, 3 and 4 kinds of mess, made from a seed drawn after the freeze. Used once."""
import collections, hashlib, json, os, random, secrets, sys, time
step = sys.argv[2]; sys.argv[2] = "none"
from swarm import *
DO = step   # the import brings its own
if DO not in ("freeze", "test"): raise SystemExit(__doc__)
D = f"{OUT}/agree"; N = 8
def ask(lang, d):
    g = read(month_end(lang, d)); return tuple(sorted(g.items())) if g else None
def truth(d): return tuple(sorted(read(open(f"{d}.want").read()).items()))
def call(a, t): return "no answer" if a is None else "right" if a == t else "wrong"
def agreed(answers, least=2):
    top = collections.Counter(a for a in answers if a).most_common(2)
    return top[0][0] if top and top[0][1] >= least and (len(top) == 1 or top[1][1] < top[0][1]) else None
def sets(name, seed, each):
    r = random.Random(seed); ds = [f"{D}/{name}/{k}-{i:02}" for k in range(5) for i in range(each)]
    for d in ds: book(d, f"{seed}/{d[len(D):]}", r.sample(K, int(os.path.basename(d)[0])))
    return ds
def many(langs, ds):
    out = pool(ask, [(l, d) for l in langs.values() for d in ds], 6); return {k: out[i * len(ds):(i + 1) * len(ds)] for i, k in enumerate(langs)}
def tally(v): return {k: v.count(k) for k in ("right", "no answer", "wrong")}
def counts(lang, own): return any(ask(lang, d) == truth(d) for d in own)
def clearly(a, b):
    """Sets where exactly one of them is so, and how likely a split like that is by luck."""
    from math import comb
    x, y = sum(p and not q for p, q in zip(a, b)), sum(q and not p for p, q in zip(a, b)); n = x + y
    return x, y, min(1, 2 * sum(comb(n, i) for i in range(min(x, y) + 1)) / 2 ** n) if n else 1
def sha(f): return hashlib.sha256(open(f, "rb").read()).hexdigest()
if DO == "freeze":
    if os.path.exists(f"{D}/frozen.json"): raise SystemExit("already frozen")
    W = {f"w{w}": f"{OUT}/grow/w{w}/final.tac" for w in range(N)}; own = {f"w{w}": [f"{OUT}/train/w{w}-{i}" for i in range(4)] for w in range(N)}
    order = [f"{OUT}/train/w{w}-{i}" for i in range(4) for w in range(8)]; old = {f"lone-{n:02}": f"{OUT}/grow/lone/kept-{n:02}.tac" for n in range(4, 33, 4)}
    put(f"{D}/choose-seed.json", json.dumps(secrets.randbelow(10**9))); ds = sets("choose", json.load(open(f"{D}/choose-seed.json")), 8); t = [truth(d) for d in ds]
    score = {k: tally([call(a, b) for a, b in zip(v, t)]) for k, v in many(W, ds).items()}
    best = max(W, key=lambda k: (score[k]["right"], -score[k]["wrong"])); careful = min((k for k in W if score[k]["right"] * 2 >= score[best]["right"]), key=lambda k: (score[k]["wrong"], -score[k]["right"]))
    voters = [k for k in W if counts(W[k], own[k])]; olds = [k for k in old if counts(old[k], order[:int(k[-2:])])]
    files = {**W, **old, "lone": f"{OUT}/grow/lone/final.tac"}; [put(f"{D}/{k}.tac", open(f).read()) for k, f in files.items()]
    z = {"frozen": time.strftime("%F %T %Z"), "voters": voters, "old lone voters": olds, "best": best, "careful": careful, "choosing sets": score, "sha256": {f: sha(f"{OUT}/{f}") for f in ["tacit"] + [f"agree/{k}.tac" for k in files]}, "this file": sha(os.path.abspath(__file__))}
    put(f"{D}/frozen.json", json.dumps(z, indent=1)); print(json.dumps({k: v for k, v in z.items() if k != "sha256"}, indent=1))
if DO == "test":
    z = json.load(open(f"{D}/frozen.json")); assert all(sha(f"{OUT}/{f}") == h for f, h in z["sha256"].items()) and sha(os.path.abspath(__file__)) == z["this file"], "something changed after the freeze"
    if not os.path.exists(f"{D}/test-seed.json"): put(f"{D}/test-seed.json", json.dumps({"made": time.strftime("%F %T %Z"), "seed": secrets.randbelow(10**9)}))
    ds = sets("test", json.load(open(f"{D}/test-seed.json"))["seed"], 40); t = [truth(d) for d in ds]; L = {f[6:-4]: f"{OUT}/{f}" for f in z["sha256"] if f.startswith("agree/")}
    f = f"{D}/answers.json"
    if not os.path.exists(f): put(f, json.dumps(many(L, ds)))
    R = {k: [tuple(map(tuple, a)) if a else None for a in v] for k, v in json.load(open(f)).items()}
    R["swarm"] = [agreed([R[k][i] for k in z["voters"]]) for i in range(len(ds))]; R["old-lone"] = [agreed([R[k][i] for k in z["old lone voters"]]) for i in range(len(ds))]
    V = {k: [call(a, b) for a, b in zip(v, t)] for k, v in R.items()}; out = {k: tally(v) for k, v in V.items()}; S = V["swarm"]
    for k in ["swarm", "old-lone", "lone"] + [f"w{w}" for w in range(N)]: print(f"{k:9} {out[k]}", {n: tally(V[k][n * 40:n * 40 + 40])["right"] for n in range(5)}, *[n for n in ("best", "careful") if z[n] == k])
    ok = {"SAFE": out["swarm"]["wrong"] <= 2}
    for n, k in (("best", z["best"]), ("careful", z["careful"]), ("lone", "lone")):
        a, b, p = clearly([x == "right" for x in S], [x == "right" for x in V[k]]); c, e, q = clearly([x == "wrong" for x in V[k]], [x == "wrong" for x in S])
        ok[f"BETTER than {n}"] = (a > b and p < .05 and not (e > c and q < .05)) or (c > e and q < .05 and not (b > a and p < .05)); out[f"against {n} ({k})"] = {"right only here / only there / p": [a, b, round(p, 5)], "wrong only there / only here / p": [c, e, round(q, 5)]}; print("against", n, k, out[f"against {n} ({k})"])
    out["passed"] = ok; print(ok, "PASS" if all(ok.values()) else "NOT SHOWN"); put(f"{D}/result.json", json.dumps(out, indent=1))
