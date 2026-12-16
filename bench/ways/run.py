"""Waypoints against the goal alone. usage: run.py SET_DIR NAME URL [kinds] [styles]   recordings are kept, so it can be stopped and restarted"""
import json, os, subprocess, sys, time
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from score import score
here = os.path.dirname(os.path.abspath(__file__)); tacit = os.environ.get("TACIT", f"{here}/../../target/release/tacit")
base, name, url = sys.argv[1:4]
kinds = (sys.argv[4] if len(sys.argv) > 4 else "repair,reconcile,diagnose").split(","); styles = (sys.argv[5] if len(sys.argv) > 5 else "way,goal").split(",")
rows = []
for kind in kinds:
    for style in styles:
        tally = {"right": 0, "wrong": 0, "stopped": 0}; cost = {"turns": 0, "tokens": 0, "legs": 0}; secs = 0; each = []
        cases = sorted(os.listdir(f"{base}/cases/{kind}"))
        for c in cases:
            log = f"{base}/{name}/{kind}.{style}.{c}.jsonl"; os.makedirs(os.path.dirname(log), exist_ok=True)
            if not (os.path.exists(log) and '"event":"end"' in open(log).read().splitlines()[-1]):
                again = ["--resume", log] if os.path.exists(log) else []
                t = time.time(); p = subprocess.run(["setpriv", "--pdeathsig", "KILL", tacit, "run", f"{here}/{kind}.{style}.tac", "--data", f"{base}/cases/{kind}/{c}", "--model", url, "--out", log, *again], capture_output=True, text=True); secs += time.time() - t
                if p.returncode: print(kind, style, c, p.stderr.strip()[:300], file=sys.stderr)
            r, k = score(kind, c, log, base, f"{base}/{name}/tmp"); tally[r] += 1; each.append(r[0])
            for x in cost: cost[x] += k[x]
        n = len(cases)
        rows.append({"kind": kind, "style": style, **tally, **{k: round(v / n, 1) for k, v in cost.items()}, "each": "".join(each)})
        print(f"{kind:10} {style:5} right {tally['right']:2}  wrong {tally['wrong']:2}  stopped {tally['stopped']:2}   steps {cost['turns']/n:5.1f}  tokens {cost['tokens']/n:8.0f}  {''.join(each)}  {secs:.0f}s", flush=True)
json.dump(rows, open(f"{base}/{name}.json", "w"), indent=1)
