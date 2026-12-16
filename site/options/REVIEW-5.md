# Review 5: the live Tacit page

Read cold at 1440x900 and 390x844, in software rendering. The live site is identical to `live/index.html`.

## 1. What a newcomer takes from it

**After the first screen:** "A language that AI agents rewrite as they work, so later agents inherit what earlier ones learned." Clear. `17 714 WALKERS T 00:05` looks like data I'm meant to understand and can't.

**After section 2:** "Instead of 10,000 one-off scripts, agents share one language, and good parts can move between versions." The question-then-answer pattern works. I still couldn't say what running a program *does*.

**At the end:** "An evolutionary system for a small agent language, with replay and a fixed goal."

**Rereads and doubts:**
- "A word": is it a phrase, a function, a note?
- "One arrives. After many generations, one version reaches the goal more often than the template did." I read this as a result and believed it. That is the problem (see 2).
- The code: `grafts 3 coins 5` doesn't match the prose, `requires printed(...)` is opaque, and "one waypoint" sits above two `waypoint` lines.

**One sentence to a colleague:** "It's a small language where people write the goal and checkpoints, agents work out the steps, and the useful bits they invent are kept as new words for the next agents."
That is close to the truth.

## 2. Words

| Quote | Problem | Replace with |
|---|---|---|
| §3 step 4: "**One arrives.** After many generations, one version reaches the goal more often than the template did." | States an unshown result as fact, outside the status line's cover. | "**One pulls ahead.** A version that reaches the goal more often than the template is kept. Swarms are being tested on exactly this." |
| §1: "A word: something an agent worked out once and never has to work out again." | Out of date and vague. | "A word: a small function an agent adds, with rules that must always hold. It is tested before it is accepted, and removed if it ever breaks one." |
| §4: "Pay for thinking once. When a step is settled, it becomes plain code, and needs no model." | Leaves out the fallback. | "Pay for thinking once. When a word can answer a step, it is worked out with no model. If the word fails, an agent is asked again." |
| §4: "A fixed kernel decides what counts as arriving." | People decide what counts; the kernel only enforces it. | "People write what counts as arriving. The kernel holds every run to it, and no agent can change either." |
| §5: "A goal, and one waypoint on the way to it." / "The reach line says…" | Doesn't match the code. The checks are never explained. | "A goal (`owed`) and one waypoint before it (`matched`). Each `requires` line is a check the program runs: the agent has not arrived until it passes. `grafts 3 coins 5` lets it add up to three waypoints and five words." |
| §6 "Next" | Room for trails, under the status line. | "…in different directions, follow each other's trails to parts that worked, and come back with the few changes that mattered." |

**Where the new facts belong.** Word rules: one line each in §1 and §4. An optional second snippet in §5, `share(...) -> List<Money>` with `always "sum(result) == amount"` (as in LANGUAGE.md), would be the most persuasive thing on the page. Trails: §6 only. Keep them out of §3, where they would be unproven and would weigh down the best section. Leave out "the delta shows which steps went from asked to worked out": it is true but too fine-grained.

**Leave it:** the hero, §1's argument, the §2 table, the status line. I found no breach of the harness, CIEL, personal or failure rules.

## 3. Design: five changes, in order

1. **Fill or cut the dead space.** *Seen:* on desktop, §2, §4 and §6 use the right half and leave the left empty. Several gaps between sections are a full screen of blank wash. On the phone, §3 has half-screen gaps between steps. *Inferred:* the empty side is meant for the background culture, which didn't grow there in my render. Better: halve the bands, and put the §2 dishes in the empty column.
2. **Make the §1 figure work without its labels.** *Seen:* the "fades" and "stays" strips look almost the same, and on the phone "stays" was the paler one. Better: "stays" visibly thickens with each pass, and "fades" vanishes and restarts somewhere else.
3. **The phone opening.** *Seen:* the culture is pushed into a corner, and the spore label floats above the headline, attached to nothing. The first screen loses the 3D culture. Better: put the culture under the hero, with the spore beside it.
4. **Annotate the code and wrap it on the phone.** *Seen:* lines are clipped on the phone with no cue that they scroll. Better: wrap them, plus the explanation in section 2.
5. **The ending.** *Seen:* §7 is ten equal grey lines, then a lone centred footer. There is no link anywhere: no repo, no LANGUAGE.md. Better: bold the three lines a newcomer needs (the finish cannot be moved, the outcome decides, no agent changes the kernel), and add one way onward if Alex wants one.

**Must not be lost:** the glossy blue 3D culture (the hero and §3 are beautiful); the purple one-line answers; the §2 table, stacked well on the phone; the sticky §3 culture; the plain short sentences; the status line.

## 4. Small faults

- Drop `WALKERS`/`T 00:05` rather than explain them.
- §3, §4 and §6 lack the purple answer line.
- The crimson used for the §2 closing line and the status tag is a third accent and reads as a warning. Use purple or ink.
- The footer is centred; everything else is left-aligned.
- On the phone, scrolled quickly, both §2 dishes looked identical. Their still frame should show the end state.
- §3's "fed" and "withered" labels never appeared in any of my captures. They may show too briefly for a reader who scrolls.
