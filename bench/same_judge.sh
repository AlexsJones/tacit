#!/usr/bin/env bash
# Does this build judge old recordings, and attack old programs, exactly as another build does?   usage: same_judge.sh OTHER_BINARY
set -eu; cd "$(dirname "$0")/.."; new=target/release/tacit; old=$1; e=runs/exam-1; bad=0
for p in "$e"/programs/*.tac; do g=$(basename "$p" .tac)
  for how in judge break; do
    for b in "$new" "$old"; do
      if [ $how = judge ]; then "$b" judge "$p" bench/goals/incident.goal "$e"/runs/"$g"-*.jsonl --want "$e/answers"; else "$b" break "$p" bench/goals/incident.goal --cases "$e/cases" --want "$e/answers"; fi > "/tmp/same-$$-$(basename "$b")" 
    done
    n=$(wc -c < "/tmp/same-$$-tacit"); [ "$n" -gt 100 ] || { echo "$g $how: no output"; bad=1; }
    if cmp -s "/tmp/same-$$-tacit" "/tmp/same-$$-$(basename "$old")"; then echo "$g $how: same ($n bytes)"; else echo "$g $how: DIFFERENT"; bad=1; fi
  done
done; rm -f /tmp/same-$$-*; exit $bad
