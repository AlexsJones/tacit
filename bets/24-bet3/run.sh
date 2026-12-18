#!/usr/bin/env bash
# Bet 3 of the goal: does a swarm with Tacit get more balances right than the same swarm without it, as the work grows?
# THIS ONE COUNTS, and each company is used once. Run the rehearsal first (bets/17-rehearsal/run.sh): it has to show that
# neither side gets nearly everything or nearly nothing right. Stop this at any time and run the same command again:
# a swarm that is done is not run twice.
#
#   BASE_URL=http://HOST:PORT/v1 MODEL=glm-5.3 ./bets/24-bet3/run.sh
#
# TACIT       the Tacit program: seen (default), many or one, as in bets/17-rehearsal
# PLAIN       the side without Tacit: code (default: a worker can have its own Python run on the past months, up to three
#             turns, and every turn is one of the swarm's runs) or plain (one turn, no code run for it)
# SPARSE      3 means: every hidden rule is in force for 3 of the 12 customers only. Left out, the companies are as before
# SIZES       hidden rules in a company (default "5 10 20 40"; 40 is all 37 rules that there are)
# DECIDE      the sizes that decide (default "20 40", as the goal says). The others are reported
# DRAWS       which companies of each size (default "31 32 33 34 35": five of each, so ten decide)
# AT_ONCE     swarms at work at once (default 8). RUNS: questions a swarm may ask (default 36, the same on both sides)
# MINUTES     most minutes for one swarm with Tacit (default 600, so that it does not cut in: the side without Tacit has no clock).
#             A swarm that runs out of time is no result. Run the command again: the answers so far are kept
# API_KEY, EFFORT, MAX_TOKENS, EXTRA, ASK: as in the rehearsal
set -euo pipefail
cd "$(dirname "$0")/../.."; H=bets/17-rehearsal; B=bets/24-bet3; TACIT="${TACIT:-seen}"; PLAIN="${PLAIN:-code}"
if [ "${SPARSE:-0}" = 0 ]; then unset SPARSE; OUT="${OUT:-$B/out}"; else export SPARSE; OUT="${OUT:-$B/out-sparse$SPARSE}"; fi
SIZES="${SIZES:-5 10 20 40}"; DECIDE="${DECIDE:-20 40}"; DRAWS="${DRAWS:-31 32 33 34 35}"
[ -f "$H/$TACIT/swarm.tacit" ] || { echo "no Tacit program $H/$TACIT"; exit 1; }; case "$PLAIN" in code|plain) ;; *) echo "PLAIN is code or plain"; exit 1 ;; esac
for c in cargo curl bwrap python3 git; do command -v "$c" >/dev/null || { echo "missing: $c"; exit 1; }; done
if [ -z "${ASK:-}" ]; then : "${BASE_URL:?say where the model server is, e.g. BASE_URL=http://localhost:8000/v1}" "${MODEL:?say which model, e.g. MODEL=glm-5.3}"
  THINK_AS='{"chat_template_kwargs": {"reasoning_effort": "'"${EFFORT:-high}"'"}}'
  export MAX_TOKENS="${MAX_TOKENS:-64000}"; case "${MODEL:-}" in *[gG][lL][mM]*) export EXTRA="${EXTRA:-$THINK_AS}" ;; esac; fi
