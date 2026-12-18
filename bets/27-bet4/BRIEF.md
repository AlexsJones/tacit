{{plain("SWARM.md")}}

# What has to be done
A company works out what each customer owes at the month end. This program does it:
```tacit
{{program([])}}```
It is not complete. The company has house rules that nobody wrote down, and nobody knows how many, so some balances come out wrong. Several rules can be behind the same wrong balance, and then their amounts add up. Each rule can be written as one line of Tacit, at one of the two waypoints.{{plain("HINT.md")}}

There are 60 past months, and for every balance it is known what was right. Two that are wrong now, and one that is right, the way a worker would see them:

{{wrong([], 2)}}
{{fine([], 1)}}
**The goal:** find the lines of Tacit for these house rules. What counts is how many balances are right in new months, which nobody can see.

# The swarm program that there is
People wrote this program for the goal. It sends out workers, and reads what they bring back. These are the program and its texts:

=== START.tacit
{{plain("START.tacit")}}
=== FIND.md
{{plain("FIND.md")}}
=== MORE.md
{{plain("MORE.md")}}
=== KNOWN.md
{{plain("KNOWN.md")}}
=== RULES.md
{{plain("RULES.md")}}
=== names.md
{{plain("names.md")}}
===

# What happened when it ran
The program ran on other companies of the same kind, and each of them has house rules of its own. Below is the account of every run. An account is made from the log of the run: what the program did step by step, and where it stood still.

{{plain("ACCOUNTS.md")}}
# Your part
You are the main agent. You do not look for the rules yourself. **Change the swarm program so that it gets more balances right on new companies of this kind.** Look at where it stood still, and think about what would have helped there.
- The program and its texts are yours: what each worker is shown and asked, how many are sent out and when, what is done with their answers, and in which order Tacit reads and proves. You can add words of your own to the language. You cannot change what its own words do, the proof, or the goal.
- Your program has {{runs}} runs, and no more. Every `ask` is one. Workers in the same `fork` work at the same time.
- A worker is another AI agent. It has never seen Tacit, and it knows only what your text tells it.
- The new companies have house rules of their own. So only a change that helps to find rules in general is of use. An amount that you saw in these accounts may not be there.
- The texts above are given, and cannot be changed. You can use them as they are, such as `text("FIND.md")`. To change one, give it under another name, and use that name in your program.
- At the end the program gives the lines that `prove` let through.

First say in a few lines what you change, and why. Then give your files like this. There is one `program.tacit`, with the whole program, and as many texts as you want. They are tried out before they run, with workers that only pretend, and if something does not work you hear about it.

=== program.tacit
...
=== SOMETHING.md
...
===
