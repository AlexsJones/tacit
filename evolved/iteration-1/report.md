# What the program learned

It started as `bench/weak.tac` and changed itself 12 times. Nobody edited it.

## Generation by generation

On the 10 incidents used to confirm edits:

| Generation | Edits kept | Right | Wrong | Refused | Model calls per run | Tokens per run |
|---|---|---|---|---|---|---|
| 0 | 0 | 0 | 16 | 14 | 11.4 | 32,839 |
| 1 | 3 | 0 | 0 | 30 | 19 | 97,109 |
| 2 | 3 | 0 | 0 | 30 | 20.4 | 142,337 |
| 3 | 3 | 27 | 0 | 3 | 3.2 | 3,196 |
| 4 | 3 | 30 | 0 | 0 | 0.1 | 84.6 |
| 5 | 0 | 30 | 0 | 0 | 0.1 | 84.6 |

## Every change, why, and what it was worth

Predicted on 6 incidents, then measured on 10 others.

| # | Question | Change | Why | Predicted | Measured | Worth |
|---|---|---|---|---|---|---|
| 1 | deploy | require `mentions(last(grep(i.deploys, component)), deploy)` | in 6 recorded runs `deploy` was right 0 times, wrong 4 and refused 2, using 18 model calls; 278 wrong answers per incident pass its checks | 7.0 per incident | 7.0 per incident | wrong words that pass 280 → 7 per incident, model calls 11.4 → 12.3, tokens 32,839 → 32,145 |
| 2 | component | also require `mentions(first(grep(i.logs, "ERROR")), component)` | in 6 recorded runs `component` was right 0 times, wrong 3 and refused 3, using 60 model calls; 136.2 wrong answers per incident pass its checks | 2.0 per incident | 1.5 per incident | wrong words that pass 136 → 1.5 per incident, wrong 16 → 0, model calls 12.3 → 19, tokens 32,145 → 112,302 |
| 3 | owner | also require `mentions(grep(i.config, "{component}.owner"), owner)` | in 6 recorded runs `owner` was right 0 times, wrong 0 and refused 6, using 8 model calls; 136.2 wrong answers per incident pass its checks | 2.5 per incident | 2.7 per incident | wrong words that pass 136 → 2.7 per incident, tokens 112,302 → 97,109 |
| 4 | deploy | also require `like(deploy, "d-#")` | in 6 recorded runs `deploy` was right 0 times, wrong 0 and refused 6, using 15 model calls; 7 wrong answers per incident pass its checks | 0.0 per incident | 0.0 per incident | wrong words that pass 7 → 0 per incident, model calls 19 → 23.2, tokens 97,109 → 151,684 |
| 5 | owner | also require `like(owner, "team-*")` | in 6 recorded runs `owner` was right 1 times, wrong 0 and refused 5, using 5 model calls; 2.5 wrong answers per incident pass its checks | 0.0 per incident | 0.0 per incident | wrong words that pass 2.7 → 0 per incident, model calls 23.2 → 17, tokens 151,684 → 66,722 |
| 6 | component | also require `mentions(grep(i.config, "team"), component)` | in 6 recorded runs `component` was right 2 times, wrong 0 and refused 4, using 75 model calls; 2 wrong answers per incident pass its checks | 0.0 per incident | 0.1 per incident | wrong words that pass 1.5 → 0.1 per incident, model calls 17 → 20.4, tokens 66,722 → 142,337 |
| 7 | deploy | put the text its checks point at into the question | in 6 recorded runs `deploy` was right 0 times, wrong 0 and refused 6, using 12 model calls | 28% right, 0 wrong, 15.2 calls per run | 0% right, 0 wrong, 19.0 calls per run | model calls 20.4 → 19, tokens 142,337 → 115,602 |
| 8 | component | put the text its checks point at into the question | in 6 recorded runs `component` was right 2 times, wrong 0 and refused 4, using 76 model calls | 72% right, 0 wrong, 5.2 calls per run | 60% right, 0 wrong, 5.0 calls per run | right 0 → 18, model calls 19 → 5, tokens 115,602 → 5,266 |
| 9 | owner | put the text its checks point at into the question | in 6 recorded runs `owner` was right 1 times, wrong 0 and refused 5, using 16 model calls | 100% right, 0 wrong, 3.5 calls per run | 90% right, 0 wrong, 3.2 calls per run | right 18 → 27, model calls 5 → 3.2, tokens 5,266 → 3,196 |
| 10 | component | answer with code, and ask only if the code does not find exactly one answer | in 6 of 6 incidents only the right answer passes the checks; in 6 recorded runs `component` was right 6 times, wrong 0 and refused 0, using 9 model calls | 100% right, 0 wrong, 2.0 calls per run | 93% right, 0 wrong, 2.5 calls per run | right 27 → 28, model calls 3.2 → 2.5, tokens 3,196 → 2,477 |
| 11 | deploy | answer with code, and ask only if the code does not find exactly one answer | in 6 of 6 incidents only the right answer passes the checks; in 6 recorded runs `deploy` was right 6 times, wrong 0 and refused 0, using 6 model calls | 100% right, 0 wrong, 1.0 calls per run | 100% right, 0 wrong, 1.2 calls per run | right 28 → 30, model calls 2.5 → 1.2, tokens 2,477 → 1,090 |
| 12 | owner | answer with code, and ask only if the code does not find exactly one answer | in 6 of 6 incidents only the right answer passes the checks; in 6 recorded runs `owner` was right 6 times, wrong 0 and refused 0, using 6 model calls | 100% right, 0 wrong, 0.0 calls per run | 100% right, 0 wrong, 0.1 calls per run | model calls 1.2 → 0.1, tokens 1,090 → 84.6 |

Every edit it tried was kept, so this run says nothing about whether bad edits get dropped.

## How it answers now

- **component:** code tries each of `words(first(grep(i.logs, "ERROR")))`. If exactly one passes every check, that is the answer. Otherwise it asks the model. Checks: `contains(i.config, component)`, `mentions(first(grep(i.logs, "ERROR")), component)`, `mentions(grep(i.config, "team"), component)`
- **deploy:** code tries each of `words(last(grep(i.deploys, component)))`. If exactly one passes every check, that is the answer. Otherwise it asks the model. Checks: `mentions(last(grep(i.deploys, component)), deploy)`, `like(deploy, "d-#")`
- **owner:** code tries each of `words(grep(i.config, "{component}.owner"))`. If exactly one passes every check, that is the answer. Otherwise it asks the model. Checks: `contains(i.config, owner)`, `mentions(grep(i.config, "{component}.owner"), owner)`, `like(owner, "team-*")`

## Check it yourself

- The program: `runs/evo-1/current.tac`
- Replay every recording with no model: `tacit replay runs/evo-1/runs/*.jsonl`
- Take back the last change: `tacit undo runs/evo-1`
