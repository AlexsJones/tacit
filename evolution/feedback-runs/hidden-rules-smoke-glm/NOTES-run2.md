# What we learnt from the second smoke run (relay with streaming)

Run on 2026-12-16 20:48 -> 2026-12-17 07:22 UTC, branch at d1d4231,
same endpoint and machine as NOTES.md. This is what the streaming
relay and the new stops changed.

## The verdict machinery now works

- The `doctor` whole-author check passed: one author finished all
  40 steps, 763,490 tokens, 13,894 s (~3.9 hours), and left real
  edits (month_end, credits, pounds, invoice_amount,
  total_balances, balances). So the endpoint serves a full author
  conversation when the network is quiet. The old run never proved
  that.
- Ceiling passed as before: perfect Tacit 100% right in 1 step /
  ~2.9k tokens, template 0% right. Rules are neither guessable nor
  leaking.
- Real evolution happened for the first time: `notes1` generation 1
  made 2 of 2 new versions (best notes1-g1-00). Its children held
  58% balances right against the start's 25% on the same race.

## What still breaks, and what it looks like now

- From 05:10 the endpoint again cut author streams. With streaming
  on, the failure fingerprint is much more informative than
  RemoteDisconnected: retries alternating between ~950-1060 s
  cuts (five of them very close to 1000 s - it looks like a
  gateway or idle-time limit at about 17 minutes, not a silent
  connection) and instant 1-8 s failures (connection refused or
  reset before a byte). Worker runs in the same window were
  unaffected.
- The new guard did its job: the run STOPped with `2 of 2 authors
  of tacit1 generation 1 never got an answer. Nothing is lost`,
  instead of writing a vacuous Rethink verdict. State is complete
  on disk and the same command resumed it.
- After the window, `/v1/models` and a streaming chat probe both
  succeeded in about a second, and the resumed run carries on from
  notes1 generation 1.

## Working numbers for planning the small run

- A worker run: ~35 s of model time, ~12k tokens, ~75% cached.
- An author: ~3.9 hours and ~760k tokens at the extreme (40
  steps, most tokens repeats). With WORKERS=16 and 14 authors in
  smoke, authors dominate the wall clock by an order of magnitude.
  On the small run (10 authors/generation x 5 generations x 3
  arms) the author budget is the whole schedule: expect days, not
  hours, unless authors are cheaper in later generations (they
  inherit cached prefixes).
- Prefix caching is essential: without it the author token volume
  would be ruinous.

## What we would try next

1. Run `small` with WORKERS=16 when the site is stable, and budget
   for the authors: freeze an overnight+ window per generation.
2. The ~1000 s stream cut is worth one look from whoever owns the
   pool's gateway: if it is an idle timeout it will bite any long
   reasoning stream, and `MAX_TOKENS`/`STEPS` tuning on our side
   only works around it.
3. Consider checkpointing author conversations (step-level resume),
   since a 40-step author that dies at step 39 is the most
   expensive thing in the experiment to lose.
