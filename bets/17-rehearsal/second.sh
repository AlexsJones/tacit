#!/usr/bin/env bash
# The second rehearsal for bet 3, in one command. It does not count.
#
#   BASE_URL=http://HOST:PORT/v1 MODEL=zai-org/GLM-5.3 ./bets/17-rehearsal/second.sh
#
# 1. The look at effort (bets/28-effort-look, 12 questions, about 15 minutes): at which reasoning effort does a worker
#    finish its answer? In the first rehearsal most answers on every side used all their tokens and said nothing.
# 2. The rehearsal on two new companies (23 and 24, 20 hidden rules, each for 3 of 12 customers), at the highest effort
#    that the look calls usable. With Tacit, without Tacit in one turn, and without Tacit with code.
#
# If no effort is usable, nothing more is started, and it says so.
# Stop it at any time and run the same command again: what is done is not done twice.
#
# EFFORT      given: no look, the rehearsal runs at this effort
# ONLY=look   stop after the look
# SIZES, DRAWS, SIDES, AT_ONCE, RUNS, API_KEY, MAX_TOKENS, ASK: as in run.sh. OUT: where the results go (default bets/17-rehearsal/out-2)
set -euo pipefail
cd "$(dirname "$0")/../.."; H=bets/17-rehearsal
if [ -z "${EFFORT:-}" ]; then
  ./bets/28-effort-look/run.sh; R="${LOOK_OUT:-bets/28-effort-look/out}/result.txt"
  EFFORT="$(sed -n 's/^The highest effort that is usable: //p' "$R" | tail -1)"
  [ -n "$EFFORT" ] || { echo; echo "NO EFFORT IS USABLE, so the rehearsal was not started. Send the look back as it says above."; exit 1; }
fi
[ "${ONLY:-}" = look ] && exit 0
echo; echo "THE REHEARSAL RUNS AT EFFORT $EFFORT"; export EFFORT
SPARSE="${SPARSE:-3}" SIZES="${SIZES:-20}" DRAWS="${DRAWS:-23 24}" SIDES="${SIDES:-plain code seen}" OUT="${OUT:-$H/out-2}" "$H/run.sh"
echo; echo "The look goes back with it:  git add ${LOOK_OUT:-bets/28-effort-look/out} ${OUT:-$H/out-2} && git commit -m \"Second rehearsal for bet 3\" && git push"
