#!/usr/bin/env bash
# A rehearsal for bet 3: the same swarm with Tacit and without it, on the same companies, as the work grows.
# It does not count. It shows whether both sides get something right at each size, which bet 3 needs before it is run.
# Stop it at any time and run the same command again: a swarm that is done is not run twice.
#
#   BASE_URL=http://HOST:PORT/v1 MODEL=glm-5.3 ./bets/17-rehearsal/run.sh
#
# SIDES       which sides to run (default "plain code one many seen"). With less room on the server: SIDES="plain code seen"
# SIZES       hidden rules in a company (default "3 5 10 20")
# DRAWS       which companies of each size (default "21 22")
# AT_ONCE     swarms at work at once (default 8). Each has up to 4 workers asking at a time
# RUNS        questions a swarm may ask (default 36, the same on every side)
# API_KEY     only if the server needs one. It is never written to a file
# EFFORT      how much a GLM model thinks: low, high or max (default high)
# MAX_TOKENS  most tokens in one answer, thinking included (default 64000)
# EXTRA       JSON added to each request, in place of what EFFORT adds
# SPARSE      3 means: every hidden rule is in force for 3 of the 12 customers only (bets/20-sparse). Then more rules are more
#             things to find and not more rules behind every balance. Every side is told that a rule may be for some customers
#             only, and the Tacit programs know the fact `customer`. Left out, the companies are as before. Results go to their own folder
# MINUTES     most minutes for one swarm with Tacit (default 600, so that it does not cut in: the side without Tacit has no clock).
#             A swarm that runs out of time is no result. Run the command again: the answers so far are kept
# ASK         a command that answers in the place of a model, for trying the script out
set -euo pipefail
cd "$(dirname "$0")/../.."; H=bets/17-rehearsal; SIDES="${SIDES:-plain code one many seen}"; for s in $SIDES; do case "$s" in plain|code|one|many|seen) ;; *) echo "SIDES are plain, code, one, many and seen"; exit 1 ;; esac; done; if [ "${SPARSE:-0}" = 0 ]; then unset SPARSE; OUT="${OUT:-$H/out}"; else export SPARSE; OUT="${OUT:-$H/out-sparse$SPARSE}"; fi
for c in cargo curl bwrap python3; do command -v "$c" >/dev/null || { echo "missing: $c"; exit 1; }; done
if [ -z "${ASK:-}" ]; then : "${BASE_URL:?say where the model server is, e.g. BASE_URL=http://localhost:8000/v1}" "${MODEL:?say which model, e.g. MODEL=glm-5.3}"
  THINK_AS='{"chat_template_kwargs": {"reasoning_effort": "'"${EFFORT:-high}"'"}}'
  export MAX_TOKENS="${MAX_TOKENS:-64000}"; case "${MODEL:-}" in *[gG][lL][mM]*) export EXTRA="${EXTRA:-$THINK_AS}" ;; esac; fi
