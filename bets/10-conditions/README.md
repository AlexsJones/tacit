# Small bet: can Tacit work out the condition, if an agent names the facts?
Bet 1 is closed. This is groundwork for bet 3, on the weakness that bet 1 showed: workers get the amount of a rule right and its condition wrong, also with the right evidence in front of them.

**The idea.** A worker writes a line with the right amount, and a list of facts to look at, written in Tacit, such as `count(mine)`. `where_it_happened` already marks in which places the amount is missing. Tacit then looks for the facts, and the limits on them, that separate those places from the others, and writes the line. The proof stays as it is.

**The test, set before anything was built**
- The 18 rules that bet 1 used up, in the six companies where they were drawn: three rules at once, and nothing held.
- For each rule the right amount is given, written by me, and no condition.
- The facts: one list for both waypoints, written once by Haiku 5.5, which sees how Tacit is written and which names there are, and no rule.
- A rule counts as completed if the line puts right at least 80% of what the rule changes, on 20 new months with only this rule, as in bet 1.
- **Pass:** at least 9 of 18, and among them at least 3 of the 6 that look at a customer's other invoices (1.19, 1.41, 1.8, 1.20, 2.36, 2.26).
- Limits: one hour, and $0.05 for the list of facts.

**What a pass would not show:** that workers give the right amount and useful facts in a real swarm, or that Tacit is better than no Tacit.

## FAILED at the first try (`result-1.txt`)
12 of 18 whole rules (9 were needed), and 2 of the 6 that look at a customer's other invoices (3 were needed). 20 seconds, $0.002.

**What we learnt:** the work splits cleanly. In all 12 that were completed, the list held the fact that mattered, and Tacit found the limits by itself: "121 to 180 days", "10,000 to 20,000", "March, June, September or November". In all 6 that were missed, no fact on the list could say it: payments in the same month, earlier invoices of the same kind, days from invoice to payment, the Friday the 13th. Tacit can find a condition. It cannot find a fact that nobody has named.

**What it does not show:** I gave the right amounts. And one list for all rules is not how a swarm would do it.

## The second try: one change
**Workers name more facts after they have seen the places.** For each rule two Haiku workers see the line with its amount, places where it happened and where it did not, and the facts that are already on the list. Each names up to 15 more. Tacit then looks for the condition with the old list and the new facts together. The search itself stays exactly as it was.

- New cases: rules from before bet 1 that are not among the 18, so that no unused rule is spent. Of those 22, three do not fit the test (2.3 has no condition, 2.38 and 4.23 are not one amount on an invoice or a balance). 18 of the other 19 are drawn with the frozen commit's id, into six new companies of three rules.
- The right amounts are given again, written by me before the draw.
- **Pass, as before:** at least 9 of 18 whole rules, and at least half of those that look at a customer's other invoices (here 3.12, 3.26, 3.11, 3.24, 3.15, 3.34, 3.10, 3.30 and 1.25, as far as they are drawn).
- Reported beside it, and not deciding: how many are completed with the old list alone.
- Limits: one hour, and $0.20. If it fails again, this idea stops.

## PASSED at the second try, exactly on the mark (`result-2.txt`)
18 rules in six new companies, 36 Haiku questions, $0.07. Frozen at commit 47139db.

| | Whole rules | Of those that look at other invoices |
|---|---|---|
| Needed | 9 of 18 | half |
| **Got** | **9 of 18** | **5 of 9** |
| The old list of facts alone | 7 of 18 | - |

A pass exactly on the mark. The facts that workers added after seeing the places brought two more rules.

**What we learnt**
- **A correction.** After the first try I wrote that Tacit finds the condition whenever the fact is on the list. That is not so while other rules sit on top. Rule 3.43 only needed `day(date)`, which was there, and one single place could be read.
- Five of the nine misses lacked the fact ("two invoices on the same day", "the same kind as the one before"). Four were hidden by other rules: rule 1.11 applies to every invoice that 4.18 applies to, so 4.18 showed nowhere at all.
- Where few places can be read, the search writes nonsense that fits them ("full from 8000 to 8500").

**A look afterwards, not counted, no model** (`look-peel.txt`): the same recorded answers in three rounds. What is proven after a round is held in the next, as in a swarm. Balances right on new months, over the six companies:

| At the start | After round 1 | Round 2 | Round 3 |
|---|---|---|---|
| 272 of 720 | 501 | **533** | 533 |

12 of 18 rules are whole, and three of the six companies are solved completely. 4.18 came out as soon as 1.11 was held.

**Do workers find the amounts?** I gave them in both tries. In the swarms of bet 1's second try the right amount turned up in 32 of 36 cases (nine rules, four swarms each; a loose match on the text, so it may be off by a few). Those swarms held one whole rule between them.

**What it does not show**
- No swarm has done all of it by itself yet: amount, facts, condition and proof in one run.
- Nothing about Tacit against no Tacit. Another side could write such a search in Python. Whether it does, and how well, is what bet 3 has to show.
- One of the six companies got nowhere (49 to 48).

**Changed after this bet, for `11-whole`:** `conditions` gives nothing when an amount shows in fewer than 4 places, and a list of values has to be at most half as long as the places it explains. It also takes a list of lines. So running these two tries again now can give other lines than `result-1.txt` and `result-2.txt`.
