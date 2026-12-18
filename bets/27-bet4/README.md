# Bet 4: the main agent improves the program where it stalls
**Not run yet.** Built and tried end to end on 18 December 2026 with a script in the place of the model. It needs the GLM rig, and it comes after bet 3.

## What it tests
The goal says: "The main agent improves the program, or the language, where it stalls. Pass: on new companies the changed one beats the one it started from (p < 0.05). We show exactly what changed."

So far people wrote the swarm program (`bets/17-rehearsal/seen`). Here an agent changes it, from what it can read about its runs. If the changed program finds more, Tacit has been improved by an agent and the change can be shown line by line.

## How it works
`./bets/27-bet4/run.sh`, three steps:
1. **Practice.** The program that there is runs on three practice companies. `rig account` makes an account of each run from its own log: what it did step by step, how many wrong balances each proof put right, the last step that proved anything new, and what was left with no condition or refused by the proof.
2. **Improve.** The main agent is asked once (`BRIEF.md`). It gets the page about the language (`texts/SWARM.md`), the goal, the program and its texts, and the three accounts. It writes a changed `program.tacit` and any new texts. Tacit tries them out with workers that only pretend, and the main agent may put them right twice. `delta.txt` then shows exactly what changed: the program line by line, every new text in full, and what the main agent said about it.
3. **Decide.** Both programs run on six new companies with the same workers, past months and runs. `rig verdict` decides, with the same test as in bet 3: the differences company by company, and how often a lead that large comes up if the signs are set by chance.

**The main agent can also add words to the language.** A program can now define words in Tacit: `word NAME(A, B) { ... give X }`. Such a word sees the values it takes and nothing else, it can use every word of the language and the other words of the program, and it cannot send out workers. `delta.txt` lists the words that were added. The hand-written program with its two-line reading made into a word `read_twice` gives the same 17 lines on a practice company, line for line.

People own the goal, the proof, the words that the language has, the brief and the limits. The main agent cannot change any of them. A text that is given cannot be overwritten: it writes another one and uses that name.

**Pass:** the changed program gets more balances right on new months than the one it started from, p < 0.05. With six companies that means it is ahead in total and in nearly every company. A main agent that writes no program that runs has failed: the changed program is then the one it started from.

**What it costs:** 15 swarms of at most 36 questions, and one to three questions to the main agent. From the answers that the rig gave so far (about 25 thousand tokens each with Tacit) that is about 14 million tokens, and some hours on two nodes. `ONLY=improve` stops after step 2, so that the change can be read before the part that counts.

## What the main agent sees, and does not see
- It sees nothing of the new companies, and no hidden rule of any company.
- The accounts are made only from what the program itself could see in a run. They do name amounts that the workers or Tacit thought of in the practice companies.
- **A limit of this world:** practice companies and new companies draw from the same 37 rules. So an amount carried over from an account could help by itself. The brief says that new companies have rules of their own, and `delta.txt` shows every text in full, so a text that names amounts can be seen. It is reported, and it decides nothing.

## What it cannot show
- That a new word helps by being a word. A word of the program does nothing that the same lines written out would not do (see below). What it adds is a name for a step, which the next program and the next reader can use.
- That the change helps on another kind of work. That is bet 5.
- More than one main agent and one change. If it fails, one thing is changed and it is tried once more on new companies.

## For Alex to decide
1. **The main agent.** On the rig it is GLM-5.3, the same model as the workers. Is that what you want?
2. **The companies.** I would use what bet 3 uses: 20 hidden rules, each in force for 3 of 12 customers (`SPARSE=3`). The practice runs are also the rehearsal: if the program gets nearly everything or nearly nothing right there, the size has to change before step 3.
3. **How many new companies.** Six is the default. More cost more and can show a smaller lead.

## The dry run (no model)
With a script in the place of the model: as the main agent it sends out six workers for amounts where there were four, adds one text, and makes the reading a word of its own. The whole of `run.sh` then goes through: practice, account, brief (about 8 thousand tokens with one account), the try with pretend workers, `delta.txt`, both programs on a company, and the verdict. It shows that the machinery works, and nothing about Tacit.
