"""Compare ways of giving a model its context. Resumable: finished runs are scored from their recordings.
usage: bench.py MODEL_NAME [URL]      (URL "-" only scores what is already there)"""
import json, pathlib, subprocess, sys
name, url = sys.argv[1], (sys.argv[2:] or ["http://127.0.0.1:8123"])[0]
root = pathlib.Path(__file__).resolve().parent.parent; T = root / "target/release/tacit"; D = root / "bench/data"
R = root / "runs" / name; R.mkdir(parents=True, exist_ok=True)
AUTO, MAN = root / "examples/incident.tac", root / "bench/manual.tac"
ASKS = ("component", "deploy", "owner")
def events(arm, n):
    f = R / f"{arm}-{n:02}.jsonl"
    return [json.loads(l) for l in f.read_text().splitlines()] if f.exists() else []
def finished(arm, n): return {e["name"] for e in events(arm, n) if e["event"] == "commit"} == set(ASKS)
def run(arm, n, prog, *extra):
    if url != "-" and not finished(arm, n):
        p = subprocess.run([T, "run", prog, "--model", url, "--data", D / f"{n:02}", "--out", R / f"{arm}-{n:02}.jsonl", "--json", *extra], capture_output=True, text=True)
        if p.returncode: print(f"  {arm}-{n:02}: {p.stderr.strip()}", flush=True)
train, held = range(6), range(6, 16)
for n in train: run("train", n, AUTO, "--policy", "cards")
plan = R / "plan.json"
if not plan.exists(): plan.write_text(subprocess.run([T, "compile", *[R / f"train-{n:02}.jsonl" for n in train]], capture_output=True, text=True, check=True).stdout)
arms = {"blind": (AUTO, "--policy", "none"), "expert": (MAN, "--policy", "none"), "cards": (AUTO, "--policy", "cards"),
        "cards+plan": (AUTO, "--policy", "cards", "--plan", plan), "eager": (AUTO, "--policy", "eager")}
print(f"{name}: {len(held)} held-out incidents, 3 answers each")
print(f"{'':12}{'runs':>5}{'first try':>11}{'final':>8}{'wrong+committed':>17}{'turns':>7}{'prompt tok':>12}{'uncached':>10}{'largest':>9}", flush=True)
for arm, x in arms.items():
    rows, miss = [], []
    for n in held:
        run(arm, n, *x); e = events(arm, n)
        if not any(k["event"] == "turn" for k in e): continue
        truth = json.loads((D / f"{n:02}/truth.json").read_text()); t = [k for k in e if k["event"] == "turn"]
        com = [k for k in e if k["event"] == "commit"]; last = {k["name"]: k for k in com}; first = {k["name"]: k for k in reversed(com)}
        ok = lambda d, k: k in d and d[k]["value"] == truth[k]
        rows.append([sum(ok(first, k) for k in ASKS), sum(ok(last, k) for k in ASKS), sum(k in last and last[k]["ok"] and not ok(last, k) for k in ASKS),
                     len(t), sum(k["prompt"] for k in t), sum(k["prompt"] - k["cached"] for k in t), max(k["prompt"] for k in t)])
        miss += [f"{n:02}/{k}: said {last.get(k, {}).get('value')!r}, truth {truth[k]!r}, {'COMMITTED' if last.get(k, {}).get('ok') else 'rejected'}" for k in ASKS if not ok(last, k)]
    if not rows: continue
    m = len(rows); s = [sum(c) for c in zip(*rows)]
    print(f"{arm:12}{m:>5}{s[0]:>8}/{3*m}{s[1]:>5}/{3*m}{s[2]:>17}{s[3]/m:>7.1f}{s[4]/m:>12.0f}{s[5]/m:>10.0f}{max(r[6] for r in rows):>9}", flush=True)
    if arm != "blind" or "-v" in sys.argv:
        for x in miss: print("      ", x, flush=True)
