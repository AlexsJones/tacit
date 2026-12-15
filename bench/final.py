"""Run programs on the held-out incidents with a live worker and let the goals judge. usage: final.py OUT URL NAME=PROGRAM..."""
import json, pathlib, subprocess, sys
root = pathlib.Path(__file__).resolve().parent.parent; T = root / "target/release/tacit"
out, url = pathlib.Path(sys.argv[1]), sys.argv[2]; out.mkdir(parents=True, exist_ok=True)
print(f"{'':22}{'right':>7}{'WRONG':>7}{'refused':>9}{'turns':>7}{'prompt tok':>12}", flush=True)
for a in sys.argv[3:]:
    name, prog = a.split("=", 1); rows = []
    for n in range(6, 16):
        log = out / f"{name}-{n:02}.jsonl"
        if not log.exists():
            p = subprocess.run([T, "run", prog, "--model", url, "--data", root / f"bench/cases/{n:02}", "--out", log], capture_output=True, text=True)
            if p.returncode: print(f"  {name}-{n:02}: {p.stderr.strip()}", flush=True)
        rows.append(json.loads(subprocess.run([T, "judge", prog, root / "bench/goals/incident.goal", "--want", root / "bench/goals", log], capture_output=True, text=True, check=True).stdout))
    s = lambda k: sum(r[k] for r in rows)
    print(f"{name:22}{s('right'):>7}{s('wrong'):>7}{s('refused'):>9}{s('turns')/10:>7.1f}{s('prompt')/10:>12.0f}", flush=True)
    for r in rows:
        for d in r["detail"]:
            if d["verdict"] == "WRONG": print(f"       {r['case']}/{d['belief']}: {d['value']!r} committed", flush=True)