echo "building"; cargo build --release --quiet; (cd bets/rig && cargo build --release --quiet); RIG="$PWD/bets/rig/target/release/rig"
[ -n "${ASK:-}" ] || "$RIG" race-doctor || { echo "The server has to give such an answer first. Nothing was started."; exit 1; }
export MINUTES="${MINUTES:-600}"; mkdir -p "$OUT"; ulimit -n 4096 2>/dev/null || true
# What ran, kept with the results: the commit, and how the model was asked.
[ -f "$OUT/what-ran.txt" ] || { echo "commit $(git rev-parse HEAD 2>/dev/null || echo unknown)"; git status --short -- src bets/rig bets/17-rehearsal ':(exclude,glob)bets/*/out*/**' 2>/dev/null | sed 's/^/NOT COMMITTED: /'; echo "SIDES=$SIDES SIZES=${SIZES:-3 5 10 20} DRAWS=${DRAWS:-21 22} SPARSE=${SPARSE:-no} RUNS=${RUNS:-36} MODEL=${MODEL:-} MAX_TOKENS=${MAX_TOKENS:-} EXTRA=${EXTRA:-} ASK=${ASK:+a stand-in}"; } > "$OUT/what-ran.txt"
# What the workers are shown is kept with the results. With SPARSE every page says that a rule may be for some customers only.
P="$OUT/pages"; mkdir -p "$P/one" "$P/many" "$P/seen"; cp "$H"/one/* "$P/one/"; cp "$H"/many/* "$P/many/"; cp "$H"/seen/* "$P/seen/"; cp "$H/PLAIN.md" "$H/PLAIN-CODE.md" "$P/"
if [ -n "${SPARSE:-}" ]; then HINT=' A rule may be in force for some customers only.'
  for f in "$P/one/FIND.md" "$P/many/FIND.md" "$P/seen/FIND.md" "$P/PLAIN.md" "$P/PLAIN-CODE.md"; do sed -i "1s/or the balance of some customers\./or the balance of some customers.$HINT/" "$f"; done
  for f in "$P/one/MORE.md" "$P/many/MORE.md" "$P/seen/MORE.md"; do sed -i "1s/house rules that nobody wrote down\./house rules that nobody wrote down.$HINT/" "$f"; done
  for f in "$P"/*/FIND.md "$P"/*/MORE.md "$P"/PLAIN*.md; do grep -q 'for some customers only' "$f" || { echo "no place for the hint in $f"; exit 1; }; done
  for d in one many seen; do grep -qx customer "$P/$d/KNOWN.md" || echo customer >> "$P/$d/KNOWN.md"; done; fi
PP="${P#bets/}"
# The five sides. `plain` and `code` have no Tacit: in `code` a worker can have its own Python run on the past months before it answers, and every such turn is one of its swarm's runs. `one` is the Tacit program where a worker names the one amount it believes in, `many` the one where it names many candidates. In `seen` Tacit first names the amounts that the pennies show, with no worker (`amounts_seen`), and workers name the rest.
one() { PROGRAM="$PP/one" "$RIG" tangled "$1" "$2" "${OUT#bets/}/n$1-d$2-tacit-one"  > "$OUT/n$1-d$2-tacit-one.txt"  2>&1 || true; }
many() { PROGRAM="$PP/many" "$RIG" tangled "$1" "$2" "${OUT#bets/}/n$1-d$2-tacit-many" > "$OUT/n$1-d$2-tacit-many.txt" 2>&1 || true; }
seen() { PROGRAM="$PP/seen" "$RIG" tangled "$1" "$2" "${OUT#bets/}/n$1-d$2-tacit-seen" > "$OUT/n$1-d$2-tacit-seen.txt" 2>&1 || true; }
plain() { PAGE="$PP/PLAIN.md" "$RIG" plain "$1" "$2" "${OUT#bets/}/n$1-d$2-plain" > "$OUT/n$1-d$2-plain.txt" 2>&1 || true; }
code() { TURNS=3 PAGE="$PP/PLAIN-CODE.md" "$RIG" plain "$1" "$2" "${OUT#bets/}/n$1-d$2-plain-code" > "$OUT/n$1-d$2-plain-code.txt" 2>&1 || true; }
# The program `seen` with no worker asked: what Tacit reads from the pennies by itself. No model. It shows how much the workers bring on top.
alone() { RUNS=0 ASK=false PROGRAM="$PP/seen" "$RIG" tangled "$1" "$2" "${OUT#bets/}/n$1-d$2-tacit-alone" > "$OUT/n$1-d$2-tacit-alone.txt" 2>&1 || true; }
export -f one many seen plain code alone; export RIG OUT PP
for n in ${SIZES:-3 5 10 20}; do for d in ${DRAWS:-21 22}; do for side in $SIDES alone; do echo "$side $n $d"; done; done; done | xargs -P "${AT_ONCE:-8}" -L 1 bash -c '"$0" "$1" "$2"; echo "done: $0, $1 rules, company $2"'
# What each swarm with Tacit did, step by step, and where it stood still: made from its own log, for people to read.
for d in "$OUT"/n*-d*-tacit-*/; do d="${d%/}"; [ -f "$d/log.jsonl" ] && "$RIG" account "${d#bets/}" > "$OUT/account-$(basename "$d").txt" 2>&1 || true; done
# One column for each side. "-" is a side that was not asked for, "none" one that did not finish.
ran() { case "$1" in plain) w=plain ;; plain-code) w=code ;; tacit-one) w=one ;; tacit-many) w=many ;; tacit-seen) w=seen ;; *) return 0 ;; esac; case " $SIDES " in *" $w "*) return 0 ;; esac; return 1; }
COLS="plain plain-code tacit-one tacit-many tacit-seen tacit-alone"
echo; echo "Balances right on new months, of 120. tacit-alone is the program seen with no worker asked"; { printf '%-6s %-8s %-6s' rules company start; for c in $COLS; do printf ' %-11s' "$c"; done; echo; } | sed 's/  *$//'
for n in ${SIZES:-3 5 10 20}; do for d in ${DRAWS:-21 22}; do
  get() { sed -n 's/^Balances right on new months: \([0-9]*\) of [0-9]* (\([0-9]*\) at the start).*/\1 \2/p' "$OUT/n$n-d$d-$1.txt" 2>/dev/null | tail -1; }
  a=($(get tacit-alone || true)); printf '%-6s %-8s %-6s' "$n" "$d" "${a[1]:-?}"; for c in $COLS; do v=($(get "$c" || true)); if ran "$c"; then printf ' %-11s' "${v[0]:-none}"; else printf ' %-11s' "-"; fi; done; echo
done; done | sed 's/  *$//' | tee "$OUT/table.txt"
# With many rules hardly any balance is right to the penny on either side. So the wrong money that each side puts right is shown as well: 100 is all of it, 0 is none, less than 0 is worse than the start.
echo; echo "Wrong money put right on new months, in percent"; { printf '%-6s %-8s' rules company; for c in $COLS; do printf ' %-11s' "$c"; done; echo; } | sed 's/  *$//'
for n in ${SIZES:-3 5 10 20}; do for d in ${DRAWS:-21 22}; do
  get() { sed -n 's/^Wrong money put right on new months: \(-\{0,1\}[0-9]*\)%.*/\1/p' "$OUT/n$n-d$d-$1.txt" 2>/dev/null | tail -1; }
  printf '%-6s %-8s' "$n" "$d"; for c in $COLS; do v="$(get "$c" || true)"; if ran "$c"; then printf ' %-11s' "${v:-none}"; else printf ' %-11s' "-"; fi; done; echo
done; done | sed 's/  *$//' | tee "$OUT/money.txt"
# An answer that thought until there was no room left, and said nothing, is a run spent for nothing. If one side has many more of them, the limit decides and not the side.
echo; echo "Answers with nothing said, cut off at the most tokens"; for f in "$OUT"/n*-d*-*.txt; do l="$(grep -h '^Answers with nothing said' "$f" | tail -1 || true)"; [ -n "$l" ] && printf '%-28s %s\n' "$(basename "$f" .txt)" "${l##*: }"; done | tee "$OUT/cut-off.txt"
echo; echo "\"none\" means that side did not finish: see its file in $OUT. To send it back:  git add $OUT && git commit -m \"Rehearsal for bet 3\" && git push"
