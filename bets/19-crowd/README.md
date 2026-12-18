# A look: how many hidden rules are behind one wrong balance?
No model, no pass mark, two seconds (`rig crowd 6`, six companies of each size, 60 past months each, `crowd.txt`).

| Hidden rules | Balances wrong at the start | Rules behind one wrong balance, on average | One rule | Two | 3 to 5 | 6 to 10 | More than 10 |
|---|---|---|---|---|---|---|---|
| 3 | 75% | 1.5 | 57% | 35% | 8% | 0% | 0% |
| 5 | 77% | 1.6 | 54% | 33% | 13% | 0% | 0% |
| 10 | 97% | 3.6 | 10% | 17% | 58% | 15% | 0% |
| 20 | 99% | 6.4 | 3% | 6% | 32% | 50% | 9% |
| 37 (all there are) | 100% | 11.6 | 0% | 3% | 9% | 31% | 58% |

**What it says**
- In these companies more rules does not only mean more work. It means more rules **in every balance**. With 20 rules a wrong balance has 6 rules behind it, and with 37 it has nearly 12.
- A balance comes out right only when every rule behind it is found. So with 37 rules, a side that finds half of them still gets almost no balance right, and one that finds nine in ten gets about three balances in ten. **"Balances right" cannot tell two sides apart at about 40 rules**, unless one of them finds nearly everything.
- It also explains two earlier results. With 37 rules Tacit found nothing even with every right amount given: Tacit reads at most 10 places in one balance, and most balances there have more than 10 rules behind them. And with 20 rules only about 50 of 360 balances can be read clearly.

**What follows for bet 3, which is Alex's to decide.** As it is written, its companies with 40 rules will most likely end near nothing on both sides, whatever Tacit is worth. Three ways out, none of them chosen here:
1. Keep it as it is, and expect the result to come from the companies with 20 rules.
2. Make the work larger without tangling it more: more rules that each touch few balances, as in real books. Then 40 rules are 40 things to find, and a balance has two or three behind it.
3. Keep the companies, and report beside the balances how much of the wrong money each side puts right. The rehearsal (`17-rehearsal`) now prints this number, as a report only.

**What it does not show:** anything about a model or a swarm. It counts rules that change a balance when they are alone, on the 37 used-up rules.
