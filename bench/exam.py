"""The final exam. Freeze the evolved program, THEN make 20 new incidents from a random seed, then compare.
usage: exam.py EVOLUTION_DIR EXAM_DIR URL [TACIT]     Rerunning the same EXAM_DIR resumes it; it never makes a second batch."""
import hashlib, json, pathlib, secrets, shutil, subprocess, sys, time
root = pathlib.Path(__file__).resolve().parent.parent
evo, ex, url = pathlib.Path(sys.argv[1]), pathlib.Path(sys.argv[2]), sys.argv[3]
COUNT = 20; GOALS = root / "bench/goals/incident.goal"
sha = lambda p: hashlib.sha256(pathlib.Path(p).read_bytes()).hexdigest()
fz = ex / "freeze.json"
if not fz.exists():
    (ex / "programs").mkdir(parents=True)
    shutil.copy(sys.argv[4] if len(sys.argv) > 4 else root / "target/release/tacit", ex / "tacit")
    for n, p in {"generation-0": root / "bench/weak.tac", "handwritten": root / "bench/manual.tac", "evolved": evo / "current.tac"}.items(): shutil.copy(p, ex / f"programs/{n}.tac")
    f = {"frozen": time.strftime("%F %T"), "goals": sha(GOALS), "tacit": sha(ex / "tacit"), **{p.stem: sha(p) for p in (ex / "programs").iterdir()}}
    fz.write_text(json.dumps(f, indent=1))
    seed = 10**6 + secrets.randbelow(10**9)          # chosen only now, after the freeze
    subprocess.run([sys.executable, "-I", root / "bench/make.py", ex / "cases", str(COUNT), str(seed), ex / "answers"], check=True)
    (ex / "batch.json").write_text(json.dumps({"first_seed": seed, "made": time.strftime("%F %T")}))
f = json.loads(fz.read_text()); T = ex / "tacit"
assert f["tacit"] == sha(T) and f["goals"] == sha(GOALS) and all(f[p.stem] == sha(p) for p in (ex / "programs").iterdir()), "something changed after the freeze"
print("frozen", f["frozen"], " batch made", json.loads((ex / "batch.json").read_text()), flush=True)
(ex / "runs").mkdir(exist_ok=True); out = []
for name in ["generation-0", "handwritten", "evolved"]:
    rows = []
    for n in range(COUNT):
        log = ex / f"runs/{name}-{n:02}.jsonl"
        if not log.exists():
            tmp = log.with_suffix(".tmp"); tmp.unlink(missing_ok=True)
            p = subprocess.run([T, "run", ex / f"programs/{name}.tac", "--model", url, "--data", ex / f"cases/{n:02}", "--out", tmp], capture_output=True, text=True)
            if "model call failed" in p.stderr or not tmp.exists(): sys.exit(f"{name} {n:02}: {p.stderr.strip()}\nrun the same command again to resume")
            if p.returncode: print(f"  {name} {n:02}: {p.stderr.strip()}", flush=True)
            tmp.rename(log)
        rows.append(json.loads(subprocess.run([T, "judge", ex / f"programs/{name}.tac", GOALS, "--want", ex / "answers", log], capture_output=True, text=True, check=True).stdout))
    s = lambda k: sum(r[k] for r in rows); d = [x for r in rows for x in r["detail"]]
    out.append({"name": name, "right": s("right"), "wrong": s("wrong"), "refused": s("refused"), "calls_per_run": round(s("turns") / COUNT, 2), "tokens_per_run": round(s("prompt") / COUNT), "settled": sum(x["settled"] for x in d), "asked": sum(x["turns"] > 0 for x in d),
        "settled_wrong": sum(x["settled"] and x["verdict"] == "WRONG" for x in d), "misses": [f"{r['case']}/{x['belief']}: {x['value']!r} {x['verdict']}" for r in rows for x in r["detail"] if x["verdict"] != "right"]})
    print(json.dumps({k: v for k, v in out[-1].items() if k != "misses"}), flush=True)
    for m in out[-1]["misses"][:12] if name != "generation-0" else []: print("    ", m, flush=True)
logs = sorted((ex / "runs").glob("*.jsonl"))
rep = subprocess.run([T, "replay", *logs], capture_output=True, text=True); print(rep.stdout.strip(), rep.stderr.strip()[:500], flush=True)
g0, man, evd = out
text = (ex / "programs/evolved.tac").read_text()
crit = {
    "1 fewer wrong than handwritten": evd["wrong"] < man["wrong"] or evd["wrong"] == man["wrong"] == 0,
    "2 at least as many right": evd["right"] >= man["right"],
    "3 fewer prompt tokens than generation 0": evd["tokens_per_run"] < g0["tokens_per_run"],
    "5 every exam recording replays exactly": rep.returncode == 0,
    "7 the evolved program uses a loop": "for " in text and " in " in text,
    "8 a question settled into code, fewer model calls": "settle {" in text and evd["settled"] > 0 and evd["calls_per_run"] < g0["calls_per_run"]}
(evo / "exam.json").write_text(json.dumps({"incidents": COUNT, "dir": str(ex), "programs": out, "criteria": crit}, indent=1)); shutil.copy(evo / "exam.json", ex / "exam.json")
for k, v in crit.items(): print("PASS" if v else "FAIL", k, flush=True)
sys.exit(not all(crit.values()))
