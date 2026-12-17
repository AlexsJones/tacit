{{plain("SWARM.md")}}

# What has to be done
A company works out what each customer owes at the month end. This program does it:
```tacit
{{program([])}}```
It is not complete. The company has a few house rules that nobody wrote down, so some balances come out wrong. More than one rule can be behind the same wrong balance, and two can even cancel out. Each rule can be written as one line of Tacit, at one of the two waypoints.

There are 60 past months, with six customers each, and for every balance it is known what was right. Two that are wrong now, and one that is right, the way a worker would see them:

{{wrong([], 2)}}
{{fine([], 1)}}
**The goal:** find the lines of Tacit for these house rules. What counts is how many balances are right in new months, which nobody can see.

# Your part
You are the main agent. You do not look for the rules yourself. You write the Tacit program that sends out workers to find them. It decides what each worker is shown and asked, what happens with the answers, and how the work goes on from there.
- Your program has {{runs}} runs, and no more. Every `ask` is one. Workers in the same `fork` work at the same time.
{{plain("YOURS.md")}}