#!/usr/bin/env bash
# Evolve Tacit on your own model server, from one command. Stop it at any time and run it again: it carries on.
#
#   BASE_URL=http://HOST:PORT/v1 MODEL=glm-5.3 ./evolution/run.sh            a check of everything, about 100 short runs
#   BASE_URL=... MODEL=... SIZE=full WORKERS=256 ./evolution/run.sh          the real thing
#
# SIZE      smoke (default), small, medium or full     WORKERS   runs at once (default 32)
# API_KEY   only if the server needs one               MAX_RUNS  stop after this many (default: no limit)
# EXTRA     JSON added to each request, e.g. '{"chat_template_kwargs": {"enable_thinking": false}}'
# CHOICE    auto, if the server cannot insist on a tool call       STEPS  steps an agent may take (default 24)
# ONLY      one stage: doctor calibrate plan grow exam delta again report
set -euo pipefail
cd "$(dirname "$0")/.."
: "${BASE_URL:?say where the model server is, e.g. BASE_URL=http://localhost:8000/v1}" "${MODEL:?say which model, e.g. MODEL=glm-5.3}"
export BASE_URL MODEL SIZE="${SIZE:-smoke}" WORKERS="${WORKERS:-32}" MAX_RUNS="${MAX_RUNS:-0}" STEPS="${STEPS:-24}"
miss=""; for c in cargo python3 curl bwrap timeout; do command -v "$c" >/dev/null || miss="$miss $c"; done
[ -z "$miss" ] || { echo "missing:$miss   (Rust: https://rustup.rs   bwrap: the 'bubblewrap' package)"; exit 1; }
python3 -c 'import sys; sys.exit(sys.version_info < (3, 11))' || { echo "Python 3.11 or newer is needed"; exit 1; }
ulimit -n "$(ulimit -Hn)" 2>/dev/null || true
echo "building Tacit"; cargo build --release --quiet
python3 evolution/test.py
OUT="${OUT:-evolution/out-$SIZE}"; mkdir -p "$OUT"
PORT="$(python3 -c 'import socket; s = socket.socket(); s.bind(("127.0.0.1", 0)); print(s.getsockname()[1])')"
python3 evolution/relay.py "$PORT" & relay=$!
trap 'kill $relay 2>/dev/null || true' EXIT
for _ in $(seq 50); do curl -s -o /dev/null "http://127.0.0.1:$PORT/" && break; sleep 0.1; done
MODEL_URL="http://127.0.0.1:$PORT" python3 evolution/evolve.py "$OUT" "${ONLY:-all}" 2>&1 | tee -a "$OUT/evolve.log"
