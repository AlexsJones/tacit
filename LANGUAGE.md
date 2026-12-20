# Tacit, the whole language

Tacit is a language for AI agents. A program does not say how to solve a problem. It says **what must become true, and how that will be checked**. A model, called the driver, then finds its own way: it reads values, uses tools and claims answers, one call at a time. The program decides whether it has arrived. The driver's word is never enough.

## A complete program
```tacit
// Find the product that has run out, and tell customers.
tool stock_of(code: Text) "How many of a product are left" = python """
import csv, sys
for row in csv.DictReader(open("stock.csv")):
    if row["code"] == sys.argv[1]: print(row["count"])
"""
tool put_notice(text: Text) "Replace the whole notice" changes "notice.txt" = write("notice.txt", text)

context Shop {
    stock: Text = file("stock.csv")
    notice: Text = file("notice.txt")
}

agent announce(s: Shop) {
    reach posted within 12 {
        waypoint item: Text "Which product in stock.csv has run out? Give its code." requires stock_of(item) == "0"
        waypoint posted "The notice names {item} and says it is out of stock." after item using put_notice within 5 else item requires mentions(s.notice, item), contains(s.notice, "out of stock")
    }
}
```

## Parts
**`context NAME { field: Type = value }`** is the data. `file("path")` holds a file from the workspace, and is read again whenever a tool changes that file. A field may instead be filled by a tool that only looks, written as a call: `report: Text = check()`. That makes it a sensor: it runs again by itself whenever a tool changes a file. Put `secret` before a field to keep its value from ever reaching the driver.

**`tool NAME(param: Type, ...) "what it does" = BODY`** is something the driver can call. The text in quotes is all it is told, so say what matters. The body is one of:
- `"python3 -I check.py {param}"`: a command. It is split at spaces and no shell is involved. A parameter stays one argument whatever it contains.
- `python """code"""`: Python code that can only look. Parameters arrive in order as `sys.argv[1]`, `sys.argv[2]` and so on. Between three quotes everything is kept exactly as written: new lines, braces and backslashes.
- `replace("file", old, new)`: swap one exact piece of text, which must appear exactly once. `old` and `new` are parameters.
- `write("file", text)`: replace a whole file. `text` is a parameter.

A tool that alters a file must say so, between its description and the `=`: `changes "file"`. Add `needs approval` there if a person has to agree each time. Tools run in a sandbox with only the workspace and Python's standard library, no network, and 30 seconds. The sandbox enforces `changes`: a write that was not declared fails. What a tool prints is its normal output followed by its errors, without blank space at the end.

**`agent NAME(c: Context) { ... }`** holds the work. The first agent in the file is the one that runs.

**`reach GOAL within STEPS { waypoint ... }`** lets the driver move freely until the waypoint called GOAL is reached. STEPS limits its calls to the model, for the whole journey.

**`goal NAME(c: Context) "the outcome, in words" { ... }`** is a goal written by people, apart from the way to it. Agents cannot change it. Inside, all optional except `accept` and `within`:
- `gives a: Type, b: Type`: the results people get back. Each one must be asked for by a waypoint of the same name, which then needs no type.
- `accept CHECK, CHECK`: what people accept. Each check is applied as soon as every result it mentions is known, on the waypoint of the last of them, so a wrong answer is still refused at once. The goal is reached when all of them hold.
- `within 12 steps, 5 minutes, 30000 tokens`: its limits. Steps are required. Minutes (or seconds) count the model's and the tools' time as the recording has it; tokens count what the model server reports. Running out is an outcome, `not done`, not an error.
- `needs OTHER`: another goal must be reached first in the same run, or this one is `refused` and nobody is asked. It may mention what OTHER gives.
- `if not reached undo`: if it is not reached, files are put back as they were when it set out. Its state is then `undone`.

Then `reach NAME using tool, tool { waypoint ... }` sets out for it, with no `within`. The waypoints are the agent's way: they may add checks of their own, but never weaken the goal's. `using` names the tools of the last leg, after every waypoint is reached. `reach NAME grafts 2 using fix { }` writes no way at all, and lets the run lay its own. `state(NAME)` in a test is `"reached"`, `"not done"`, `"refused"`, `"undone"` or `"open"`, and `tacit status LOG` prints it from a recording. See `examples/diagnosed.tac`.

