# 29. Kill anywhere

First bet of the code-harness thread (Obsidian: "Tacit — Code Harness Thread", tenet 4:
*a run can stop anywhere and carry on, doing nothing twice*). No model. Minutes.

## Question
A Tacit program runs as a real process, with a stand-in that answers as a model server would.
It is stopped at a random moment and carried on from its recording. **Does it end with the same
recording and the same files as a run that nobody stopped?**

What was known before: a run killed *between steps* resumed with an identical recording
(principle 1). Not known: a kill in the middle of a step, inside a tool, while waiting for the
model, while carrying on, or with a recording that was not written to the end.

## Mark, set on 2026-12-19 before any counted run
**200 of 200 moments** end the same. One that does not is a fail.

A moment is one of two things:
- **A kill** (140): the whole process tree gets SIGKILL at a random time, as when a machine dies.
  In every third trial the run is killed a second time, while it is carrying on.
- **A cut** (60): the recording of a whole run is cut at a random byte, and the run carries on
  from that. A kill cannot land inside one write, so this stands for the write that never finished.

Four programs, 35 kills and 15 cuts each: `examples/incident.tac` and `examples/loops.tac`
(questions only), `examples/repair/repair.tac` (tools that change a file), and `doubt.tac`
here (the `doubt` agent of repair.tac: a dead end is undone and the files are put back).
The stand-in's replies are those of the programs' own tests, wrong answers included.

"The same" means: every event of the recording equal (leaving out `ms`, which is a time),
every file of the workspace equal, and the same exit code.

Also read, but not part of the mark: how many model calls are asked a second time.

## Not tested here
- Loss of power: the recording is never forced to disk, so a real machine crash can lose more
  than its last line. Only the cut stands in for this.
- Tacit alone dying while a tool lives on.
- Anything a tool does outside the workspace. No tool can, today.
- Carrying on under a changed program or kernel.

## Run it
    python3 -I bets/29-kill-anywhere/rig.py look         # one run of each, nobody stops it
    python3 -I bets/29-kill-anywhere/rig.py run bets/29-kill-anywhere/out

`out/summary.txt` has one line a program; `out/results.jsonl` one line a trial. Only the files
of trials that did not end the same are kept.

## Result (2026-12-19): PASSED at the first try, 200 of 200
`out/summary.txt`, `out/results.jsonl`. The run took 89 seconds.

| Program | Kills the same | Cuts the same | Kills landed: waiting for the model / in a tool / in Tacit |
|---|---|---|---|
| incident | 35 of 35 | 15 of 15 | 34 / 0 / 1 |
| loops | 35 of 35 | 15 of 15 | 35 / 0 / 0 |
| repair | 35 of 35 | 15 of 15 | 31 / 4 / 0 |
| doubt | 35 of 35 | 15 of 15 | 21 / 14 / 0 |

22 of the 140 kills came while the run was carrying on from an earlier kill.

**Where it is thin.** 121 of 140 kills landed while the run waited for the stand-in, because
that is where the time goes. A look that does not count, with the stand-in answering at once
(`DELAY=0`), moved them: 97 waiting, 37 in a tool, 6 in Tacit. It also ended 200 of 200.
Kills in Tacit's own code are still only 7 of 280.

**Before the counted run** the rig was tried with a few moments. Its cuts failed 6 of 8, and the
fault was the rig's: the stand-in began its script again from the top. Mended, then 28 of 28.

## What it also showed (not part of the mark)
1. **A kill usually costs one model call, even when the answer had already arrived.** The
   recording goes to disk when the *next* question is about to be asked. So an answer that came
   back, and the tool it then ran, are lost if the kill comes before that. Of 13 trials with one
   kill inside a tool, 10 asked a model call again. Nothing wrong comes of it, but with a real
   model it is minutes of work thrown away.
2. **There is no one command for "run, or carry on".** `--resume LOG` fails when there is no
   recording yet (a kill before the first question leaves none), and `--out LOG` on a recording
   that exists starts again over it (read in `Rt::keep`, not tried). The rig picks between them.
   Someone restarting by hand, or a supervisor, would have to do the same.
3. **The recording is never forced to disk** (read in `Rt::keep`: append, no sync). A kill
   cannot show this. Loss of power could.

## Then: an answer is written down the moment it arrives (2026-12-20): PASSED
Alex said go on 2026-12-20. One change, in `Rt::turn`: the recording is written again right after
the model's answer is added to it. Mark, set before: of trials with one kill inside a tool, none
asks a model call again; this bet still gives 200 of 200; every old recording still replays.

| | Before (`out`) | After (`out-saved`) | After, stand-in at once (not counted) |
|---|---|---|---|
| Moments the same | 200 of 200 | 200 of 200 | 200 of 200 |
| One kill inside a tool: calls asked again | 0 in 3, 1 in 10 | **0 in 10** | **0 in 30** |
| One kill waiting for the model: calls asked again | 0 in 13, 1 in 69 | 0 in 8, 1 in 75 | 0 in 54, 1 in 12 |

A kill while waiting for the model still costs that call, which is right: its answer never came.
Replay: the kept recordings were replayed with the build before and the build after
(`tacit replay`). Each replays exactly 2,625 of 2,800, and the 175 that do not are the same
175 on both (older format changes, known). `cargo test` 91 of 91; example tests 43 of 43.

Still open: the recording is not forced to disk (`sync`), so loss of power is not covered.
