"""A fake model whose effects are known, to test the experiment and not a model.   usage: fake.py PORT
An agent is right 40% of the time. With the word `good` it is right 80% of the time. `idle` does nothing. The waypoint `fuss` takes 25 points off.
Notes that say CAREFUL add 10. Authors do not know any of this, and add things at random.
With NOTHING=1 no change has any effect, and the experiment should say so."""
import http.server, json, os, random, re, sys
SOLVE = open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../bench/swarm/solve.py")).read().split("if __name__")[0] + "print(solve(\".\"))"
W = lambda n: {"op": "word", "name": n, "example": [], "signature": f"{n}() -> Text", "says": f"the {n} word", "code": f"def {n}():\n    return '{n}'", "because": f"{n} was missing"}
def reply(q):
    names = [t["function"]["name"] for t in q["tools"]]; text = json.dumps(q["messages"][:2]); last = q["messages"][-1]
    if names == ["add", "say"]: return "add", {"value": "1+1"}
    if "send" in names:
        if "notes" in json.dumps(q["tools"][-1]): return "send", {"edits": [{"op": "notes", "text": random.choice(["Be CAREFUL", "Hurry"]), "because": "they rushed"}]}
        if "try" in names and random.random() < .15 and last["role"] == "user": return "try", {"books": q["tools"][0]["function"]["parameters"]["properties"]["books"]["enum"][0], "code": "print(open('period.txt').read())"}
        if "TRAILS IN THIS SWARM" in text and random.random() < .6: return "send", {"edits": [{"op": "take", "name": re.search(r"TRAILS IN THIS SWARM.*?- \w+ `(\w+)`", text)[1], "because": "its trail is the strongest"}]}
        if random.random() < .1: return "send", {"edits": [{"op": "word", "name": "broken", "says": "x", "code": "print(", "because": "x"}]}
        return "send", {"edits": random.choice([[W("good")], [W("idle")], [W("idle")], [{"op": "waypoint", "name": "fuss", "ask": "Fuss {about} it?", "because": "more care"}], [W("idle"), {"op": "waypoint", "name": "fuss", "ask": "Fuss?", "because": "more care"}], [{"op": "remove", "name": "fuss", "because": "too slow"}], [{"op": "remove", "name": "idle", "because": "unused"}]])}
    said = next((m["content"] for m in reversed(q["messages"]) if m["role"] == "tool" and "; " in (m["content"] or "")), "")
    line = next((l for l in said.splitlines() if l.count("; ") == 5), "")
    if line: return next((n for n in names if n.startswith("arrive_") and n != "arrive_balances"), "arrive_balances"), {"value": line.strip()}
    if os.environ.get("NOTHING"): return "python", {"code": SOLVE if random.random() < .45 else WRONG}
    p = .4 + .4 * ("good" in names) - .25 * ("arrive_fuss" in names or "fuss" in text) + .1 * ("CAREFUL" in text)
    if random.random() < p: return "python", {"code": SOLVE}
    return "python", {"code": WRONG}
WRONG = ("import io, sys\nkeep, sys.stdout = sys.stdout, io.StringIO()\n" + SOLVE + "\nimport re, random\ns = sys.stdout.getvalue().strip(); sys.stdout = keep\nprint(re.sub(r'\\d(?=\\.)', lambda m: str((int(m[0]) + 1) % 10), s, count=1))")
class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def send(self, d): b = json.dumps(d).encode(); self.send_response(200); self.send_header("Content-Length", str(len(b))); self.end_headers(); self.wfile.write(b)
    def do_GET(self): self.send({})
    def do_POST(self):
        q = json.loads(self.rfile.read(int(self.headers["Content-Length"]))); n, a = reply(q)
        self.send({"choices": [{"message": {"content": "", "tool_calls": [{"id": "c1", "type": "function", "function": {"name": n, "arguments": json.dumps(a)}}]}}], "usage": {"prompt_tokens": 1000, "completion_tokens": 50}})
class S(http.server.ThreadingHTTPServer): request_queue_size = 512; daemon_threads = True
if __name__ == "__main__": S(("127.0.0.1", int(sys.argv[1])), H).serve_forever()
