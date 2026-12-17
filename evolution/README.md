> **On hold.** The test to run now is in [`bets/06-race/`](../bets/06-race/README.md).

# Can a swarm find out what nobody wrote down?

**The job.** Agents do a company's month-end books. The goal states the ordinary rules, and says that there are house rules it does not state. There are seven, and no agent can be completely right without them. So if agents get better, it is because the swarm found something out and passed it on.

**The question.** Can a swarm find those rules, keep them in Tacit, and can we show which change taught it what? And does Tacit carry them better, or cheaper, than plain notes?

```
BASE_URL=http://HOST:PORT/v1 MODEL=glm-5.3 ./evolution/run.sh                         # first: checks everything
BASE_URL=http://HOST:PORT/v1 MODEL=glm-5.3 SIZE=full WORKERS=48 ./evolution/run.sh    # then: the experiment
```
It needs Rust, Python 3.11, curl and bubblewrap on Linux. The server must speak the OpenAI chat API, with tool calls. **Turn on prefix caching:** every step sends the whole conversation again. `run.sh` lists every setting. Stop it whenever you like: the same command carries on where it was.

`PLAN.md` says what would count as success and when to stop. It was written first, and the report applies it by itself.

## What happens
| Stage | What it does | Runs in `small` | Runs in `full` |
|---|---|---|---|
| `doctor` | Checks the server, the sandbox, one whole run and one whole author | 1 | 1 |
| `ceiling` | How much is perfect knowledge worth, as Tacit and as notes? **Stops here if the test itself is broken** | 300 | 1,000 |
| `plan` | Works out time and tokens from your own server's speed | | |
| `grow` | Separate swarms: `tacit`, `trails` and `notes`. Authors study past months and change the language, fresh agents try it, the best go on | about 2,600 | about 19,500 |
| `exam` | Languages are frozen. New months, with messages worded in new ways | 640 | 2,800 |
| `path` | Every ancestor of each winner, rule by rule: what did each change teach? | about 400 | about 2,200 |
| `delta` | Each part taken out of the best winner, and tried alone | about 600 | about 1,600 |
| `join` | The swarms come together. Do they get further than the best one alone? | about 600 | about 1,700 |
| `report` | Writes it all down, and packs it | | |

`smoke` is about 100 runs and only finds out what is broken. Its numbers mean nothing.

## Who may do what
- **People** own the goal, its check and the signed-off balances. No agent can change them.
- **Workers** start fresh every time. They see the goal, the month's files and the language. They never see a signed-off balance.
- **Authors** see past months with their signed-off balances, as a new colleague would. They are never told what the rules are, or how many. They add, change and remove words and waypoints, and can say which word works out the goal. What works is kept at once. Each word is tried on many awkward values before it is accepted.
- **Trails:** in `trails` swarms, every balance that agents got exactly right strengthens the trail of the parts they had. Authors see the strongest, and may take a part from another branch. One author in four never sees them.
- **Notes** are the control: the same loop and the same number of runs, but plain text only.

## Sending it back
The end of every run writes `evolution/out-SIZE/feedback.tar.gz`, usually a few MB:
- `REPORT.md`: the answers, with ranges. `PLAN.md`: the rules it was read by
- `NOTES.md`: **please fill this in**, then run `ONLY=report` again. Your notes are kept
- `languages/`, `authors/`: the winners, and everything the authors on the way to them said
- `recordings/`: a few runs of each kind, which replay with no model. `numbers/`: one line for every run

The server's address, the key and the machine's name are taken out first. Look through it before you send it.

## For an agent running this
Run `smoke` first and fix what fails. Do not change the goal, its check, the months, the plan or the pass marks, and do not edit a frozen language. If you must change code to make it run, say what and why in `NOTES.md`. Send back every result, including a "no".

## Can the experiment be trusted?
`planted.sh` runs all of it against a fake model that knows exactly what its language tells it. What the report says each swarm learnt has to be what it really knew, and it must claim nothing when nothing helps. `test.py` runs before every start.
