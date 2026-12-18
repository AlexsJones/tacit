#!/usr/bin/env bash
# Bet 4 of the goal: the main agent improves the program where it stalls. Does the changed program beat the one it started from?
#
#   BASE_URL=http://HOST:PORT/v1 MODEL=glm-5.3 SPARSE=3 ./bets/27-bet4/run.sh
#
# 1. PRACTICE  the program that there is (bets/17-rehearsal/BASE) runs on practice companies. An account is made of each run.
# 2. IMPROVE   the main agent reads the program, its texts and those accounts, and writes a changed program. Workers that only
#              pretend try it out. bets/27-bet4/out*/delta.txt shows exactly what changed. From here on nothing is changed.
# 3. DECIDE    both programs run on new companies, which nobody has had. THIS PART COUNTS, and each company is used once.
# Stop it at any time and run the same command again: nothing that is done is run twice, and nobody is asked twice.
#
# ONLY        improve: stop after step 2, to read delta.txt before the part that counts. Run again without it to go on
# BASE        the program to start from: seen (default), many or one, as in bets/17-rehearsal
# SPARSE      3 means: every hidden rule is in force for 3 of the 12 customers only. Left out, the companies are as before
# SIZE        hidden rules in a company (default 20)
# PRACTICE    the practice companies (default "41 42 43"). The first one's past months are used to try the changed program out
# DRAWS       the new companies (default "51 52 53 54 55 56"). With five or more, winning on every one of them is p < 0.05
# AT_ONCE     swarms at work at once (default 8). RUNS: questions a swarm may ask (default 36, the same for both programs)
# MINUTES     most minutes for one swarm (default 600). A swarm that runs out of time is no result: run the command again
# API_KEY, EFFORT, MAX_TOKENS, EXTRA, ASK: as in the rehearsal
set -euo pipefail
cd "$(dirname "$0")/../.."; H=bets/17-rehearsal; B=bets/27-bet4; BASE="${BASE:-seen}"; N="${SIZE:-20}"
if [ "${SPARSE:-0}" = 0 ]; then unset SPARSE; OUT="${OUT:-$B/out}"; else export SPARSE; OUT="${OUT:-$B/out-sparse$SPARSE}"; fi
PRACTICE="${PRACTICE:-41 42 43}"; DRAWS="${DRAWS:-51 52 53 54 55 56}"
[ -f "$H/$BASE/swarm.tacit" ] || { echo "no Tacit program $H/$BASE"; exit 1; }
for c in cargo curl diff git; do command -v "$c" >/dev/null || { echo "missing: $c"; exit 1; }; done
if [ -z "${ASK:-}" ]; then : "${BASE_URL:?say where the model server is, e.g. BASE_URL=http://localhost:8000/v1}" "${MODEL:?say which model, e.g. MODEL=glm-5.3}"
  THINK_AS='{"chat_template_kwargs": {"reasoning_effort": "'"${EFFORT:-high}"'"}}'
  export MAX_TOKENS="${MAX_TOKENS:-64000}"; case "${MODEL:-}" in *[gG][lL][mM]*) export EXTRA="${EXTRA:-$THINK_AS}" ;; esac; fi
# It runs from a commit, so that what ran can be shown. Folders of results (out...) are no changes.
DIRTY="$(git status --short -- src bets/rig bets/17-rehearsal bets/27-bet4 bets/06-race ':(exclude,glob)bets/*/out*/**' | sed 's/^/NOT COMMITTED: /')"
[ -z "$DIRTY" ] || [ -n "${ASK:-}" ] || { echo "There are changes that are not committed:"; echo "$DIRTY"; echo "Bet 4 runs from a commit, so that what ran can be shown. Nothing was started."; exit 1; }
echo "building"; cargo build --release --quiet; (cd bets/rig && cargo build --release --quiet); RIG="$PWD/bets/rig/target/release/rig"
[ -n "${ASK:-}" ] || "$RIG" race-doctor || { echo "The server has to give such an answer first. Nothing was started."; exit 1; }
export MINUTES="${MINUTES:-600}"; mkdir -p "$OUT"; ulimit -n 4096 2>/dev/null || true
# What was run is kept with the results: the commit, anything not committed, and every setting.
[ -f "$OUT/what-ran.txt" ] || { echo "commit $(git rev-parse HEAD)"; [ -z "$DIRTY" ] || echo "$DIRTY"; echo "BASE=$BASE SPARSE=${SPARSE:-no} SIZE=$N PRACTICE=$PRACTICE DRAWS=$DRAWS RUNS=${RUNS:-36} MODEL=${MODEL:-a script in its place} EFFORT=${EFFORT:-high}"; } > "$OUT/what-ran.txt"
# The program to start from and its texts, as the workers get them. With SPARSE every page says that a rule may be for some customers only.
P="$OUT/base"; HINT=''
if [ ! -f "$P/swarm.tacit" ]; then mkdir -p "$P"; cp "$H/$BASE"/* "$P/"
  if [ -n "${SPARSE:-}" ]; then HINT=' A rule may be in force for some customers only.'
    sed -i "1s/or the balance of some customers\./or the balance of some customers.$HINT/" "$P/FIND.md"; sed -i "1s/house rules that nobody wrote down\./house rules that nobody wrote down.$HINT/" "$P/MORE.md"
    for f in "$P/FIND.md" "$P/MORE.md"; do grep -q 'for some customers only' "$f" || { echo "no place for the hint in $f"; exit 1; }; done
    grep -qx customer "$P/KNOWN.md" || echo customer >> "$P/KNOWN.md"; fi; fi
[ -n "${SPARSE:-}" ] && HINT=' A rule may be in force for some customers only.'
PP="${P#bets/}"; O="${OUT#bets/}"
swarm() { PROGRAM="$3" "$RIG" tangled "$N" "$2" "$O/$1-d$2" > "$OUT/$1-d$2.txt" 2>&1 || true; echo "done: $1, company $2"; }
account() { for d in "$OUT"/$1-d*/; do d="${d%/}"; [ -f "$d/log.jsonl" ] && "$RIG" account "${d#bets/}" > "$OUT/account-$(basename "$d").txt" 2>&1 || true; done; }
right() { sed -n 's/^Balances right on new months: \([0-9]*\) of.*/\1/p' "$1" | tail -1; }
export -f swarm; export RIG OUT O N

