# The words, round four

From Alex: "We want to introduce the language conceptually. Why do agents need one? Why is this better than Python and 10,000 agents? What does this logistically allow us to do? Where is it heading for the future?"

So this page introduces an idea. It is not a lab report. **This file replaces every word now on the page.** Use these words exactly. Sections 4 to 7 of the old page go: no CIEL table, no experiment numbers, no "Where it has failed us".

Rules: never "harness"; "the first CIEL" only; nothing personal; nothing that says it has been proven better. The status line in section 6 stays, because it is what keeps the page honest.

---
## Opening
# A living language for AI agents
Agents use Tacit to work towards a goal, and change the language as they learn. What helps stays. What does not is dropped.

Tacit is the first CIEL: a collective intelligence evolution language. The models stay as they are. The language is what evolves.

*People set the goals. Agents find the way, and the language remembers it.*

---
## 1. Why do agents need a language?
**Because what an agent learns disappears when it finishes.**

An agent can work for hours, find a good way through a problem, and leave behind an answer and a long transcript. The next agent starts again from nothing.

People solved this long ago. We put what we learn into words, and the next person starts with them. Agents have no place like that of their own. They borrow ours: prose, which is easy to misread, and code, which was made for telling a machine every step.

Tacit gives them one. It has words for the things agents deal with:
- **A goal:** what people want, and what counts as reaching it.
- **A waypoint:** a place worth reaching on the way. The agent chooses how to get there.
- **A word:** something an agent worked out once and never has to work out again.
- **A reason:** what each answer rests on.

*Figure: one strand reaches food and fades, and the next starts from nothing. Then the same again, but this time the path stays, and the next one runs along it.*

---
## 2. Why not Python and 10,000 agents?
**Because 10,000 agents give you 10,000 attempts. They do not give you one thing learned.**

Python is excellent, and Tacit uses it. But a Python script says *how* to do something. It does not say what the goal was, which parts were a model's judgement, or why one script did better than another.

| 10,000 agents with Python | 10,000 agents with Tacit |
|---|---|
| 10,000 scripts, each with its own shape | 10,000 versions of one language |
| You can keep the best answer | You can keep what made it the best |
| Two scripts are hard to compare | Two versions differ by a short, exact list |
| A good idea stays in the script that had it | A good part can be moved into another version |
| The next 10,000 start from nothing | The next 10,000 start from what worked |

More agents buy more tries. A shared language is what lets the tries add up.

*Figure, the strongest picture on the page after the opening: two dishes with the same number of strands. On the left each grows alone, and dries up alone. On the right they share one body: where one finds food, the whole network thickens towards it.*

---
## 3. How the language evolves
1. **A template.** Every agent starts from the same small language: waypoints on the way to a goal that people set.
2. **Agents change it.** They add a waypoint, rewrite one, or make a new word. Good versions fork, and each fork changes again.
3. **The outcome decides.** Fresh agents use each version on work nobody has seen. Versions that reach the right answer more often are fed. The rest wither.
4. **One arrives.** After many generations, one version reaches the goal more often than the template did.
5. **The delta.** Compare it with the template. Take each difference away, and see whether the outcome suffers. What is left shows how it got there, and the next swarm starts with it.

---
## 4. What that lets you do
- **Send many ways at once.** Fork a run at any step, and let each copy try something different.
- **Bring them back together.** Take a part that worked in one version, and put it into another.
- **Stop and hand over.** A run can stop halfway, and carry on later from the same place.
- **Change the model, keep the knowledge.** What was learned is in the language, not in the model.
- **Pay for thinking once.** When a step is settled, it becomes plain code, and needs no model.
- **See how it was done.** Any run can be replayed exactly, with no model.
- **Keep hold of the goal.** A fixed kernel decides what counts as arriving. No agent can change it.

---
## 5. What it looks like
A goal, and one waypoint on the way to it. Nothing here says how to do the work. The last numbers say how far the agent may change it: up to three waypoints and five words of its own.

(the program in `sample.tac`, beside this file. Set it as code, exactly)

---
## 6. Where it is heading
- **Now: one agent, one language.** Agents write Tacit, run it, add words to it and replay it.
- **Next: a swarm, one delta.** Many agents evolve the language in different directions. They come back with the few changes that mattered.
- **Then: languages that specialise.** Accounting, chemistry and network repair each grow their own words, because the work needed them.
- **In the end: a language that assembles itself.** Written by agents, for agents. One writes its own program for a goal that takes months, and changes it on the way. People read the difference, and not a thousand transcripts.

*Status line, in the small label style:* Tacit is a working prototype. The first swarm experiment is under way, and everything from "Next" on is where we are going, and not where we are.

---
## 7. What it stands on
One line above: **If one of these goes, the rest cannot be trusted.** Then names only, small and quiet, with no explanations:
Everything uncertain is recorded · Every belief remembers what it rests on · The program decides what counts, never the model · The finish cannot be moved · Checks are attacked, not trusted · No agent can change the kernel · The language grows in small parts · The outcome decides what stays · Every change is exact · Explanations are tested, never just told

---
## Foot
**Tacit.** The first CIEL.
