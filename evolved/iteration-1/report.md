# What the program learned

It started as `bench/weak.tac` and changed itself 12 times. Nobody edited it.

## Final test: 20 new incidents, made after the program was frozen

| Program | Right | Wrong but committed | Refused | Model calls per run | Tokens per run |
|---|---|---|---|---|---|
| generation-0 | 7 | 26 | 27 | 11.85 | 31,782 |
| handwritten | 54 | 3 | 3 | 3.5 | 7,989 |
| evolved | 60 | 0 | 0 | 0.15 | 127 |

## Generation by generation, on the 10 incidents used to confirm edits

| Generation | Edits kept | Right | Wrong | Refused | Model calls per run | Tokens per run |
|---|---|---|---|---|---|---|
| 0 | 0 | 0 | 16 | 14 | 11.4 | 32,839 |
| 1 | 3 | 0 | 0 | 30 | 19 | 97,109 |
| 2 | 3 | 0 | 0 | 30 | 20.4 | 142,337 |
| 3 | 3 | 27 | 0 | 3 | 3.2 | 3,196 |
| 4 | 3 | 30 | 0 | 0 | 0.1 | 84.6 |

## Every change, why, and what it was worth

Predicted on 6 incidents, then measured on 10 others. Wrong words and tokens are per incident.

| # | Question | Change | Why | Predicted | Measured, before → after |
|---|---|---|---|---|---|
| 1 | deploy | require `mentions(last(grep(i.deploys, component)), deploy)` | 278 wrong words pass its checks; 4 of 6 wrong, 2 of 6 refused | 7 wrong words pass | wrong words 280 → 7, tokens 32,839 → 32,145 |
| 2 | component | also require `mentions(first(grep(i.logs, "ERROR")), component)` | 136 wrong words pass its checks; 3 of 6 wrong, 3 of 6 refused | 2 wrong words pass | wrong words 136 → 1.5, wrong 16 → 0, tokens 32,145 → 112,302 |
| 3 | owner | also require `mentions(grep(i.config, "{component}.owner"), owner)` | 136 wrong words pass its checks; 6 of 6 refused | 2.5 wrong words pass | wrong words 136 → 2.7, tokens 112,302 → 97,109 |
| 4 | deploy | also require `like(deploy, "d-#")` | 7 wrong words pass its checks; 6 of 6 refused | 0 wrong words pass | wrong words 7 → 0, tokens 97,109 → 151,684 |
| 5 | owner | also require `like(owner, "team-*")` | 2.5 wrong words pass its checks; 1 of 6 right, 5 of 6 refused | 0 wrong words pass | wrong words 2.7 → 0, tokens 151,684 → 66,722 |
| 6 | component | also require `mentions(grep(i.config, "team"), component)` | 2 wrong words pass its checks; 2 of 6 right, 4 of 6 refused | 0 wrong words pass | wrong words 1.5 → 0.1, tokens 66,722 → 142,337 |
| 7 | deploy | put the text its checks point to in the question | 6 of 6 refused, 12 model calls | 28% right, 15.2 calls | right 0 → 0, tokens 142,337 → 115,602 |
| 8 | component | put the text its checks point to in the question | 2 of 6 right, 4 of 6 refused, 76 model calls | 72% right, 5.2 calls | right 0 → 18, tokens 115,602 → 5,266 |
| 9 | owner | put the text its checks point to in the question | 1 of 6 right, 5 of 6 refused, 16 model calls | 100% right, 3.5 calls | right 18 → 27, tokens 5,266 → 3,196 |
| 10 | component | answer with code, ask only if that fails | only the right answer passes, 6 of 6; 9 model calls | 100% right, 2 calls | right 27 → 28, tokens 3,196 → 2,477 |
| 11 | deploy | answer with code, ask only if that fails | only the right answer passes, 6 of 6; 6 model calls | 100% right, 1 calls | right 28 → 30, tokens 2,477 → 1,090 |
| 12 | owner | answer with code, ask only if that fails | only the right answer passes, 6 of 6; 6 model calls | 100% right, 0 calls | right 30 → 30, tokens 1,090 → 84.6 |

Every edit it tried was kept, so this run does not show whether bad edits get dropped.

## How it answers now

Code looks for **component** in `first(grep(i.logs, "ERROR"))`, **deploy** in `last(grep(i.deploys, component))`, **owner** in `grep(i.config, "{component}.owner")`. Unless exactly one word there passes every check, it asks the model.

## Check it yourself

The program is `runs/evo-1/current.tac`. `tacit replay runs/evo-1/runs/*.jsonl` replays every recording with no model. `tacit undo runs/evo-1` takes back the last change.
