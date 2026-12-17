#!/usr/bin/env bash
# Can a swarm find out what nobody wrote down? The whole experiment on your own model server, from one command.
# Stop it at any time and run the same command again: it carries on where it was.
#
#   BASE_URL=http://HOST:PORT/v1 MODEL=glm-5.3 ./evolution/run.sh                         first: a check of everything, about 100 short runs
#   BASE_URL=http://HOST:PORT/v1 MODEL=glm-5.3 SIZE=full WORKERS=48 ./evolution/run.sh    then: the experiment
#
# SIZE      smoke (default), small (one swarm of each kind) or full (three of each)
# WORKERS   agents at work at once (default 32). As many as your server takes without queueing
# API_KEY   only if the server needs one               MAX_RUNS  stop after this many (default: no limit)
# EXTRA     JSON added to each request, e.g. '{"chat_template_kwargs": {"enable_thinking": false}}'
# CHOICE    auto, if the server cannot insist on a tool call        STREAM=0  if it cannot send answers in pieces
# RETRY     how often to wait 10 minutes and carry on when the server stops answering authors (default 24)
# ONLY      one stage: doctor ceiling plan grow exam path delta join report
# FORCE=1   carry on even if the ceiling stage says stop (see PLAN.md)
set -euo pipefail
cd "$(dirname "$0")/.."
: "${BASE_URL:?say where the model server is, e.g. BASE_URL=http://localhost:8000/v1}" "${MODEL:?say which model, e.g. MODEL=glm-5.3}"
export BASE_URL MODEL SIZE="${SIZE:-smoke}" WORKERS="${WORKERS:-32}" MAX_RUNS="${MAX_RUNS:-0}" STEPS="${STEPS:-40}" PYTHONDONTWRITEBYTECODE=1
miss=""; for c in cargo python3 curl bwrap timeout; do command -v "$c" >/dev/null || miss="$miss $c"; done
[ -z "$miss" ] || { echo "missing:$miss   (Rust: https://rustup.rs   bwrap: the 'bubblewrap' package)"; exit 1; }
python3 -c 'import sys; sys.exit(sys.version_info < (3, 11))' || { echo "Python 3.11 or newer is needed"; exit 1; }
ulimit -n "$(ulimit -Hn)" 2>/dev/null || true
echo "building Tacit"; cargo build --release --quiet
echo "checking the experiment itself"; python3 evolution/test.py
OUT="${OUT:-evolution/out-$SIZE}"; mkdir -p "$OUT"
PORT="$(python3 -c 'import socket; s = socket.socket(); s.bind(("127.0.0.1", 0)); print(s.getsockname()[1])')"
LOG="$OUT/relay.log" python3 evolution/relay.py "$PORT" & relay=$!
trap 'kill $relay 2>/dev/null || true' EXIT
for _ in $(seq 50); do curl -s -o /dev/null "http://127.0.0.1:$PORT/" && break; sleep 0.1; done
# 7 means that the authors got no answer. Wait for the server and carry on, RETRY times at most. Everything else is final.
for n in $(seq 0 "${RETRY:-24}"); do
  s=0; MODEL_URL="http://127.0.0.1:$PORT" python3 evolution/evolve.py "$OUT" "${ONLY:-all}" 2>&1 | tee -a "$OUT/evolve.log" || s=$?
  [ "$s" = 7 ] && [ "$n" -lt "${RETRY:-24}" ] || exit "$s"
  echo "trying again in ${PAUSE:-600} seconds (Ctrl-C is safe)" | tee -a "$OUT/evolve.log"; sleep "${PAUSE:-600}"
done
