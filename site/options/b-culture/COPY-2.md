# Copy for Culture, round two. Use it exactly. Labels on pictures may be added.

## Opening
**A living language for AI agents**
Tacit is a language that AI agents can grow while they work. When it has no word for what they need, they make one. A new word counts only while two versions of it, written separately, agree.
Tacit is the first CIEL: a collective intelligence evolution language. The models stay as they are. The language is what evolves.
People set the goals and read the outcomes. Agents write, run and change the rest.

## 1. The life of a word
1. **A need.** A worker meets something the language cannot say yet. It describes a new word in plain English, and writes the code for it.
2. **A second version, written blind.** Another author gets the description, but never the first version or what it printed.
3. **They meet, or they miss.** Both run on the same input. If they differ, the word is turned away. *Real example:* given `£626.10`, one version of `parse_amount` printed `626.1` and the other `626.10`. It was turned away twice, then described more exactly, and kept.
4. **Words grow from words.** `month_end` is built from three smaller words: `norm_name`, `parse_amount` and `parse_date`.
5. **The checking never stops.** Both versions run every time the word is used. If they ever differ, there is no answer, and everything that rested on the word is opened again. *Real example:* `parse_amount` was caught a second time, inside `month_end`, with the same `626.1` and `626.10`. The worker replaced it with a better version.

## 2. A language we really grew
(label: A real practice run, 16 December 2026. One worker, made-up books)
One worker started with no words and one job: work out what each customer of a small business owes at the end of the month. 47 turns later it had four words of its own.
(The record is in `src/specimen.json`. `null` as a result means the try did not get as far as a comparison.)
**Then it was given 160 sets of books it had never seen, and no model.**
- **86** right
- **74** no answer, because its two versions differed
- **0** wrong
It answered just over half the time. The rest of the time it stopped, and did not guess.

**Then we compared it with a second worker's language.**
A second worker, starting from the same place, grew a different language. On the same 160 sets it gave more right answers, but also wrong ones:
- **96** right
- **32** no answer
- **32** wrong. Its two versions had made the same mistake, so they agreed.

**Not one of those 32 wrong answers was confirmed by the first worker.** Where both workers gave the same answer, all 77 were right. That is why we compare languages, and do not trust one that only agrees with itself.

*These are two workers on one kind of made-up task. A third worker in the same practice got no total right.*

(For the picture: the 160 sets, as first worker / second worker: right and right 77, no answer and no answer 28, no answer and wrong 27, no answer and right 19, right and wrong 5, right and no answer 4. This is in `src/specimen.json` under `two_workers`. Someone should be able to see that wrong answers never line up.)

## 3. The swarm  (label: Vision. Not tested yet)
**One source, many ways to grow**
- **One source.** Identical workers start from the same Tacit and one hard goal.
- **Many ways.** Each grows the language its own way. Some never arrive.
- **One arrives.** The kernel decides that, and no worker can change the kernel.
- **The delta.** Trace its path back, and compare its language with the original. The difference is a short, exact account of how it got there.
Today, a thousand agents chasing one goal leave a thousand transcripts. Here each would leave a short difference between two versions of a language, which people can read and test.
**A provable path means three tests, not a mathematical proof.**
- **Replayed:** every step runs again from the recording with the same result.
- **Removed:** take a change away and see whether the outcome survives.
- **Transplanted:** give the changes to fresh workers and see whether they do better.
Without the last two, the winner may simply have been lucky.

## 4. What makes a language a CIEL
1. **Agents can change the language itself.** Built. A running program can add words, build on them, and replace them with better ones.
2. **A fixed kernel records everything and decides what counts.** Built. No agent can change it.
3. **Two evolved versions can be compared exactly.** Built. It lists every word that was added, changed or removed.
4. **The difference can be tested.** Partly built. A word can be taken out, along with everything built on it. Only one word has been passed to fresh workers so far, and it failed on most of the data they used it on.

## 5. Ten load-bearing principles
(Use `../PRINCIPLES.md`.)

## 6. How one program works
(Use the section of the same name in `../COPY.md`, with its code and four notes.)

## 7. Measured
(Use the section of the same name in `../COPY.md`.)

## 8. Where it has failed us
- **Agreement is not truth.** In one day of practice, five words that each did a whole job got in, because their two versions agreed. All five were wrong. Both versions had made the same slip: one list said `INV-7020`, the other `7020`, so no payment ever matched.
- **Our first swarm was stopped early.** After 15 tries no worker had a right total. The workers had no way to look at a half-way result. They do now.
- **The same code once gave two answers.** Python was putting a set in a random order, and a penny moved from one customer to another. Runs now repeat exactly, and words that depend on luck are turned away.
- **One task at a time.** Each result here is from one kind of made-up task. Real data will not be so kind.
- **No strong rival yet.** We have not shown that Tacit beats a good program written by hand by somebody else.
- **Speed.** We counted calls to the model and tokens, not time.
- **Waypoints.** They have not been shown to help yet.

## Footer
Tacit. The first CIEL, as an early research prototype.
