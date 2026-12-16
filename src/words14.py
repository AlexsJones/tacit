# Words can be built from other words. `import words` gives each one as a function.
# A word written as a Python function gives back its value, as any function would. A word written as a script gives back what it prints.
# A word with a signature is held to it on every use: what it is given, what it gives, and the rules that must always be true. What fails never reaches anyone.
# Where a word has two versions, both run every time. If they differ, everything stops there and then: code must not be able to hide it.
import sys, os, io, ast, csv, re, copy, json, types, datetime, contextlib, traceback
from decimal import Decimal
_made, _code, _signed, _files, _trying = types.ModuleType("words"), {}, {}, {}, []
class _Broke(BaseException): pass
def _inside(t): return re.fullmatch(r"(List|Map)<(.+)>", t)
def _column(t):
    """Every value in a column, as it stands in the file."""
    if t not in _files:
        f, c = t.split(".", 1)
        if not os.path.exists(f"{f}.csv"): raise LookupError(f"the type {t} means a column of {f}.csv, and there is no such file")
        with open(f"{f}.csv", newline="") as h: r = csv.DictReader(h); rows = list(r)
        if c not in (r.fieldnames or []): raise LookupError(f"{f}.csv has no column {c}. It has: {', '.join(r.fieldnames or [])}")
        _files[t] = [x[c] or "" for x in rows]
    return _files[t]
def _as(t, v, what, gives=False):
    """The value as its type, or why it is not one. Text is read in the type's written form, so a word can be called by hand."""
    no = lambda why="": TypeError(f"{what} must be {t}, not {v!r:.200}" + (f". {why}" if why else ""))
    m = _inside(t)
    if m or t == "Table":
        if isinstance(v, str):
            try: v = json.loads(v)
            except ValueError: raise no() from None
        if t == "Table" or m[1] == "List":
            if not isinstance(v, (list, tuple)): raise no("Give a list")
            return [_as(m[2], x, f"each item of {what}", gives) for x in v] if m else [_as("Map<Text>", x, f"each row of {what}", gives) for x in v]
        if not isinstance(v, dict): raise no("Give a dict")
        return {_as("Text", k, f"each key of {what}"): _as(m[2], x, f"each value of {what}", gives) for k, x in v.items()}
    if t == "Money":
        if isinstance(v, bool) or not isinstance(v, (int, float, str, Decimal)): raise no()
        if isinstance(v, str) and not re.fullmatch(r"\s*-?\d+(\.\d+)?\s*", v): raise no("Give a plain number, like 1234.50")
        d = Decimal(str(v).strip())
        if not d.is_finite() or d != d.quantize(Decimal("0.01")): raise no("Money is whole pennies. Round it first, by the rule that applies")
        return d.quantize(Decimal("0.01")) + 0
    if t in ("Int", "Count"):
        if isinstance(v, bool) or not isinstance(v, (int, str, Decimal)): raise no()
        try: n = int(v)
        except ValueError: raise no() from None
        if n != Decimal(str(v).strip()): raise no()
        if t == "Count" and n < 1: raise no("It must be 1 or more")
        return n
    if t == "Bool":
        if isinstance(v, str) and v in ("true", "false"): return v == "true"
        if not isinstance(v, bool): raise no()
        return v
    if t == "Date":
        if isinstance(v, datetime.datetime): return v.date()
        if isinstance(v, datetime.date): return v
        try: return datetime.date.fromisoformat(v.strip()) if re.fullmatch(r"\s*\d{4}-\d\d-\d\d\s*", v) else 1 / 0
        except (ValueError, AttributeError, TypeError, ZeroDivisionError): raise no("Give a date, or text like 2026-02-28") from None
    if isinstance(v, bool) or not isinstance(v, (str, int, Decimal)): raise no()
    v = str(v)
    if t.startswith('"'):
        if v not in json.loads("[" + t.replace('" | "', '", "') + "]"): raise no()
    elif t != "Text" and gives and v not in _column(t): raise no(f"That is not in the column")
    return v
def _written(t, v):
    """The one written form of a value. `run.rs` writes the same."""
    def flat(t, v):
        m = _inside(t)
        if t == "Table": return [flat("Map<Text>", x) for x in v]
        if m: return [flat(m[2], x) for x in v] if m[1] == "List" else {k: flat(m[2], v[k]) for k in sorted(v)}
        return f"{v:.2f}" if t == "Money" else v.isoformat() if t == "Date" else v
    x = flat(t, v); return x if isinstance(x, str) else json.dumps(x, ensure_ascii=False, separators=(",", ":"))
def _show(takes, given): return ", ".join(f"{n}={v!r:.300}" for n, v in zip(takes, given))
def _broken(sig, takes, given, result):
    """The first rule that is not true of this result, or None. A rule that cannot be worked out is not true."""
    for rule, code in zip(sig["always"], sig["compiled"]):
        try: good = eval(code, {"Decimal": Decimal, "date": datetime.date, "re": re, "words": _made, **copy.deepcopy(dict(zip(takes, given))), "result": copy.deepcopy(result)})
        except Exception as e: return f"{rule}   (working it out failed: {type(e).__name__}: {e})"
        if not good: return rule
