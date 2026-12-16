"""Did a choice matter? Go back to one turn of a recording, take each road several times, and compare where they lead.
usage: roads.py LOG TURN SET_DIR KIND CASE URL OUT SEEDS CHOICE...   recordings are kept, so it can be stopped and restarted"""
import json, os, subprocess, sys
here = os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0, here)
from score import score, final
tacit = os.environ.get("TACIT", f"{here}/../../target/release/tacit")
log, turn, base, kind, case, url, out, seeds, *roads = sys.argv[1:]
os.makedirs(out, exist_ok=True); rows = []
for road in roads:
    tally, ends, turns = {"right": 0, "wrong": 0, "stopped": 0}, {}, 0
    for s in range(1, int(seeds) + 1):
        f = f"{out}/{road}.{s}.jsonl"
        if not (os.path.exists(f) and '"event":"end"' in open(f).read().splitlines()[-1]):
            if os.path.exists(f): os.remove(f)
            p = subprocess.run(["setpriv", "--pdeathsig", "KILL", tacit, "fork", log, turn, road, "--model", url, "--out", f, "--seed", str(s), "--temp", "0.7"], capture_output=True, text=True)
            if p.returncode: print(road, s, p.stderr.strip()[:200], file=sys.stderr)
        r, k = score(kind, case, f, base, f"{out}/tmp"); tally[r] += 1; turns += k["turns"]
        e = final([json.loads(l) for l in open(f)]) or "unchanged"; ends.setdefault(e, []).append(f"{s}{r[0]}")
    rows.append({"road": road, **tally, "turns": turns / int(seeds), "different_endings": len(ends), "runs": sorted(ends.values(), key=len, reverse=True)})
    print(f"{road:12} right {tally['right']}  wrong {tally['wrong']}  stopped {tally['stopped']}   turns {turns / int(seeds):.1f}   {len(ends)} different endings: {rows[-1]['runs']}", flush=True)
json.dump(rows, open(f"{out}/roads.json", "w"), indent=1)
