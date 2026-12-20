# The words: Tacit as a code harness (round 1, 2026-12-20)

Replaces every earlier COPY file. Alex de-scoped Tacit on 18 December from a language that swarms evolve to **a code harness**: goals written as structures in the code, runs that survive a restart, and parts that can be tested alone.

Rules for these words:
- "Harness" is now the right word. "CIEL", "the first CIEL", "living language", "swarm", "evolve" and "10,000 agents" are gone.
- Never say or suggest that Tacit has been shown to be better than another harness. Nobody has measured that.
- Every limit stays in, as visible as the claim it limits. The honest parts deserve as much care as the rest.
- Nothing personal, no names, no link to the code (it is private).
- The code samples are in `samples/`. Set them exactly as they are in those files, read at build time. Questions put to the agent (strings in a `waypoint`) are speech, not machine text.

## Page title
Tacit: goals as code for AI agents

## Opening
**Tacit**

**Goals as code for AI agents.**

People write the goal, and what counts as reaching it. An agent finds the way. Tacit holds the agent to the goal, records every step, and carries on after a crash.

*A working prototype.*

## 1. Why should a harness be code?
**Because today the goal lives in a prompt, and only the model reads it.**

Most agent harnesses are a loop around a model. The goal is a paragraph of text. Whether it was reached is the model's word. If the process dies, the work dies with it. And nothing can be tested without calling the model.

Tacit makes each of those a part of the program:
- **A goal:** what people want, the checks they accept, and how much it may cost. Agents cannot change it.
- **A waypoint:** a place on the way. The agent chooses how to get there.
- **A tool:** something the agent may do, and what it is allowed to change.
- **A recording:** every answer and every change, written down as the run goes.

Answer line: *The program decides when the work is done. Never the model.*

## 2. A goal is a structure
(sample: `samples/goal.tac`)

`diagnosed` is the goal, and people wrote it. It says what they get back, the four checks they accept, and the limits of the run.

`diagnose` is the way. Each waypoint is only a question. The agent chooses what to read, and in what order.

A wrong answer is refused the moment it can be checked. An agent can make its way stricter, never easier.

Answer line: *The finish cannot be moved.*

## 3. Stop anywhere, carry on
**A run can be killed at any moment and carried on, with nothing lost.**

The recording is the state. Carrying on means replaying it with no model, putting the files back as they were, and picking up where it stopped. Each answer is written down the moment it arrives.

**What we tested.** Four programs were stopped at 200 random moments: 140 kills of the whole process, some inside a tool and some while carrying on from an earlier kill, and 60 recordings cut off in the middle of a write. All 200 ended with the same recording and the same files as a run that nobody stopped.

**Not tested yet:** loss of power, tools that reach outside the workspace, and a program that was changed between the stop and the restart.

Answer line: *Long work is as reliable as its recording, not its machine.*

## 4. Test every part, without a model
(sample: `samples/test.tac`)

- **A goal alone.** Give it a state of the world and some answers. It says reached or refused, with no model and no agent.
- **A whole run, scripted.** Every reply the model would give is written in the test.
- **Checks are attacked.** `tacit audit` deletes each check in turn and asks whether any test notices. `tacit break` looks for wrong answers that get through.
- **Any run replays exactly,** with no model, years later.

Answer line: *If a part can only be tested with a model, it is only tested by luck.*

## 5. Nothing changes the world without saying so
(sample: `samples/tools.tac`)

Each tool says beforehand what it may change, and runs in a sandbox that holds it to that. A tool that needs approval waits for a person. This is also what makes carrying on safe: the workspace can be put back exactly.

**Today a tool can change only files in its workspace.** Reaching outside is where restarting gets hard, and it is next.

## 6. Where it is heading
- **Now: one agent, one goal.** Goals are structures with checks and limits, tested alone. A run survives a kill.
- **Next: time and waiting.** A run that waits for a person or a date, and still carries on after a restart. Time is recorded like any other uncertain thing.
- **Then: tools that reach outside.** Each says what it is about to do before doing it, so a restart never does it twice.
- **Later: goals that rest on goals.** Long work split into goals that people own, each with its own checks and limits.

Status line: *Tacit is a working prototype. "Now" is built, and tested on small programs. Everything from "Next" on is where it is going, not where it is.*

## 7. What it stands on
**If one of these goes, the rest cannot be trusted.**

1. **The program decides arrival, never the model.**
2. **A goal is a structure that people own. The finish cannot be moved.**
3. **Everything uncertain is recorded, and the recording is the state.**
4. **A run can stop anywhere and carry on.**
5. Every answer remembers what it rests on.
6. Nothing changes the world without saying so beforehand.
7. Every part can be tested alone, with no model.
8. Checks are attacked from both sides: wrong answers that pass, right ones that are refused.
9. Limits are part of the goal, and running out is an outcome.
10. No agent can change the kernel.

The first four carry the most weight and should look it.

## Footer
Tacit · 2026 · a working prototype
