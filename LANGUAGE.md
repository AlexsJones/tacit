# Tacit, the whole language

Tacit is a language for AI agents. A program does not say how to solve a problem. It says **what must become true, and how that will be checked**. A model, called the driver, then finds its own way: it reads values, uses tools and claims answers, one call at a time. The program decides whether it has arrived. The driver's word is never enough.

## A complete program
```tacit
// Find the product that has run out, and tell customers.
tool put_notice(text: Text) "Replace the whole notice" changes "notice.txt" = write("notice.txt", text)
tool count(path: Text, word: Text) "Count the lines of a file that contain a word" = python "import sys\nprint(sum(sys.argv[2] in line for line in open(sys.argv[1])))"

context Shop {
    stock: Text = file("stock.csv")
    notice: Text = file("notice.txt")
}

agent announce(s: Shop) {
    reach posted within 12 {
        waypoint item: Text "Which product has a count of 0 in stock.csv? Give its code." requires mentions(grep(s.stock, ",0"), item), like(item, "SKU-#")
        waypoint posted "The notice names {item} and says it is out of stock." after item using put_notice within 5 else item requires mentions(s.notice, item), contains(s.notice, "out of stock")
    }
}
```

## Parts
**`context NAME { field: Type = value }`** is the data. `file("path")` reads a file from the workspace. A field may instead be filled by a tool that only looks, written as a call: `report: Text = check()`. That makes it a sensor: it runs again by itself whenever a file changes. Put `secret` before a field to keep its value from ever reaching the driver.

**`tool NAME(param: Type, ...) "what it does" = BODY`** is something the driver can call. The text in quotes is all it is told, so say what matters. The body is one of:
- `"python3 -I check.py {param}"`: a command. It is split at spaces and no shell is involved. A parameter stays one argument whatever it contains.
- `python "code"`: Python code that can only look. Parameters arrive in order as `sys.argv[1]`, `sys.argv[2]` and so on. Braces in the code mean nothing special.
- `replace("file", old, new)`: swap one exact piece of text, which must appear exactly once. `old` and `new` are parameters.
- `write("file", text)`: replace a whole file. `text` is a parameter.

A tool that alters a file must say so, between its description and the `=`: `changes "file"`. Add `needs approval` there if a person has to agree each time. Tools run in a sandbox with only the workspace and Python's standard library, no network, and 30 seconds.

**`agent NAME(c: Context) { ... }`** holds the work. The first agent in the file is the one that runs.

**`reach GOAL within STEPS { waypoint ... }`** lets the driver move freely until the waypoint called GOAL is reached. STEPS limits its calls to the model, for the whole journey.

**`waypoint NAME: Type "question" ... requires CHECK, CHECK`** asks for an answer. The driver claims a value, and it is accepted only if every check is true.
**`waypoint NAME "what should be true" ... requires CHECK, CHECK`**, with no type, is a state of the world. Nobody claims it. It is reached the moment its checks are true.

Between the question and `requires`, in this order, all optional:
- `after a, b`: not open until those are reached. Waypoints with no `after` are open from the start, in any order.
- `using tool, tool`: tools on offer while this waypoint is open. A tool named by no waypoint is never offered.
- `within N`: at most N steps on this one. `within N else a`: after N steps without success, undo any file changes, reject the answer `a` and look for a different one. `a` must be an earlier waypoint with a type.

`{name}` inside quotes inserts an earlier answer. Each waypoint starts as a fresh conversation, which knows the earlier answers but not how they were found.

## Checks
All checks in a list must hold. There is no `and`, `or`, `not`, arithmetic, indexing or methods.

| Check | True when |
|---|---|
| `contains(text, part)` | `part` appears anywhere in `text`, ignoring case |
| `mentions(text, word)` | `word` appears as a whole word. Letters, digits, `-` and `_` are part of a word, so `api` is not mentioned by `cart-api` |
| `like(text, "shape")` | the whole text has this shape. `#` is one or more digits, `*` is one or more letters, `-` or `_`. Anything else is itself: `"d-#"`, `"team-*"`, `"#.#"` |
| `printed("tool", value)` | that tool, in this run, printed exactly this value as a word or a line. Several tools may be named: `printed("a", "b", value)` |
| `a == b`, `!=`, and for whole numbers `<`, `<=`, `>`, `>=` | as usual |

These give text or numbers to use inside a check:
- `grep(text, "a|b")`: the lines containing `a` or `b`, ignoring case. It is plain text, not a regular expression. Each line starts with its line number, as in `3: `.
- `first(text)`, `last(text)`: the first or last line.
- `lines(text)`: how many lines.

## Types
`Text`, `Int`, `Bool`, `List`, or a choice: `"low" | "high"`. Text goes in double quotes, with `\n`, `\t`, `\"` and `\\`. `//` starts a comment.

## Writing a good program
- **A wrong answer must be able to fail.** Ask of every check: what is the most likely wrong answer, and does this refuse it?
- **Give each step that could go wrong its own waypoint,** so that its answer can be checked before anything is built on it.
- **Never put the answer, or anything only true of today's data, in the program.** It must work on other data of the same kind.
- Allow enough steps. Reading a value, using a tool and claiming an answer each cost one.
