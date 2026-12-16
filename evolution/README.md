# Evolving Tacit on a large model server

**The question.** If agents may change the language they work in, do they reach the right outcome more often? And can we show which changes got them there?

```
BASE_URL=http://HOST:PORT/v1 MODEL=glm-5.3 ./evolution/run.sh                        # check everything first
BASE_URL=http://HOST:PORT/v1 MODEL=glm-5.3 SIZE=full WORKERS=256 ./evolution/run.sh  # the real run
```
It needs Rust, Python 3.11, curl and bubblewrap on Linux. The server must speak the OpenAI chat API, with tool calls. `run.sh` lists every setting. Stop it whenever you like: the same command carries on where it was.

## How it works
1. **Baseline template.** One waypoint, the goal, and no words. People own the goal, its check and the right answers. No agent can change them, and none is shown the answers.
2. **Agents change the language.** An author sees how fresh agents did with a version, and which balances were wrong. It can try code, and is told how many balances that code got right, but never the answers. Then it adds, changes or removes waypoints and words, with a reason for each. A word is a Python function. Each new one is run on an example, and agents are shown what it really gave back. It has 20 steps (`AUTHOR=20`), and the last 5 are only for sending. If some of its edits still do not work, the ones that do are kept.
3. **Good versions fork.** The better a version did, the more authors start from it.
   - **Words have signatures,** such as `share(amount: Money, among: Count) -> List<Money>`, and rules that must always be true, such as `sum(result) == amount`. Each word is tried on hundreds of awkward values before it is accepted, with no model. If it breaks its own promise, the author is shown the smallest case.
   - **A word can answer a waypoint.** Then that step is worked out and not asked. Agents are only asked if the word fails.
4. **The outcome decides.** Fresh agents use every version on new books. Right means every balance matches. The worse half drops out after each round.
5. **The delta.** Each thing the winner has that the baseline does not is taken out, and is also tried alone in the baseline. That shows which changes mattered.
6. **The next swarm.** Two new swarms get harder books. One starts from the baseline, and one from the parts shown to matter. This is the test of whether the delta makes a swarm more efficient.

## Three kinds of swarm
- **`tacit`** changes the language. Each author sees only what its own ancestors' changes did.
- **`trails`** does the same, and also sees trails, like ants' pheromones. When agents are completely right, every part of the language they had gets a trail: how much more often agents were right with it than without it, on the same books, over every branch. Near misses lay nothing, and neither does reaching a waypoint. A trail halves each generation unless new runs confirm it. Authors may `take` a part from another branch exactly as it is. One author in four never sees trails, so the swarm does not settle too soon.
- **`notes`** may only write advice. It is the control.

A trail is a clue and not a proof, because a useless part can ride along with a good one. Taking a part out is still what shows that it mattered. Use `ARMS=tacit,notes` to leave a swarm out.

## What would count
| Question | Yes, if |
|---|---|
| Does the evolved language help? | Clearly better than the baseline on the exam (exact sign test, p < 0.05), in most of the swarms |
| Do trails help? | `trails` clearly beats `tacit`: the same loop and the same number of runs, where authors can also see what worked in other branches |
| Is it the language, and not only the practice? | Clearly better than **notes**: the same loop and the same number of runs, where authors may only write advice |
| Do we know why? | At least one named part matters when removed or added alone |
| Is the next swarm better for it? | The warm start clearly beats the cold one on harder books |

"No" to any of these is a result too. Please send it back as it is.

## What the compute buys
- **Certainty.** With 8 tries a version, 40% and 60% look the same. With 400 they do not.
- **Repeats.** `full` grows four separate swarms of each kind, so one lucky family cannot carry the result.
- **A fair control.** A third of the growing budget goes to notes.
- **It does not buy independence.** In earlier runs, more workers of one model agreed on more wrong answers. So agreement is not used here to judge anything.

## Sizes
| SIZE | Runs, roughly | For |
|---|---|---|
| `smoke` | 100 | Finding out what is broken. The numbers mean nothing |
| `small` | 4,000 | A first look: one swarm of each kind |
| `medium` | 22,000 | Two of each |
| `full` | 91,000 | Four of each, and narrow ranges |

After `calibrate`, the `plan` stage works out the runs and tokens for your model. Use `ONLY=plan` to see it again. A run can take up to 24 steps, and each step sends the whole conversation again, so **turn on prefix caching**: most of the tokens are repeats.

## If the model is much better, or worse, than ours
`calibrate` looks for books where the baseline is right about 45% of the time. If even the hardest are too easy, set `STEPS` lower. A strong model needs hard work, or nothing can be seen to help.

## Sending it back
The last stage writes `evolution/out-SIZE/feedback/`:
- `REPORT.md`: the answers, with ranges
- `NOTES.md`: fill this in
- `languages/`: the baseline, the winners, and the core. `lineage/`: every edit on the way, with its reason
- `recordings/`: a few runs of each kind, which replay with no model
- `numbers/`: everything in the report, as data

The same folder is packed as `feedback.tar.gz`. The server's address, the key and the machine's name are taken out first. Look through it before you send it.

## For an agent running this
Run `smoke` first and fix what fails. Do not change the goal, its check, the books or the pass marks, and do not edit a frozen language. If you must change the code to make it run, say what and why in `NOTES.md`. Report every attempt, including failed ones.
