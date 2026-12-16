#!/usr/bin/env bash
# Does the experiment find what is there, and only that? Uses a fake model with known effects. No model server, about ten minutes.
#   planted.sh [TIMES]
set -euo pipefail; cd "$(dirname "$0")"; n="${1:-2}"; W="${W:-$(mktemp -d)}"; mkdir -p "$W"; trap 'kill $(jobs -p) 2>/dev/null || true' EXIT
python3 fake.py 8151 & NOTHING=1 python3 fake.py 8152 & sleep 1; export MODEL=fake SIZE="${SIZE:-small}" WORKERS="${WORKERS:-8}"
for i in $(seq "$n"); do for k in 1 2; do
  MODEL_URL="http://127.0.0.1:815$k" python3 evolve.py "$W/$k-$i" all > "$W/$k-$i.log" 2>&1 || { tail -5 "$W/$k-$i.log"; exit 1; }
  python3 - "$W/$k-$i" "$k" <<'P'
import json, re, sys
d = lambda f: json.load(open(f"{sys.argv[1]}/{f}.json")); E = d("exam"); J = d("join"); r = open(f"{sys.argv[1]}/feedback/REPORT.md").read()
print("what authors add really helps:" if sys.argv[2] == "1" else "nothing helps:                ", re.search(r"\*\*(Go on|Rethink|Partly|Stopped[^.]*)", r)[1])
for t, x in E["swarms"].items():
    L = d(f"nodes/{x['winner']}")["language"]; has = sorted({w["name"][6:].replace("_", " ") for w in L["words"] if w["name"].startswith("knows_")} | set(re.findall(r"KNOWS ([\w ]+)\.", L["notes"])))
    print(f"   {t:8} right {x['score']['right']:.0%}, {x['gap closed']:.0%} of the gap. Really knows {', '.join(has) or 'nothing'}. Said to know {', '.join(sorted(x['found'])) or 'nothing'}." + ("" if sys.argv[2] == "1" and has == sorted(x["found"]) or sys.argv[2] == "2" and not x["found"] else "   <-- DIFFERENT"))
print("   parts said to matter:", "; ".join(f"{p['name']} carries {', '.join(p['carries']) or 'nothing'}" for p in d("delta")["parts"] if p["matters"]) or "none"); print(f"   together: {len(J['found'][J['start']])} rules alone, {len(J['found'][J['winner']])} together, p={J['against alone']['p']:.2g}", flush=True)
P
done; done
