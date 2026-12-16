# Words can be built from other words. `import words` gives each one as a function.
# A word written as a Python function gives back its value, as any function would. A word written as a script gives back what it prints.
# Where a word has two versions, both run every time. If they differ, everything stops there and then: code must not be able to hide it.
import sys, os, io, ast, types, contextlib
_made, _code = types.ModuleType("words"), {}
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
def _word(name, takes, first, second, easy=True):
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
    call = function if _function(name, first) and _function(name, second) else script
    call.__name__ = name; setattr(_made, name, call)
for _w in __import__("json").loads(sys.argv.pop(1)): _word(*_w)
sys.modules["words"] = _made; _made._code = _code
exec(compile(sys.argv.pop(1), "<string>", "exec"), {"__name__": "__main__"})
