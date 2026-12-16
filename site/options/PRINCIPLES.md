# Ten load-bearing principles
Replaces the twelve in COPY.md once a design is chosen.

A principle is load-bearing if taking it away breaks the others. Each one says what goes wrong without it, and how far it holds in the prototype today.

## Why a result can be believed
1. **Everything uncertain is recorded.** The model and the outside world are recorded, and the program's own code has to give the same answer every time. *Without it, nothing can be replayed.* Holds in the prototype
2. **Every belief remembers what it rests on.** If a value changes or a word is dropped, everything built on it is worked out again. *Without it, agents act on facts that have quietly changed.* Holds in the prototype
3. **The program decides what counts, never the model.** An answer is a proposal until its checks pass, and nothing built on a refused answer is kept. *Without it, the model marks its own work.* Holds in the prototype
4. **The finish cannot be moved.** People own the goal. A program can add new means, but it cannot see the expected answers, change the goal or weaken a check. *Without it, the easiest improvement is to cheat.* Holds, with known gaps
5. **Checks are attacked, not trusted.** A breaker tries wrong answers and counts the ones that get through. *Without it, evolution learns to satisfy weak checks.* Measured on one task
6. **No agent can change the kernel.** Recording, arrival, permissions and the goal are fixed. Agents may suggest changes, and people decide. *Without it, no result can be trusted or compared.* Holds in the prototype

## Why the evolution can be believed
7. **The language grows in small parts, each checked by itself.** Bigger words are built from smaller ones. *Without it, nothing complex can be checked or compared.* New. Being tested
8. **Agreement counts only as far as it is independent.** Two answers from the same description can share the same mistake. *Without it, a swarm elects its shared mistake.* New. Seen in three small tests
9. **Every change is exact, and has to earn its place.** Changes can be listed, undone and compared, and are kept only if they help. *Without it, self-modification is just drift.* Measured on one task
10. **Explanations are tested, never just told.** Replay it, remove it, give it to fresh workers. *Without it, we believe whichever story sounds best.* Works on one example. Not yet tested on a swarm
