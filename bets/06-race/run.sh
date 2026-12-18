#!/usr/bin/env bash
# Does a swarm do better when its workers leave Tacit behind than when they leave notes in English?
# Stop it at any time and run the same command again: it carries on where it was, and asks nothing twice.
#
#   BASE_URL=http://HOST:PORT/v1 MODEL=glm-5.3 ./bets/06-race/run.sh          first: a rehearsal, 2 companies, does not count
#   BASE_URL=http://HOST:PORT/v1 MODEL=glm-5.3 ./bets/06-race/run.sh final    then: 10 companies. Only once there is a file FROZEN here
#
# WORKERS     agents at work at once (default 32). 16 is all a rehearsal can use, and 80 all the final can
# API_KEY     only if the server needs one. It is never written to a file
# EFFORT      how much a GLM model thinks: low, high or max (default high). Without it, GLM-5.3 takes max and rarely gets to an answer
# MAX_TOKENS  most tokens in one answer, thinking included (default 64000)
# EXTRA       JSON added to each request, in place of what EFFORT adds
# STREAM=0    if the server cannot send answers in pieces
# RETRY       how often to wait 10 minutes and carry on when the server has gone away (default 24)
set -euo pipefail
# The goal of 17 December 2026 replaced this test. It ran on the rig by mistake once, so it now asks first.
[ "${OLD_GOAL:-}" = yes ] || { echo "This is the test of an older goal (bet 6). The goal in force replaced it."; echo "What to run now is in README.md at the top of the repo: first ./bets/17-rehearsal/run.sh"; echo "To run this old test all the same, set OLD_GOAL=yes. Nothing was started."; exit 1; }
cd "$(dirname "$0")/../.."; H=bets/06-race; WHAT="${1:-rehearsal}"
for c in cargo curl git; do command -v "$c" >/dev/null || { echo "missing: $c   (Rust: https://rustup.rs)"; exit 1; }; done
if [ -z "${ASK:-}${DEEPSEEK:-}" ]; then : "${BASE_URL:?say where the model server is, e.g. BASE_URL=http://localhost:8000/v1}" "${MODEL:?say which model, e.g. MODEL=glm-5.3}"; fi
THINK_AS='{"chat_template_kwargs": {"reasoning_effort": "'"${EFFORT:-high}"'"}}'
if [ -z "${DEEPSEEK:-}" ]; then export MAX_TOKENS="${MAX_TOKENS:-64000}"; case "${MODEL:-}" in *[gG][lL][mM]*) export EXTRA="${EXTRA:-$THINK_AS}" ;; esac; fi
case "$WHAT" in
  rehearsal) SEED=rehearsal ;;
  final) [ -f $H/FROZEN ] || { echo "There is no $H/FROZEN yet. First the rehearsal, then the code is frozen and the rules are drawn."; exit 1; }
    SEED="$(tr -d '[:space:]' < $H/FROZEN)"; git diff --quiet "$SEED" -- src bets/rig/src $H/run.sh $H/'*.tacit' $H/'*.md' ':!'$H/README.md || { echo "The code is not the same as when it was frozen ($SEED)."; exit 1; } ;;
  *) echo "run.sh [rehearsal|final]"; exit 1 ;;
esac
[ "$WHAT" = final ] && D=out-final || D=out-rehearsal-2   # out-rehearsal is the first one, which was void
OUT="${OUT:-$H/$D}"; ulimit -n 4096 2>/dev/null || true
echo "building"; cargo build --release --quiet; (cd bets/rig && cargo build --release --quiet); RIG=bets/rig/target/release/rig
[ -n "${ASK:-}" ] || $RIG race-doctor || { echo "The server has to give such an answer first. Nothing was started."; exit 1; }
$RIG race-check "$PWD/$OUT" || { echo "Nothing was started."; exit 1; }
for n in $(seq 0 "${RETRY:-24}"); do
  s=0; $RIG race "$SEED" "$PWD/$OUT" || s=$?
  [ "$s" = 7 ] && [ "$n" -lt "${RETRY:-24}" ] || break
  echo "the server went away. Trying again in ${PAUSE:-600} seconds (Ctrl-C is safe)"; sleep "${PAUSE:-600}"
done
echo; echo "To send it back:  git add $OUT && git commit -m \"Bet 6: $WHAT\" && git push"; exit "$s"
