# Bet 4: can two agents' lines be joined?
Set before the run. In bet 3, agents that knew nothing of each other found 13 lines that are exactly right: 6 by the local Qwen model, 7 by DeepSeek. **Chance draws five pairs** (seed 2028). For each pair there is a new company with both rules in force. Tacit joins the two lines itself (`tacit learn --from`), and takes each in only if it earns its place on that company's past months.

**Pass:** for 4 of 5 pairs, on 60 months nobody has seen,
- the joined version gets at least 80% of the balances that each of the two rules changes right, and
- with one line taken out, that rule drops under 20%, and the other keeps at least 80% of the balances that are its own.

30 minutes at most. No model is asked anything, because the finding was done in bet 3.

**What is right** when two rules are in force: each adds and takes off what it did when it was the only one. Worked out in whole pennies by the rig, without Tacit.

**Changed in Tacit for this:** rules at a waypoint do not see each other. Each looks at the books as they were worked out, and what they change is added up. A rule about a customer also no longer sees what rules about an invoice did. So order makes no difference. `owed[customer] -= 30` at the customer waypoint now counts (it was silently written over in bet 3).
**A limit of this:** a rule about the final balance, such as "never more than £15,000", would have to come after all the others. Tacit has no waypoint for that yet.
