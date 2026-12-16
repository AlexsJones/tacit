"""A fake model whose effects are known, to test the experiment and not a model.   usage: fake.py PORT
A worker knows exactly the house rules that its language tells it: a word called knows_RULE, or notes that say KNOWS RULE. One time in twelve it slips.
Authors add such a word, a useless one, or take one from a trail, at random. So we know what every language is worth, and the report has to say the same.
With NOTHING=1 no word or note has any effect, and the experiment should find nothing."""
import http.server, json, os, random, re, sys
here = os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0, f"{here}/../bench/house"); import messages, solve
SOLVE = open(f"{here}/../bench/house/solve.py").read().split("if __name__")[0]; GONE = [re.compile(".*".join(map(re.escape, re.split(r"\{n\}", s[1:])))) for v in messages.GONE.values() for s in v]
NAMES = {r: "knows_" + r.replace(" ", "_") for r in solve.ALL}; NOTHING = bool(os.environ.get("NOTHING"))
W = lambda n: {"op": "word", "name": n, "example": [], "signature": f"{n}() -> Text", "says": f"the word {n}", "code": f"def {n}():\n    return '{n}'", "because": f"{n} explains two months"}
def gone(text):
    """The invoices that customers say never arrived, from the messages in the prompt."""
    part = text.split('(the file "messages.csv")', 1)[-1].split("Open waypoints")[0]; return sorted({f"INV-{re.search(r'(?:INV-|invoice )?(\d{4,5})', l)[1]}" for l in part.splitlines() if re.search(r"\d{4},|^\d{4}-", l) and any(g.search(l) for g in GONE) for l in [l.split(",", 2)[-1]] if re.search(r"\d{4,5}", l)})
def reply(q):
    names = [t["function"]["name"] for t in q["tools"]]; text = "\n".join(str(m.get("content") or "") for m in q["messages"][:2]); last = q["messages"][-1]
    if names == ["add", "say"]: return "add", {"value": "1+1"}
    if "send" in names:
        if "Kept: " in str(last.get("content")) and last["role"] == "tool": return "done", {}
        rule = random.choice(list(NAMES))
        if "'notes'" in str(q["tools"]): return "send", {"edits": [{"op": "notes", "text": (text.split("THE NOTES NOW\n")[1].split("\n\nHOW FRESH")[0].replace("(none yet)", "") + f"\nKNOWS {rule}.").strip(), "because": "two months"}]}
        if "try" in names and random.random() < .2 and last["role"] == "user": return "try", {"month": "all", "code": SOLVE + "print(solve('.'))"}
        shown = [n for n, rest in re.findall(r"^- \w+ `(\w+)`, strength (.*)", text, re.M) if "in your language already" not in rest]
        if shown and random.random() < .6: return "send", {"edits": [{"op": "take", "name": n, "because": "its trail is strong"} for n in shown[:3]]}
        if random.random() < .1: return "send", {"edits": [{"op": "word", "name": "broken", "says": "x", "code": "print(", "because": "x"}]}
        return "send", {"edits": [W(random.choice([*NAMES.values(), "idle", "idle"]))]}
    if "arrive_missing" in names: return "arrive_missing", {"value": gone(text)}
    said = next((m["content"] for m in reversed(q["messages"]) if m["role"] == "tool" and "BALANCES {" in (m["content"] or "")), None)
    if said: return "arrive_balances", {"value": json.loads(re.search(r"BALANCES (\{.*\})", said)[1])}
    know = set(solve.ALL) if "An invoice of kind 30 does not count at all" in text or "close" in text and "every rule of the house" in str(q["tools"]) else set() if NOTHING else {r for r, n in NAMES.items() if n in text or n in names or f"KNOWS {r}." in text}
    slip = random.random() < 1 / 12; return "python", {"code": SOLVE + f"import json\nz = solve('.', {gone(text)!r}, {sorted(know)!r})\nif {slip}: z[sorted(z)[0]] += 1\nprint('BALANCES ' + json.dumps({{c: f'{{v / 100:.2f}}' for c, v in z.items()}}))"}
class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def send(self, d): b = json.dumps(d).encode(); self.send_response(200); self.send_header("Content-Length", str(len(b))); self.end_headers(); self.wfile.write(b)
    def do_GET(self): self.send({})
    def do_POST(self):
        q = json.loads(self.rfile.read(int(self.headers["Content-Length"]))); n, a = reply(q)
        self.send({"choices": [{"message": {"content": "", "tool_calls": [{"id": "c1", "type": "function", "function": {"name": n, "arguments": json.dumps(a)}}]}}], "usage": {"prompt_tokens": 1000, "completion_tokens": 50}})
class S(http.server.ThreadingHTTPServer): request_queue_size = 512; daemon_threads = True
if __name__ == "__main__": S(("127.0.0.1", int(sys.argv[1])), H).serve_forever()