# It runs from a commit, so that what ran can be shown. Folders of results (out...) are no changes.
DIRTY="$(git status --short -- src bets/rig bets/17-rehearsal bets/24-bet3 bets/06-race bets/16-plain ':(exclude,glob)bets/*/out*/**' | sed 's/^/NOT COMMITTED: /')"
[ -z "$DIRTY" ] || [ -n "${ASK:-}" ] || { echo "There are changes that are not committed:"; echo "$DIRTY"; echo "Bet 3 runs from a commit, so that what ran can be shown. Nothing was started."; exit 1; }
echo "building"; cargo build --release --quiet; (cd bets/rig && cargo build --release --quiet); RIG="$PWD/bets/rig/target/release/rig"
[ -n "${ASK:-}" ] || "$RIG" race-doctor || { echo "The server has to give such an answer first. Nothing was started."; exit 1; }
export MINUTES="${MINUTES:-600}"; mkdir -p "$OUT"; ulimit -n 4096 2>/dev/null || true
# What was run is kept with the results: the commit, anything not committed, and every setting.
[ -f "$OUT/what-ran.txt" ] || { echo "commit $(git rev-parse HEAD)"; [ -z "$DIRTY" ] || echo "$DIRTY"; echo "TACIT=$TACIT PLAIN=$PLAIN SPARSE=${SPARSE:-no} SIZES=$SIZES DECIDE=$DECIDE DRAWS=$DRAWS RUNS=${RUNS:-36} MODEL=${MODEL:-a script in its place} EFFORT=${EFFORT:-high}"; } > "$OUT/what-ran.txt"
# What the workers are shown is kept with the results. With SPARSE every page says that a rule may be for some customers only.
P="$OUT/pages"; mkdir -p "$P/tacit"; cp "$H/$TACIT"/* "$P/tacit/"; cp "$H/PLAIN.md" "$H/PLAIN-CODE.md" "$P/"
if [ -n "${SPARSE:-}" ]; then HINT=' A rule may be in force for some customers only.'
  for f in "$P/tacit/FIND.md" "$P/PLAIN.md" "$P/PLAIN-CODE.md"; do sed -i "1s/or the balance of some customers\./or the balance of some customers.$HINT/" "$f"; done
  sed -i "1s/house rules that nobody wrote down\./house rules that nobody wrote down.$HINT/" "$P/tacit/MORE.md"
  for f in "$P/tacit/FIND.md" "$P/tacit/MORE.md" "$P"/PLAIN*.md; do grep -q 'for some customers only' "$f" || { echo "no place for the hint in $f"; exit 1; }; done
  grep -qx customer "$P/tacit/KNOWN.md" || echo customer >> "$P/tacit/KNOWN.md"; fi
PP="${P#bets/}"
tacit() { PROGRAM="$PP/tacit" "$RIG" tangled "$1" "$2" "${OUT#bets/}/n$1-d$2-tacit" > "$OUT/n$1-d$2-tacit.txt" 2>&1 || true; }
plain() { if [ "$PLAIN" = code ]; then TURNS=3 PAGE="$PP/PLAIN-CODE.md" "$RIG" plain "$1" "$2" "${OUT#bets/}/n$1-d$2-plain" > "$OUT/n$1-d$2-plain.txt" 2>&1 || true; else PAGE="$PP/PLAIN.md" "$RIG" plain "$1" "$2" "${OUT#bets/}/n$1-d$2-plain" > "$OUT/n$1-d$2-plain.txt" 2>&1 || true; fi; }
# The same Tacit program with no worker asked: what Tacit reads from the pennies by itself. No model, and it decides nothing. It shows how much of Tacit's lead the workers brought.
alone() { RUNS=0 ASK=false PROGRAM="$PP/tacit" "$RIG" tangled "$1" "$2" "${OUT#bets/}/n$1-d$2-alone" > "$OUT/n$1-d$2-alone.txt" 2>&1 || true; }
export -f tacit plain alone; export RIG OUT PP PLAIN
for n in $SIZES; do for d in $DRAWS; do for side in plain tacit alone; do echo "$side $n $d"; done; done; done | xargs -P "${AT_ONCE:-8}" -L 1 bash -c '"$0" "$1" "$2"; echo "done: $0, $1 rules, company $2"'
for d in "$OUT"/n*-d*-tacit/; do d="${d%/}"; [ -f "$d/log.jsonl" ] && "$RIG" account "${d#bets/}" > "$OUT/account-$(basename "$d").txt" 2>&1 || true; done
{ echo "ALL SIZES, reported"; { "$RIG" verdict "${OUT#bets/}" "$SIZES" "$DRAWS" tacit plain alone || true; } | sed -n '1,/^$/p'; echo "THE SIZES THAT DECIDE: $DECIDE"; "$RIG" verdict "${OUT#bets/}" "$DECIDE" "$DRAWS" tacit plain alone || true; } | tee "$OUT/verdict.txt"
echo; echo "To send it back:  git add $OUT && git commit -m \"Bet 3\" && git push"
