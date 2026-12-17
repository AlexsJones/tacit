# Bet 4: can two agents' lines be joined?
Set before the run. In bet 3, agents that knew nothing of each other found 13 lines that are exactly right: 6 by the local Qwen model, 7 by DeepSeek. **Chance draws five pairs** (seed 2028). For each pair there is a new company with both rules in force. Tacit joins the two lines itself (`tacit learn --from`), and takes each in only if it earns its place on that company's past months.

**Pass:** for 4 of 5 pairs, on 60 months nobody has seen,
- the joined version gets at least 80% of the balances that each of the two rules changes right, and
- with one line taken out, that rule drops under 20%, and the other keeps at least 80% of the balances that are its own.

30 minutes at most. No model is asked anything, because the finding was done in bet 3.

**What is right** when two rules are in force: each adds and takes off what it did when it was the only one. Worked out in whole pennies by the rig, without Tacit.

**Changed in Tacit for this:** rules at a waypoint do not see each other. Each looks at the books as they were worked out, and what they change is added up. A rule about a customer also no longer sees what rules about an invoice did. So order makes no difference. `owed[customer] -= 30` at the customer waypoint now counts (it was silently written over in bet 3).
**A limit of this:** a rule about the final balance, such as "never more than £15,000", would have to come after all the others. Tacit has no waypoint for that yet.

## PASSED, 5 of 5 pairs (2 seconds, $0)
| Pair | Found by | Joined: each rule's balances right | One line out: that rule, the other |
|---|---|---|---|
| last day of the month + paid before the 15th | DeepSeek, DeepSeek | 100%, 100% | 0%, 100% |
| £3.25 off for every payment + £20 off kind 10 in 2025 | Qwen, DeepSeek | 100%, 100% | 0%, 100% |
| £8 on the 1st or 15th + £25 off if exactly two are unpaid | DeepSeek, DeepSeek | 100%, 100% | 0%, 100% |
| £15 on kind 20 + £40 off if kind 10 and kind 50 | Qwen, Qwen | 100%, 100% | 0%, 100% |
| £12 on foreign kind 10 + £8 on USD | Qwen, DeepSeek | 100%, 100% | 0%, 100% |

### Could it have failed?
Yes. With the program from before today's change the third pair fails: the £8 charge makes paid invoices look unpaid to the rule that counts unpaid ones. The other four would have passed.

### Beyond the bet (not counted)
- **All 13 lines at once**, simply joined, in a company where all 13 rules are in force: from 5 of 360 balances right to **360 of 360**.
- **The gate is too strict in one way.** With proof first, 2 of the 13 were refused, and only 133 of 360 came out right. Sometimes two unknown rules cancel out on one balance, so it is right by accident, and a correct line seems to spoil it. That hits 3 of the 78 possible pairs, 38 of the 286 sets of three and 15 of 150 sets of four. Bet 5 has three rules at once, so this has to be solved first.

### What we learnt
- Lines that agents found on their own, even different models, can be joined by Tacit with nothing lost, and taken apart again.
- It works because rules do not see each other. That is a property of the language, and not something agents have to be careful about.

### What it does not show
- The lines were found one at a time, in companies with one hidden rule each. Finding them when several are at work at once is bet 5.
- Rules that depend on each other, or on the final balance. All 13 here simply add or take off.
