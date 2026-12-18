#!/usr/bin/env bash
# A look with the model that decides nothing: at which reasoning effort does a worker finish its answer?
# 12 questions, at most 6 at once, about 15 minutes. Run it again and only what is missing is asked.
#
#   BASE_URL=http://HOST:PORT/v1 MODEL=zai-org/GLM-5.3 ./bets/28-effort-look/run.sh
#
# EFFORTS     the efforts to try (default "low medium high")
# TRIES       how often each question is asked at each effort (default 2)
# AT_ONCE     questions at once (default 6). MAX_TOKENS: the most tokens for an answer (default 64000, as in the rehearsal)
# LOOK_OUT    where the answers go (default bets/28-effort-look/out)
# API_KEY, ASK: as in the rehearsal
set -euo pipefail
cd "$(dirname "$0")/../.."; B=bets/28-effort-look
[ -f bets/17-rehearsal/out-sparse3/n20-d21-tacit-seen/log.jsonl ] || { echo "the rehearsal of 18 December is not here: git pull first"; exit 1; }
if [ -z "${ASK:-}" ]; then : "${BASE_URL:?say where the model server is, e.g. BASE_URL=http://localhost:8000/v1}" "${MODEL:?say which model, e.g. MODEL=zai-org/GLM-5.3}"; fi
echo "building"; cargo build --release --quiet; (cd bets/rig && cargo build --release --quiet)
O="${LOOK_OUT:-$B/out}"; mkdir -p "$O"; bets/rig/target/release/rig effort-look 17-rehearsal/out-sparse3 "${O#bets/}" | tee "$O/result.txt"
echo; echo "To send it back:  git add $O && git commit -m \"A look at effort\" && git push"
