# Words can be built from other words. `import words` gives each one as a function that returns what it prints.
# Both versions run every time. If they differ, everything stops there and then: code must not be able to hide it.
import sys, os, io, types, contextlib
_made = types.ModuleType("words")
def _same(a, b):
    try: return float(a) == float(b)
    except ValueError: return False
def _word(name, takes, first, second, easy=False):
    both, seen = [compile(c, name, "exec") for c in (first, second)], {}
    def run(code, args):
        was, out, why = sys.argv, io.StringIO(), None
        sys.argv = ["-c", *args]
        try:
            with contextlib.redirect_stdout(out): exec(code, {"__name__": "__main__"})
        except SystemExit as e: why = None if e.code in (None, 0) else f"stopped with {e.code}"
        except Exception as e: why = f"{type(e).__name__}: {e}"
        finally: sys.argv = was
        return out.getvalue().strip(), why
    def call(*args):
        args = tuple(str(a) for a in args)
        if len(args) != len(takes): raise TypeError(f"words.{name} takes {len(takes)} value(s) ({', '.join(takes)}), got {len(args)}")
        key = (args, os.getcwd())
        if key not in seen: seen[key] = run(both[0], args), run(both[1], args)
        (a, x), (b, y) = seen[key]
        if x and y: raise ValueError(f"words.{name}{args}: {x}")
        if easy and (x and not b or y and not a): return ""
        if x or y or a != b and not (easy and _same(a, b)):
            sys.__stderr__.write(f"WORD DISAGREES: {name}\nGiven {args}, the first version {'failed: ' + x if x else 'printed ' + repr(a[:300])} and the second {'failed: ' + y if y else 'printed ' + repr(b[:300])}.\n")
            sys.__stderr__.flush(); os._exit(3)
        return a
    call.__name__ = name; setattr(_made, name, call)
for _w in __import__("json").loads(sys.argv.pop(1)): _word(*_w)
sys.modules["words"] = _made
exec(compile(sys.argv.pop(1), "<string>", "exec"), {"__name__": "__main__"})
