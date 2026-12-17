# Can the ten companies be won at all?
Set on 17 December 2026, before anything was built or run. No model is asked anything, and nothing here is ever shown to one.

**Why.** The ten companies draw their rules from a pool of 39. Nobody has checked that each of them can be said in one line at the two waypoints that the workers have. A rule that cannot be said costs both sides those balances, whatever they do, and the rehearsal does not show it, because its rules were checked before.

**The test**
1. The right line for each of the 39 rules, written by hand in the form the workers use (`lines.txt`). Alone in a company, it has to get every balance of 60 past and 60 new months right.
2. 100 companies with five rules each, drawn the way `race` draws them, but with other seeds and other months than the real ones. The proof (`prove`, in the Tacit that the swarm runs) gets the five right lines, and what it keeps is judged on 20 new months.

**Pass:** all 39 can be said in one line, and in at least 95 of the 100 companies the proof keeps all five lines and every new balance is right.

**Also reported, and does not decide:** what the proof does when only one, two, three or four of the five right lines have been found, as happens after a first generation.

Whatever this shows, the prompts are not changed because of it.

## Result: PASSED (17 December 2026), `result.txt`
- **All 39 rules can be said in one line,** each right on 360 of 360 past and 360 of 360 new balances.
- **100 of 100 companies can be won completely:** the proof keeps all five right lines, and gets 120 of 120 new balances right.

**Learnt:** the ten-company test is winnable. A side that loses balances there has not found the rules. The form of the rules and the proof are not what stops it.

**Also seen:** a right line that is found alone, with four rules still unknown, is taken in 81% of the cases. In the other 19% it has to wait until another rule is found. It is not lost: it stays among the lines left behind, and the next workers see it. With four of the five found, 95% are taken. That slows Tacit down, and not the notes side, which is only proven at the end.

**Does not show:** that workers find these lines. The test gave them away.

Run it again with `bets/rig/target/release/rig key 100`.
