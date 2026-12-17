# Bet 1: can an agent read the rules in the new form?
Set before the run, 17 December 2026. Local model, 30 cases with one invoice each, temperature 0, about 15 minutes at most.
The same seven rules are given as the new form, as Python and as plain English.
**Pass:** the new form is right in at least 27 of 30, and at most one case behind Python.
**If not:** look at what was misread, change the form once, and try it on new cases. If that fails too, stop.
It does not show that an agent can write a rule. That is the next bet.

## Result (273 seconds of model time)
| Given as | Right | Tokens written, on average |
|---|---|---|
| New form | 29 of 30 | 266 |
| Python | 30 of 30 | 312 |
| Plain English | 30 of 30 | 236 |

**Passed.** The one miss (case 9) was a slip and not a misreading: it applied the right rule and then said that 20 March is not before 1 April. The form stays as it is.
All three are easy to read, so this does not show that the new form is better. One try per case, one small model, one invoice at a time.
