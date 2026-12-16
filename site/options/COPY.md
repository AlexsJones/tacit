# Copy. Use it exactly.

## Opening
**A living language for AI agents**
Tacit is the first CIEL: a collective intelligence evolution language. A swarm of agents works towards one goal, and each agent changes the language itself as it goes. The models stay as they are. Comparing what the language became with where it started shows the path to the outcome, and that path can be tested.
People set the goals and read the outcomes. Agents write, run and change the rest.
**Today:** an early prototype. Every run is recorded and can be replayed exactly, and a run can be taken back to one turn and sent a different way. A running program can add its own words, and two versions of the language can be compared exactly. The first swarm has not been run yet.

## The swarm  (label: Vision. Not tested yet)
**One source, many channels**
- **One source.** A swarm of identical workers starts from the same Tacit and one hard goal.
- **Many channels.** Each worker grows the language its own way, adding new words of its own. Some never arrive.
- **The sea.** A worker reaches the goal, checked by the kernel that no worker can change.
- **The delta.** Trace its path back to the source, and compare its Tacit with the original. The difference is a small, exact account of how it got there.
Today, a thousand agents chasing one goal leave a thousand transcripts. Here each would leave a short difference between two versions of a language, which people can read and test.
**A provable path means three tests, not a mathematical proof.**
- **Replayed:** every step runs again from the recording with the same result.
- **Removed:** take a change away and see whether the outcome survives.
- **Transplanted:** give the changes to fresh workers and see whether they do better.
Without the last two, the winner may simply have been lucky.

## What makes a language a CIEL
1. **Agents can change the language itself.** Partly built. One program improves its own checks, questions and code between runs, and keeps a change only if it helps on cases set aside for judging. A running program can also add a word: a small tool it writes, kept only while a second version, written without seeing the first, gives the same answers. Words can be built from other words.
2. **A fixed kernel records everything and decides what counts.** Built. No agent can change it.
3. **Two evolved versions can be compared exactly.** Built. It lists every word that was added, changed or removed.
4. **The difference can be tested, by removing parts and by giving it to fresh workers.** Partly built. A word can be taken out, along with everything built on it. Only one word has been passed to fresh workers so far, and it failed on most of the data they used it on.

## How one program works
A Tacit program does not say how to solve a problem. It sets out waypoints: values to read, tools to use, checks to pass and a goal to reach. A model finds its own way between them, and the program decides arrival. The model's word is never enough.
This one finds the component that failed first in a set of logs, then the team that owns it. It says what must be true at each step and nothing about how to look. (Code: `../../src/decree.tacit`. Show it exactly.)
- `context` names the data. The model is told each value exists, and reads it only when it needs to.
- `reach owner within 12` lets the model move freely until `owner` is reached, with at most twelve calls to the model.
- `waypoint fault: Text` asks for an answer. The model claims one, and it is kept only if every check after `requires` is true.
- `after fault` keeps the second question closed until the first is settled, so nothing is built on a refused answer.

## Twelve load-bearing principles
A principle is load-bearing if taking it away breaks the others. Each one says what goes wrong without it, and how far it holds in the prototype today.
(Text: the twelve items in `../../src/template.html`, under "Twelve load-bearing principles". Use all twelve in full: title, text, "Without it" line and status. Leave out their symbols.)

## Measured
**Left to improve itself, a weak program got all 60 answers right**
One experiment, set up in advance. A deliberately weak program improved itself, with nobody editing it. It was then frozen, and only after that were 20 new incidents generated. For each one it had to name three things from logs, deploy lists and config: the component that failed first, the deploy that caused it and the team that owns it. A small model running locally did the work.
| | Right | Wrong, and accepted | Refused, no answer given |
|---|---|---|---|
| The weak starting program | 7 | 26 | 27 |
| Written carefully by hand | 54 | 3 | 3 |
| After it evolved itself | 60 | 0 | 0 |
- **57 of 60** answers came from plain code the program had settled into, with no model. The other three went to the model, which chose correctly.
- **0.15** calls to the model per run, against 3.5 for the program written by hand.
- **Hundreds** of recorded runs replay exactly, with no model, and give the same result.
- **6 of 6** deliberately bad edits were dropped by the gate that decides which changes to keep.

**Two advanced models wrote Tacit cold**
Each read a one-page definition, never having seen Tacit, and wrote programs for three problems. All six programs compiled first time, and each model's programs got all 24 new cases right. That is one set of programs from each model, on three fairly easy problems.
In the same test, with a strong model choosing the way, our own waypoint programs got 19 of 24 and our goal-only versions got 21 of 24. Waypoints have not been shown to help yet.
Asked whether it would choose to work in Tacit, both models said no. One put it plainly: the checks were so thin that every real guarantee ended up as escaped code inside a string. Checks can now call tools, and code can be written out in full.

## What has not been measured
- **Self-improvement beyond one kind of task.** The 60 of 60 result is one synthetic, regular task, on one small local model. Real logs will not be so kind.
- **A strong rival.** The program written by hand was ours, with the weaker checks of an early version.
- **Speed.** We counted model calls and tokens, not time.
- **Whether waypoints help.** Not shown yet, as above.
- **Swarms.** The first one has not been run yet. One early warning: a word that was right on the data it was made for was wrong on 7 of 8 other sets. Its two versions agreed every time, because both came from the same description.
It also fails where it should not. Given an incident with two teams listed as owner, it picked one, when it should have said the data disagrees.

## Footer
Tacit. The first CIEL, as an early research prototype.