def _bind(name, takes, args, named):
    """What each value is for, whether given in order or by name."""
    got = dict(zip(takes, args))
    if len(args) > len(takes) or set(named) & set(got) or {*got, *named} != set(takes): raise TypeError(f"words.{name} takes ({', '.join(takes)})")
    return [{**got, **named}[n] for n in takes]
def _same(a, b):
    try: return a == b or float(a) == float(b)
    except (ValueError, TypeError): return False
def _function(name, code):
    """Only what defines things, with a `def` of the word's own name. Anything else is a script."""
    body = ast.parse(code).body; plain = (ast.Import, ast.ImportFrom, ast.FunctionDef, ast.ClassDef, ast.Assign, ast.AnnAssign)
    return any(isinstance(n, ast.FunctionDef) and n.name == name for n in body) and all(isinstance(n, plain) or isinstance(n, ast.Expr) and isinstance(n.value, ast.Constant) or isinstance(n, ast.If) and "__name__" in ast.unparse(n.test) for n in body)
def _stop(name, args, x, a, y, b):
    sys.__stderr__.write(f"WORD DISAGREES: {name}\nGiven {args}, the first version {'failed: ' + x if x else 'printed ' + repr(a)[:300]} and the second {'failed: ' + y if y else 'printed ' + repr(b)[:300]}.\n")
    sys.__stderr__.flush(); os._exit(3)
def _word(name, takes, first, second, sig=None, easy=True):
    both, seen = [compile(c, f"words.{name}", "exec") for c in (first, second)], {}; _code[f"words.{name}"] = first.split("\n")
    def check(args):
        if len(args) != len(takes): raise TypeError(f"words.{name} takes {len(takes)} value(s) ({', '.join(takes)}), got {len(args)}")
    def run(code, args):
        was, out, why = sys.argv, io.StringIO(), None
        sys.argv = ["-c", *args]
        try:
            with contextlib.redirect_stdout(out): exec(code, {"__name__": "__main__"})
        except SystemExit as e: why = None if e.code in (None, 0) else f"stopped with {e.code}"
        except Exception as e: why = f"{type(e).__name__}: {e}"
        finally: sys.argv = was
        return out.getvalue().strip(), why
    def script(*args):
        args = tuple(str(a) for a in args); check(args); key = (args, os.getcwd())
        if key not in seen: seen[key] = run(both[0], args), run(both[1], args)
        (a, x), (b, y) = seen[key]
        if x and y: raise ValueError(f"words.{name}{args}: {x}")
        if easy and (x and not b or y and not a): return ""
        if x or y or a != b and not (easy and _same(a, b)): _stop(name, args, x, a, y, b)
        return a
    def value(i, args):
        if i not in seen: seen[i] = {"__name__": f"words.{name}"}; exec(both[i], seen[i])
        return seen[i][name](*args)
    def function(*args):
        check(args)
        if first == second: return value(0, args)
        got = []
        for i in (0, 1):
            try: got.append((value(i, args), None))
            except Exception as e: got.append((None, f"{type(e).__name__}: {e}"))
        (a, x), (b, y) = got
        if x and y: raise ValueError(f"words.{name}{args}: {x}")
        if x or y or not _same(a, b): _stop(name, args, x, a, y, b)
        return a
    def judged(*args, **named):
        """The result, as its type, with the first promise it breaks."""
        given = [_as(t, a, f"`{n}` of words.{name}") for n, t, a in zip(takes, sig["takes"], _bind(name, takes, args, named))]; kept = copy.deepcopy(given); out = function(*given)
        try: out = _as(sig["gives"], out, f"what words.{name} gives", True)
        except TypeError as e: return kept, out, str(e)
        return kept, out, _broken(sig, takes, kept, out)
    def signed(*args, **named):
        given, out, why = judged(*args, **named)
        if not why: return out
        why = f"WORD BROKE ITS RULE: {name}\nGiven {_show(takes, given)}, it gave {out!r:.300}. This must always be true of it, and is not: {why}\n"
        if _trying: raise _Broke(why)
        sys.__stderr__.write(why); sys.__stderr__.flush(); os._exit(3)
    if sig: sig["compiled"] = [compile(r, f"a rule of {name}", "eval") for r in sig["always"]]; _signed[name] = (takes, sig, judged)
    call = signed if sig else function if _function(name, first) and _function(name, second) else script
    call.__name__ = name; setattr(_made, name, call)
for _w in __import__("json").loads(sys.argv.pop(1)): _word(*_w)
def _say(name, *args):
    """A word with a signature, called by hand: it prints the written form of what it gives."""
    try: print(_written(_signed[name][1]["gives"], getattr(_made, name)(*args)))
    except Exception as e:
        for f in traceback.extract_tb(e.__traceback__):
            if f.filename in _code: print(f"{f.filename}, line {f.lineno}: {_code[f.filename][f.lineno - 1].strip()}")
        print(f"{type(e).__name__}: {e}"); sys.exit(1)
sys.modules["words"] = _made; _made._code, _made._say, _made._signed, _made._trying, _made._as, _made._written, _made._broken, _made._column, _made._show, _made._Broke = _code, _say, _signed, _trying, _as, _written, _broken, _column, _show, _Broke
exec(compile(sys.argv.pop(1), "<string>", "exec"), {"__name__": "__main__"})
