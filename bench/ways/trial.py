"""A fair trial of several versions of one program: freeze them, only then make cases nobody has seen, run every version on every case, report all of it.
usage: trial.py OUT KIND CASES URL RULE ARM ARM...   the first ARM is the one under test. Can be stopped and restarted; nothing is run twice."""
import hashlib, json, math, os, secrets, shutil, subprocess, sys, time
here = os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0, here)
from score import score
out, kind, count, url, rule, *arms = sys.argv[1:]
sha = lambda f: hashlib.sha256(open(f, "rb").read()).hexdigest()[:16]
fz = f"{out}/freeze.json"
if not os.path.exists(fz):
    os.makedirs(f"{out}/programs"); shutil.copy(os.environ.get("TACIT", f"{here}/../../target/release/tacit"), f"{out}/tacit")
    for a in arms: shutil.copy(f"{here}/{kind}.{a}.tac", f"{out}/programs/{a}.tac")
    files = ["tacit"] + [f"programs/{a}.tac" for a in arms]
    json.dump({"frozen": time.strftime("%F %T"), "rule": rule, "arms": arms, "files": {f: sha(f"{out}/{f}") for f in files}, "maker": sha(f"{here}/make.py"), "judge": sha(f"{here}/score.py")}, open(fz, "w"), indent=1)
f = json.load(open(fz)); assert f["arms"] == arms and f["rule"] == rule and all(sha(f"{out}/{p}") == h for p, h in f["files"].items()) and f["judge"] == sha(f"{here}/score.py"), "something changed after the freeze"
if not os.path.exists(f"{out}/batch.json"):
    seed = secrets.randbelow(10**9); subprocess.run([sys.executable, f"{here}/make.py", out, count, str(seed)], check=True)
    json.dump({"made": time.strftime("%F %T"), "seed": seed}, open(f"{out}/batch.json", "w"))
cases = sorted(os.listdir(f"{out}/cases/{kind}")); os.makedirs(f"{out}/runs", exist_ok=True); rows = {}
for c in cases:
    for a in arms:
        log = f"{out}/runs/{a}.{c}.jsonl"
        if not (os.path.exists(log) and '"event":"end"' in open(log).read().splitlines()[-1]):
            p = subprocess.run(["setpriv", "--pdeathsig", "KILL", f"{out}/tacit", "run", f"{out}/programs/{a}.tac", "--data", f"{out}/cases/{kind}/{c}", "--model", url, "--out", log, *(["--resume", log] if os.path.exists(log) else [])], capture_output=True, text=True)
            if p.returncode: print(a, c, p.stderr.strip()[:200], file=sys.stderr)
        r, k = score(kind, c, log, out, f"{out}/tmp"); used = {}
        for e in map(json.loads, open(log)):
            if e["event"] == "act": used[e["tool"] if "tool" in e else e.get("key", ["?"])[0]] = used.get(e["tool"] if "tool" in e else e.get("key", ["?"])[0], 0) + 1
        rows[(a, c)] = {"result": r, **k, "used": used}
    print(c, "  ".join(f"{a}: {rows[(a, c)]['result']} ({rows[(a, c)]['turns']})" for a in arms), flush=True)
def sign(w, l): n = w + l; return min(1.0, 2 * sum(math.comb(n, k) for k in range(max(w, l), n + 1)) / 2**n) if n else 1.0
print(f"\nrule, fixed beforehand: {rule}\n")
for a in arms:
    r = [rows[(a, c)] for c in cases]; t = lambda x: sum(y["result"] == x for y in r); m = lambda x: sum(y[x] for y in r) / len(r)
    print(f"{a:8} right {t('right'):2}  wrong but accepted {t('wrong'):2}  stopped {t('stopped'):2}   steps {m('turns'):5.1f}  tokens {m('tokens'):7.0f}   tools {({k: sum(y['used'].get(k, 0) for y in r) for k in sorted({k for y in r for k in y['used']})})}")
for a in arms[1:]:
    w = sum(rows[(arms[0], c)]["result"] == "right" != rows[(a, c)]["result"] for c in cases); l = sum(rows[(a, c)]["result"] == "right" != rows[(arms[0], c)]["result"] for c in cases)
    print(f"{arms[0]} against {a}: only {arms[0]} right {w}, only {a} right {l}, p = {sign(w, l):.3f}")
json.dump({"rows": [{"arm": a, "case": c, **v} for (a, c), v in rows.items()]}, open(f"{out}/result.json", "w"), indent=1)