**`waypoint NAME: Type "question" ... requires CHECK, CHECK`** asks for an answer. The driver claims a value, and it is accepted only if every check is true.
**`waypoint NAME "what should be true" ... requires CHECK, CHECK`**, with no type, is a state of the world. Nobody claims it. It is reached the moment its checks are true, which may be as soon as it opens.

Between the question and `requires`, in this order, all optional:
- `after a, b`: not open until those are reached. Waypoints with no `after` are open from the start, in any order.
- `using tool, tool`: tools on offer while this waypoint is open. A tool named by no waypoint is never offered.
- `by word(a, b)`: a word with a signature answers it, given earlier waypoints, fields or text in quotes. It is worked out before anyone is asked, and costs no steps. If the word fails, or a check refuses its answer, the waypoint is a question again.
- `within N`: at most N steps on this one. `within N else a`: after N steps without success, undo any file changes, reject the answer `a` and look for a different one. `a` must be an earlier waypoint with a type.

A waypoint may also be written with what it needs and what it gives: `waypoint paid(dates) -> Map<Money> "..."` is the same as `waypoint paid: Map<Money> "..." after dates`.

`{name}` inside quotes inserts an earlier answer. Write `\{` for an ordinary brace. Each waypoint starts as a fresh conversation, which knows the earlier answers but not how they were found.

## Checks
All checks in a list must hold. `{name}` works inside quotes here too, as in `grep(c.config, "{root}.owner")`. There is no `and`, `or`, `not`, arithmetic, indexing or methods.

| Check | True when |
|---|---|
| `contains(text, part)` | `part` appears anywhere in `text`, ignoring case |
| `mentions(text, word)` | `word` appears as a whole word. Letters, digits, `-` and `_` are part of a word, so `api` is not mentioned by `cart-api` |
| `like(text, "shape")` | the whole text has this shape. `#` is one or more digits, `*` is one or more letters, `-` or `_`. Anything else is itself: `"d-#"`, `"team-*"`, `"#.#"` |
| `printed("tool", value)` | that tool, in any call during this run, printed this value as a word or a line. An answer of names with their amounts, `Ash & Co 12.00; Birch Ltd 3.50`, counts if the tool printed every name with its own amount, however it was laid out. A value the driver typed into the call itself does not count. Several tools may be named: `printed("a", "b", value)` |
| `a == b`, `!=`, and for whole numbers `<`, `<=`, `>`, `>=` | exact, including capitals |

**A tool that only looks can be called inside a check,** with earlier answers or the claimed answer as its arguments: `owner == owner_of(root)`. The program runs it, not the driver, and a refusal does not reveal what it printed. If it fails, so does the check. This is the strongest kind of check, because it ties the answer to a calculation the driver cannot influence.

These also give text or numbers to use inside a check:
- `grep(text, "a|b")`: the lines containing `a` or `b`, ignoring case. It is plain text, not a regular expression. Each line starts with its line number, as in `3: `.
- `first(text)`, `last(text)`: the first or last line.
- `lines(text)`: how many lines.

## Types
`Text`, `Int`, `Bool`, `List`, or a choice: `"low" | "high"`. Signatures and waypoints may also use:

| Type | Is | In Python |
|---|---|---|
| `Count` | a whole number, 1 or more | `int` |
| `Money` | whole pennies. Anything finer is refused, so it has to be rounded on purpose | `Decimal` |
| `Date` | written `2026-02-28` | `datetime.date` |
| `bank.reference` | a value as it stands in that column of `bank.csv`. As a result, it must really be in the column | `str` |
| `Table` | rows with named columns | a list of dicts of text |
| `List<T>`, `Map<T>` | several, or text to `T`. Written as JSON on one line | `list`, `dict` |

 Text goes in double quotes, with `\n`, `\t`, `\"` and `\\`, or between three double quotes exactly as written. `//` starts a comment.

