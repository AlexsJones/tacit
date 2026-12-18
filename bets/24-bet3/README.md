# Bet 3, ready to run: does Tacit help more as the work grows?
**It has not been run.** Nothing here is a result. This is the script and the way it will be decided, set down before any company of it exists.

    BASE_URL=http://HOST:PORT/v1 MODEL=glm-5.3 ./bets/24-bet3/run.sh

**What it tests,** in the words of the goal: companies with 5, 10, 20 and 40 hidden rules, on the GLM rig. The same main agent, sub-agents and budget on both sides. One has Tacit. The other has none of it, and may use notes, code and the same past months as it likes.

**Pass mark, from the goal and not to be changed:** over ten companies with 20 or 40 rules, Tacit gets more balances right on new months (p < 0.05).

**How it is decided** (`rig verdict`): each company is one pair, the same company with Tacit and without it. If Tacit made no difference, each pair's difference could as well have had the other sign. So it counts how many of the 1,024 ways to set the ten signs give a lead at least as large as the one seen. That share is p. It gives **no verdict** while any result is missing or void.

**What it runs:** five new companies of each size (`DRAWS` 31 to 35, never used), two swarms on each with the same 36 runs. That is 40 swarms and at most 1,440 questions. The companies with 5 and 10 rules are reported, to show how it goes as the work grows. "40 rules" is all 37 that there are.
- **With Tacit:** the program `seen` of the rehearsal. Tacit names the amounts that the pennies show before any worker is asked, workers name the rest and the facts, and only what is proven is held.
- **Without Tacit:** a Python swarm with notes, where the best program is kept. A worker has up to three turns and can have its own Python run on the past months and their right balances. Every turn is one of the 36 runs.

What ran is kept with the results: the commit, every setting, and the pages the workers saw. It refuses to start from changes that are not committed.

**Time limit:** one day on the rig. If it is not done by then, we report what is done, and there is no verdict.

**Before it runs,** the rehearsal (`17-rehearsal`) has to show that neither side gets nearly everything or nearly nothing right. It has not been run with a model either.

**Three things are for Alex to decide.** Each is a switch, and the default is the goal as it is written.
1. **Who wrote the Tacit program.** `seen` was written by hand. The goal says the main agent writes it, and the main agent's own programs failed bet 1 twice (750 balances against 808 by hand).
2. **`SPARSE=3`: every rule in force for 3 of the 12 customers only.** As the goal has the companies, 20 rules put 6 rules behind every wrong balance, and no swarm on either side has got more than a few balances right there. Then bet 3 can only fail, and it would say little. With the switch, 20 rules put 2 rules behind a wrong balance.
3. **Which side without Tacit:** `PLAIN=code` (default) or `PLAIN=plain`. The rehearsal should show which is stronger, and the stronger one should be used.

**What a pass would not show**
- That it holds beyond this kind of work: bookkeeping rules that add and take off pennies. That is bet 5.
- That the language evolved by itself. The words that carry Tacit here (`amounts_seen`, `conditions`, `prove`) are in its core, written by hand. An agent did not invent them.
- **A warning that belongs here.** With rules for some customers, Tacit gets about 45% of the balances right with no model at all (`23-each-place`). So Tacit could pass bet 3 there even if its workers added nothing. Then the pass would show that a tool that reads the pennies beats workers who write Python, and not that Tacit helps a swarm. **So the script also runs the same Tacit program with no worker asked, on the same companies, and prints what it gets next to the verdict.** That needs no model and decides nothing. If the workers brought nothing, it says so in capitals.

**Tried out on this machine** with a script in the place of the model, on four used companies with 3 and 5 rules for some customers: both sides run to the end, a swarm that is done is not run twice, and the verdict is printed. With two companies it rightly says that a lead in both is not enough (p = 0.25).

That dry run already shows the warning at work. On the two companies with 5 rules, Tacit alone got 211 of 240 balances right with no worker asked, and the stand-in workers brought 10 more. Small companies with rules for some customers are mostly solved by reading the pennies. Whether workers add much where it is harder (20 rules, and rules for all customers) is what a run with a model has to show.

## A look before the rig: Tacit alone at 20 and 40 rules (2026-12-18, no model, `look-alone.txt`)
The program `seen` with no worker asked, on the two practice companies of each size. Balances right on new months, of 120, and how many were right at the start:

| | 20 rules | 40 rules (all 37) |
|---|---|---|
| Rules for 3 of 12 customers | 61 (38 at the start) and 47 (20) | 16 (11) and 6 (3) |
| Rules for all customers | 6 (1) and 4 (2) | 0 (0) and 0 (0) |

Tacit's own reading takes under two minutes for a company, so time on the rig goes to the model.

**What it means for bet 3.**
- **With 40 rules Tacit alone gets nearly nothing, in both kinds of company.** Whether workers lift it there is not known. The rehearsal has to show it, so it should have a run with 40 rules too.
- If both sides get nearly nothing with 40 rules, those five companies add no difference either way. Then the pass mark can only be met if Tacit is ahead in all five companies with 20 rules: with five pairs that count, one lost pair puts p at 0.06 or above. The mark stays as the goal has it. This is only what it asks for.
- With rules for all customers and 20 rules, Tacit alone gets 4 to 6 of 120. That is the reason for the switch.

**The rehearsal comes first.** The first one ran on 18 December 2026 with 20 rules: on every side most answers used all their tokens and said nothing, so it showed little ([`bets/17-rehearsal/README.md`](../17-rehearsal/README.md)). The second one finds an effort at which workers answer, and then runs two new companies with 20 rules:

    BASE_URL=http://HOST:PORT/v1 MODEL=zai-org/GLM-5.3 ./bets/17-rehearsal/second.sh

With 40 rules, if there is room for it on the server (6 swarms, at most 216 questions):

    BASE_URL=http://HOST:PORT/v1 MODEL=zai-org/GLM-5.3 EFFORT=... SPARSE=3 SIZES=40 DRAWS="23 24" SIDES="plain code seen" OUT=bets/17-rehearsal/out-2-40 ./bets/17-rehearsal/run.sh

**Bet 3 runs at the effort that the rehearsal ran at:** `EFFORT=...` before the command at the top. The script now checks first that it runs from a commit. Until 18 December that check took its own folder of results for a change that is not committed, and the script would not have started.
