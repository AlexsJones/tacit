#!/usr/bin/env bash
# Does the experiment find what is there, and only that? Uses a fake model with known effects. No model server, a few minutes.
#   planted.sh [TIMES]
set -euo pipefail; cd "$(dirname "$0")"; n="${1:-3}"; W="$(mktemp -d)"; trap 'kill $(jobs -p) 2>/dev/null || true; rm -rf "$W"' EXIT
python3 fake.py 8151 & NOTHING=1 python3 fake.py 8152 & sleep 1; export MODEL=fake SIZE=small WORKERS="${WORKERS:-8}"
for i in $(seq "$n"); do for k in 1 2; do
  MODEL_URL="http://127.0.0.1:815$k" python3 evolve.py "$W/$k-$i" all > "$W/$k-$i.log" 2>&1 || { tail -5 "$W/$k-$i.log"; exit 1; }
  python3 - "$W/$k-$i" "$k" <<'P'
import json, sys
d = lambda f: json.load(open(f"{sys.argv[1]}/{f}.json")); E = d("exam")["swarms"]; x = E["tacit1"]["against baseline"]; y = E["trails1"]; tr = [f"{p['name']} {p['strength']:+.0%}" for p in d("grown/trails1")["trails"] if p["strength"] > .02]; parts = [r["name"] for r in d("delta")["parts"] if r["matters"] and r["kind"] != "group"]
print("helpful word planted:" if sys.argv[2] == "1" else "nothing planted:     ", f"against baseline {x['gain']:+.0%}, p={x['p']:.2g}, claimed: {'yes' if x['p'] < .05 and x['gain'] > 0 else 'no'}. Parts said to matter: {', '.join(parts) or 'none'}. With trails: against baseline {y['against baseline']['gain']:+.0%}, against no trails {y['against tacit']['gain']:+.0%} (p={y['against tacit']['p']:.2g}). Trails at the end: {', '.join(tr) or 'none'}", flush=True)
P
done; done
