"""Waypoints against the goal alone. usage: run.py SET_DIR NAME URL [kinds] [styles]   recordings are kept, so it can be stopped and restarted"""
import json, os, subprocess, sys, time
here = os.path.dirname(os.path.abspath(__file__)); tacit = os.environ.get("TACIT", f"{here}/../../target/release/tacit")
base, name, url = sys.argv[1:4]
kinds = (sys.argv[4] if len(sys.argv) > 4 else "repair,reconcile,diagnose").split(","); styles = (sys.argv[5] if len(sys.argv) > 5 else "way,goal").split(",")
BOX = "bwrap --ro-bind /usr /usr --symlink usr/bin /bin --symlink usr/lib64 /lib64 --symlink usr/lib /lib --proc /proc --dev /dev --tmpfs /tmp --unshare-all --die-with-parent --clearenv --setenv PATH /usr/bin".split()
def score(kind, case, log):
    """right, wrong (the harness accepted it and it is not so), or stopped (it never arrived)"""
    ev = [json.loads(l) for l in open(log)]
    goal = {"repair": "done", "reconcile": "owed", "diagnose": "owner"}[kind]
    arrived = any(e["event"] == "arrive" and e["name"] == goal for e in ev)
    cost = {"turns": sum(e["event"] == "turn" for e in ev), "tokens": sum(e.get("prompt", 0) + e.get("output", 0) for e in ev if e["event"] == "turn"), "legs": sum(e["event"] == "arrive" for e in ev)}
    if not arrived: return "stopped", cost
    a = f"{base}/answers/{kind}/{case}"
    if kind == "repair":
        code = [e["wrote"]["code_under_test.py"] for e in ev if e["event"] == "act" and e["wrote"]][-1]
        d = f"{base}/{name}/tmp"; os.makedirs(d, exist_ok=True); open(f"{d}/code_under_test.py", "w").write(code); open(f"{d}/hidden.py", "w").write(open(f"{a}/hidden.py").read())
        ok = "all passed" in subprocess.run([*BOX, "--ro-bind", d, "/work", "--chdir", "/work", "timeout", "20", "python3", "-I", "hidden.py"], capture_output=True, text=True).stdout
    else:
        got = [e for e in ev if e["event"] == "commit" and e["name"] == goal and e["ok"]][-1]["value"]
        ok = got == json.load(open(f"{a}/want.json"))["answer"]
    return "right" if ok else "wrong", cost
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
            r, k = score(kind, c, log); tally[r] += 1; each.append(r[0])
            for x in cost: cost[x] += k[x]
        n = len(cases)
        rows.append({"kind": kind, "style": style, **tally, **{k: round(v / n, 1) for k, v in cost.items()}, "each": "".join(each)})
        print(f"{kind:10} {style:5} right {tally['right']:2}  wrong {tally['wrong']:2}  stopped {tally['stopped']:2}   steps {cost['turns']/n:5.1f}  tokens {cost['tokens']/n:8.0f}  {''.join(each)}  {secs:.0f}s", flush=True)
json.dump(rows, open(f"{base}/{name}.json", "w"), indent=1)