## Tests
`tacit test FILE` runs every test with no model.
```tacit
test "a knock-on failure is refused" for diagnose {
    with i.logs = "10:01 ERROR ledger-db pool exhausted\n10:02 ERROR checkout timeout"
    model "arrive component: checkout", "arrive component: ledger-db", "arrive deploy: d-1002", "arrive owner: team-ledger"
    expect attempts(component) == 2
    expect state(diagnosed) == "reached"
}
test "a knock-on failure is not accepted as the cause" for goal diagnosed {
    with i.logs = "10:01 ERROR ledger-db pool exhausted\n10:02 ERROR checkout timeout"
    given component = "checkout"
    expect refused(component)
}
```
- `with c.field = value` sets a field. `model "..."` scripts the driver's replies in order: `arrive NAME: value`, `use TOOL {json}`, `open NAME`, `search NAME: pattern`, or a plain answer. `after ask N c.field = value` changes a field after the Nth answer. `approve TOOL` lets that tool act.
- `expect` takes a check, and also `committed(NAME)`, `attempts(NAME)`, `asked()` and `state(GOAL)`.
- A test `for goal NAME` has no agent and no model: `given` sets results, and it expects `reached`, `open` (something is not known yet), `refused`, or `refused(RESULT)`, which may sit inside a check like `refused(component) == false`.

## Writing a good program
- **A wrong answer must be able to fail.** Ask of every check: what is the most likely wrong answer, and does this refuse it? `contains` and `mentions` only say that something appears, so they are weak alone.
- **Give each step that could go wrong its own waypoint,** so that its answer can be checked before anything is built on it.
- **Never put the answer, or anything only true of today's data, in the program.** It must work on other data of the same kind.
- Allow enough steps. Reading a value, using a tool and claiming an answer each cost one.

## Words with a signature
```tacit
tool share(amount: Money, among: Count) -> List<Money> "Share an amount equally. Pennies left over go to the first."
    always "len(result) == among", "sum(result) == amount", "abs(result[0]) >= abs(result[-1])"
    = python """
from decimal import Decimal
def share(amount, among):
    pence, sign = abs(int(amount * 100)), -1 if amount < 0 else 1
    each, over = divmod(pence, among)
    return [sign * Decimal(each + (over if i == 0 else 0)) / 100 for i in range(among)]
""" alone
```
- **The signature says what goes in and what comes out.** The program turns values into those types, and refuses what does not fit. The code defines a function with the word's own name and returns its value.
- **`always` says what must be true of `result`, whatever it is given.** Each rule is a Python expression over `result` and the values the word takes. Rules are checked on every use. A word that breaks one is stopped before anyone sees its answer, it is removed, and whatever rested on it is open again.
- **Write rules from what the job demands, not from the code.** A good rule is one that a careless version of the word would break.
- **`tacit attack FILE [WORD]`** tries every promise on hundreds of awkward values, with no model, and shows the smallest one that breaks it. Then it damages good results on purpose (a penny more, the last one missing, the order reversed) and lists the damage that no rule would notice. A column type lets it try every value that is really in that column. Plain `Text` can only be tried from a call you give it with `--start`.

## Growing while it runs

`reach GOAL within N grafts K coins M { ... }` lets the one making the run add up to K waypoints and M words.

- **A word** is a small Python tool that can only look. Add one by calling `coin` with its name, what it takes, what it prints (`says`), its code, and at least one call to try it on. Give the expected result only if you already know it.
- Someone else then writes a second version from `says` alone. Both must print the same, when the word is made and on every use. If they ever differ, the word is removed and whatever rested on it is open again.
- **Both versions share whatever `says` gets wrong.** State the rule itself, not only the forms you have seen so far.
- `requires printed("word", x)` accepts something printed by any word. Written out, a word is `tool NAME(p: Text) "says" = python """one""" agrees python """two"""`.
- A word by one author is written `tool NAME(p: Text) "says" = python """code""" alone`. Nothing vouches for it, so it has to prove itself by the outcome: do agents reach the right answer more often with it? See `evolution/`.
- Write a word as a function with the word's own name, `def day(s): ...`, and other code gets back its real value: `import words; y, m, d = words.day("2026-02-03")`. Guard anything that should run only when the word is called as a tool with `if __name__ == "__main__":`. A word written as a plain script gives back what it prints, as text.

A secret is never shown to the model, and a check that would reveal one through its result is refused.
