"""Run several sets of programs on cases nobody has seen, with one driver. Programs are frozen first; only then are the cases made.
usage: exam.py OUT URL CASES SKIP_MODULES NAME=PATTERN...   PATTERN holds {kind}.   Nothing is run twice."""
import concurrent.futures as cf, hashlib, json, os, secrets, shutil, subprocess, sys, time
here = os.path.dirname(os.path.abspath(__file__)); ways = f"{here}/../ways"; sys.path.insert(0, ways)
from score import score
out, url, count, skip, *sets = sys.argv[1:]; sets = dict(s.split("=", 1) for s in sets); KINDS = ("repair", "reconcile", "diagnose")
sha = lambda f: hashlib.sha256(open(f, "rb").read()).hexdigest()[:16]; fz = f"{out}/freeze.json"
if not os.path.exists(fz):
    os.makedirs(f"{out}/programs"); shutil.copy(f"{here}/../../target/release/tacit", f"{out}/tacit")
    for n, p in sets.items():
        for k in KINDS: shutil.copy(p.replace("{kind}", k), f"{out}/programs/{n}.{k}.tac")
    json.dump({"frozen": time.strftime("%F %T"), "driver": url, "from": sets, "files": {f: sha(f"{out}/{f}") for f in ["tacit"] + [f"programs/{n}.{k}.tac" for n in sets for k in KINDS]}}, open(fz, "w"), indent=1)
assert all(sha(f"{out}/{f}") == h for f, h in json.load(open(fz))["files"].items()), "something changed after the freeze"
if not os.path.exists(f"{out}/batch.json"):
    seed = secrets.randbelow(10**9); subprocess.run([sys.executable, f"{ways}/make.py", out, count, str(seed), skip], check=True); json.dump({"made": time.strftime("%F %T"), "seed": seed}, open(f"{out}/batch.json", "w"))
os.makedirs(f"{out}/runs", exist_ok=True)
def one(job):
    n, k, c = job; log = f"{out}/runs/{n}.{k}.{c}.jsonl"; said = ""
    if not (os.path.exists(log) and '"event":"end"' in open(log).read().splitlines()[-1]):
        p = subprocess.run(["setpriv", "--pdeathsig", "KILL", f"{out}/tacit", "run", f"{out}/programs/{n}.{k}.tac", "--data", f"{out}/cases/{k}/{c}", "--model", url, "--out", log, *(["--resume", log] if os.path.exists(log) else [])], capture_output=True, text=True); said = p.stderr.strip()[:160]
    r, cost = score(k, c, log, out, f"{out}/tmp/{n}.{k}.{c}"); return job, r, cost, said
jobs = [(n, k, c) for k in KINDS for c in sorted(os.listdir(f"{out}/cases/{k}")) for n in sets]; rows = {}
with cf.ThreadPoolExecutor(4) as ex:
    for job, r, cost, said in ex.map(one, jobs): rows[job] = {"result": r, **cost, "said": said}
for k in KINDS:
    for n in sets:
        v = [x for j, x in rows.items() if j[:2] == (n, k)]; t = lambda w: sum(x["result"] == w for x in v); m = lambda w: sum(x[w] for x in v) / len(v)
        print(f"{k:10} {n:10} right {t('right')}  wrong {t('wrong')}  stopped {t('stopped')}   steps {m('turns'):5.1f}  tokens {m('tokens'):7.0f}   {''.join(x['result'][0] for x in v)}")
json.dump([{"set": j[0], "kind": j[1], "case": j[2], **x} for j, x in rows.items()], open(f"{out}/result.json", "w"), indent=1)