echo "1. PRACTICE: the program that there is, on companies $PRACTICE"
for d in $PRACTICE; do echo "practice $d $PP"; done | xargs -P "${AT_ONCE:-8}" -L 1 bash -c 'swarm "$0" "$1" "$2"'
account practice
for d in $PRACTICE; do [ -n "$(right "$OUT/practice-d$d.txt")" ] || { echo "Practice company $d has no result yet: see $OUT/practice-d$d.txt. Run the same command again."; exit 1; }; done

echo "2. IMPROVE: the main agent writes a changed program"
G="$OUT/given"
if [ ! -f "$G/ACCOUNTS.md" ]; then mkdir -p "$G"; for f in "$P"/*.md; do cp "$f" "$G/"; done; cp "$P/swarm.tacit" "$G/START.tacit"; cp "$B/texts/SWARM.md" "$G/"; printf '%s' "$HINT" > "$G/HINT.md"
  for d in $PRACTICE; do echo "## Company $d: $(right "$OUT/practice-d$d.txt") of 120 balances right on new months"; echo; cat "$OUT/account-practice-d$d.txt"; echo; done > "$G/ACCOUNTS.md"; fi
[ -f "$OUT/changed/NO-PROGRAM" ] || "$RIG" improve "$N" "${PRACTICE%% *}" "$O" > "$OUT/improve.txt" 2>&1 || true
if [ ! -f "$OUT/changed/swarm.tacit" ]; then
  # Nobody answered: that is no result, and the same command asks again. A main agent that answered and wrote no program that runs has had its tries.
  grep -q '^NO PROGRAM.*wrote no program that runs' "$OUT/improve.txt" || { cat "$OUT/improve.txt"; echo "The main agent has not answered. Run the same command again."; exit 1; }
  echo "THE MAIN AGENT WROTE NO PROGRAM THAT RUNS. So the changed program is the one it started from, and it cannot win." | tee "$OUT/delta.txt"; cat "$OUT/improve.txt"; mkdir -p "$OUT/changed"; cp "$P"/* "$OUT/changed/"; cp "$P/swarm.tacit" "$OUT/changed/program.tacit"; touch "$OUT/changed/NO-PROGRAM"; fi
cat "$OUT/delta.txt"
[ "${ONLY:-}" = improve ] && { echo; echo "Stopped before the part that counts (ONLY=improve). The changed program is in $OUT/changed."; exit 0; }

echo; echo "3. DECIDE: both programs on new companies $DRAWS"
for d in $DRAWS; do echo "base $d $PP"; echo "changed $d $O/changed"; done | xargs -P "${AT_ONCE:-8}" -L 1 bash -c 'swarm "$0" "$1" "$2"'
account base; account changed
# The verdict reads n{SIZE}-d{COMPANY}-{side}.txt
for d in $DRAWS; do for s in base changed; do cp "$OUT/$s-d$d.txt" "$OUT/n$N-d$d-$s.txt"; done; done
{ echo "BET 4: the changed program against the one it started from, on new companies"; "$RIG" verdict "$O" "$N" "$DRAWS" changed base || true; } | tee "$OUT/verdict.txt"
echo; echo "What changed: $OUT/delta.txt"; echo "To send it back:  git add $OUT && git commit -m \"Bet 4\" && git push"
