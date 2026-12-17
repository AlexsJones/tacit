# The plan, written before any run

Written on 16 December 2026. The marks for success were set before any model had seen this task. A small check with another model came after that, to find faults in the experiment itself: 62 runs on the hand-written languages and one small swarm. It changed how checks and questions are worded and how authors send their work, and none of the marks. `report.py` applies these rules by itself. If you change one, say so in `NOTES.md`.

## The question
Can a swarm find out what nobody wrote down, keep it in a language, and can we show how it got there?

## The job
A month's books for a made-up company. Agents answer one thing: what does each customer owe? The goal states the ordinary rules, and says honestly that there are house rules it does not state. There are seven. Each month has one, two or three of them in it.

An agent who does not know them cannot be completely right, however clever it is. So a rise in right answers can only come from knowledge that the swarm found and passed on. In our earlier trials every rule was in the goal, so there was nothing for a swarm to find.

**Success is people's signed-off balances, and nothing else.** A month is right only if every balance in it is right.

## Who sees what
| | The goal and the books | The language or notes | Signed-off balances |
|---|---|---|---|
| Workers | yes | yes | never |
| Authors | yes | yes | of past months only |
| Anybody, for the exam months | | | never |

Authors now see the signed-off balances of past months. In earlier trials they were only told which balances were wrong. Nobody could find an unwritten rule without them, and a real company has last month's books too. No author, worker or swarm is ever told the names of the rules, or how many there are.

## The stages, and when to stop
**1. Ceiling.** No evolving. The template, and four versions written by hand with perfect knowledge: as Tacit, as a Tacit word alone, as plain notes, and as notes with the code in them.
- **Stop** if perfect Tacit is completely right less than 80% of the time. Then answers are being lost to something else.
- **Stop** if the template is completely right more than 20% of the time. Then the rules can be guessed.
- Perfect Tacit against perfect notes says whether the form itself matters, before any swarm is grown.

**2. Grow.** Separate swarms of three kinds, all from the same empty template: `tacit`, `trails` and `notes`. Same loop, same number of runs.

**3. Exam.** Languages are frozen first. Then new months, with customers who word things in ways no author has seen.

*Gap closed* is how far a swarm got from the template to perfect Tacit, in months completely right. *Found* means a house rule is right for at least 80% of the customers it touches, where the template was right for less than half.

| Verdict | When |
|---|---|
| **Go on** | Most of the language swarms close at least 50% of the gap, and find at least 2 rules |
| **Rethink** | Most of them close less than 20% |
| **Partly** | Anything else |

**4. Is it the language, and not only the practice?** Each language swarm against the notes swarm with the same number:
- **Better:** completely right more often (exact sign test, p < 0.05).
- **Cheaper:** not clearly worse, and at least 20% fewer tokens for each completely right month.
- If it is neither in most pairs, then notes do the job, and we have to say what else Tacit is for.

**5. Do trails help?** `trails` against `tacit`, pair by pair, by the same test.

**6. The path.** Every ancestor of each winner is run on the same months, and scored rule by rule. This shows which change taught the swarm which rule.

**7. The delta.** Each part is taken out of the best winner, and tried alone in the template.

**8. Together.** Authors start from the best winner, and may take what left a trail in the other swarms. The swarm has come together if the result beats the best swarm alone (p < 0.05).

## What is new since the last trials, said openly
- Trails are laid by each **balance** that is exactly right, and not only by whole months. Close does not count. With seven rules to find, a whole month says nothing until several are known.
- Versions are ranked by balances right, for the same reason. The exam's verdict still uses whole months.
- Authors may say which word works out the goal. The goal's question, its check and the signed-off answers stay out of their reach.
- What an author sends is kept as soon as it works, one edit at a time, and can be tried on the past months before it leaves. In a small check, real authors had found five of the seven rules and lost most of them to slips of form.
- Workers have 40 steps and not 24. The report counts those who ran out.
- Tacit itself has not changed. It is version 15, and stays so until this has a result.

## What it cannot show
One made-up job and one model. Seven rules that we chose. Whether this carries over to other work is the next question, and only worth asking after a yes here.

## Added after the first smoke run on GLM (16 December 2026)
All 14 authors of that run failed: the server never answered them. The report still said "Rethink", as if the swarms had tried and learnt nothing.
- If no author finished in at least half of the language swarms, the report says **No answer yet**. Every other mark is unchanged.
- If more than half of a generation's authors get no answer, the run stops. Starting it again asks them again.
- `doctor` runs one whole author, so this shows before the long part.
- Answers now come in pieces, and a reply may be up to 24,000 tokens long, thinking included. It was 8,000 for a worker and 12,000 for an author. This is the same for every arm.

## Added after the second smoke run on GLM and the first local run (17 December 2026)
No language swarm had been measured yet when these were made. The marks are unchanged.
- **A word's signature is written for its author** when the code and the example settle it, and the author is told. A local author found two house rules in 5 steps, and then lost them: all 35 of its sends were refused, 33 of them for a missing signature. The word is still held to its signature, and tried on awkward values, exactly as before.
- **An author carries on at the step where it was** after its server went away.
- **A run whose authors get no answer waits 10 minutes and carries on**, 24 times at most (`RETRY`, `PAUSE`). After that it stops, as before.
- **Every try that failed is in `relay.log`**, with the time of day, how much had come and how long nothing had. It goes into the feedback.
- An answer that stops coming is given up after 5 minutes (10 for its first piece), and asked for again. It was 15.
