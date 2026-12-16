# The words, round five

Only what changes. Everything not listed here stays exactly as it is on the page now. It comes from the independent review (REVIEW-5.md) and from what was built on 16 December.

Rules as before: never "harness"; "the first CIEL" only; nothing personal; nothing that says or suggests Tacit has been shown to be better.

## 1. Why do agents need a language?
The third item of the list becomes:
- **A word:** a small function an agent adds, with rules that must always hold. It is tested before it is accepted, and dropped if it ever breaks one.

## 3. How the language evolves
Step 2 becomes:
> **Agents change it.** They add a waypoint, rewrite one, or make a new word. Good versions fork, and each fork changes again.
(no change; it is here so that nobody shortens it)

Step 3 becomes:
> **The outcome decides.** Fresh agents use each version on work nobody has seen. Versions that reach the right answer more often are kept and fed. The rest wither.

Step 4 becomes:
> **One pulls ahead.** The aim is a version that reaches the goal more often than the template did. This is what we are testing now.

## 4. What that lets you do
- **Pay for thinking once.** When a word can answer a step, the step is worked out with no model. If the word fails, an agent is asked again.
- **Trust what another agent wrote.** A word carries its own rules. They are checked every time it is used, whoever wrote it.
- **Keep hold of the goal.** People write what counts as arriving. A fixed kernel holds every run to it, and no agent can change either.
(The second is new, and goes after "Pay for thinking once". The other items stay.)

## 5. What it looks like
Two short samples instead of one. First the program that is there now, under these words:
> People write the goal, `owed`. `matched` is a waypoint on the way to it. Nothing here says how to do the work.
>
> Each `requires` line is a check that the program runs. The agent has not arrived until it passes. `grafts 3 coins 5` lets the agent add up to three waypoints and five words of its own.

Then a word that an agent might add, under this line:
> And a word an agent might add. The `always` lines are its promises: the shares must add up to the whole, to the penny.

(the program in `share.tac`, beside this file. Set it as code, exactly)

## 6. Where it is heading
- **Next: a swarm, one delta.** Many agents evolve the language in different directions. A right outcome leaves a trail on the parts that were there, as ants leave one to food, and other agents can follow it. They come back with the few changes that mattered.

## 7. What it stands on
Give three of the ten more weight than the rest: **The finish cannot be moved**, **The outcome decides what stays**, **No agent can change the kernel**. The words do not change.

## Small things
- The WALKERS count and the running time in the corner go.
- The closing line of section 2 and the status label lose the crimson: it reads as a warning.
- No link to the code: it is private.
