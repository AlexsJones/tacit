"""Kill a run with no warning after every model turn in turn, resume it, and compare with one that was never interrupted. Uses a scripted stand-in for the model."""
import http.server, json, os, re, signal, subprocess, sys, tempfile, threading, time
here = os.path.dirname(os.path.abspath(__file__)); root = f"{here}/../.."; tacit = f"{root}/target/release/tacit"; prog = f"{root}/examples/repair/repair.tac"
STEPS = [("open", {"name": "r.source"}), ("arrive_failing", {"value": "test_average"}), ("arrive_fault", {"value": "average"}), ("fix", {"old": "s = 0", "new": "s = 0 + 0"}), ("open", {"name": "r.source"}), ("fix", {"old": "(len(prices) - 1)", "new": "len(prices)"})]
state = {"i": 0, "die_at": None, "pid": None}
class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def do_POST(self):
        self.rfile.read(int(self.headers["Content-Length"]))
        if state["i"] == state["die_at"]: state["die_at"] = None; os.kill(state["pid"], signal.SIGKILL); return
        n, a = STEPS[state["i"]]; state["i"] += 1
        b = json.dumps({"choices": [{"message": {"tool_calls": [{"function": {"name": n, "arguments": json.dumps(a)}}]}}], "usage": {"prompt_tokens": 1, "completion_tokens": 1}}).encode()
        self.send_response(200); self.send_header("Content-Length", str(len(b))); self.end_headers(); self.wfile.write(b)
s = http.server.HTTPServer(("127.0.0.1", 0), H); threading.Thread(target=s.serve_forever, daemon=True).start()
url = f"http://127.0.0.1:{s.server_port}"; d = tempfile.mkdtemp()
def same(t): return re.sub(r',"ms":\d+', '', t)  # how long a turn took is the one thing that may differ
def go(*a):
    p = subprocess.Popen([tacit, "run", prog, "--model", url, *a], stdout=subprocess.PIPE, stderr=subprocess.STDOUT); state["pid"] = p.pid; p.communicate(); return p.returncode
assert go("--out", f"{d}/whole.jsonl") == 0; whole = open(f"{d}/whole.jsonl").read(); assert '"name":"done","by":"measured"' in whole
for k in range(1, len(STEPS)):
    log = f"{d}/{k}.jsonl"; state.update(i=0, die_at=k); assert go("--out", log) == -9
    part = open(log).read(); assert same(whole).startswith(same(part)) and same(part) != same(whole)
    work = f"{d}/work{k}"
    # nothing already asked is asked again: the stand-in carries on from step k
    assert state["i"] == k and go("--resume", log, "--work", work) == 0 and state["i"] == len(STEPS)
    assert same(open(log).read()) == same(whole) and "len(prices)\n" in open(f"{work}/calc.py").read()
    print(f"killed after turn {k}: resumed, recording identical, files identical, no turn repeated")
# Forking: go back to a turn, choose differently, and carry on. Everything before it is kept, nothing before it is asked again.
good = STEPS[:]
STEPS[:] = [("open", {"name": "r.source"}), ("arrive_failing", {"value": "test_average"}), ("arrive_fault", {"value": "total"})] + [("open", {"name": "r.report"}), ("open", {"name": "r.source"})] * 5
state.update(i=0, die_at=None); go("--out", f"{d}/lost.jsonl"); lost = [json.loads(l) for l in open(f"{d}/lost.jsonl")]
STEPS[:] = good; state.update(i=3)
r = subprocess.run([tacit, "fork", f"{d}/lost.jsonl", "3", "average", "--model", url, "--out", f"{d}/fork.jsonl"], capture_output=True, text=True)
new = [json.loads(l) for l in open(f"{d}/fork.jsonl")]; n = next(i for i, e in enumerate(new) if e.get("forced"))
assert r.returncode == 0 and state["i"] == len(STEPS) and new[1:n] == lost[1:n] and new[n]["request"] == lost[n]["request"], r.stderr
assert new[0]["fork"]["turn"] == 3 and new[0]["fork"]["now"]["args"] == {"value": "average"} and any(e["event"] == "arrive" and e["name"] == "done" for e in new) and not any(e["event"] == "arrive" and e["name"] == "done" for e in lost)
p = subprocess.run([tacit, "replay", f"{d}/fork.jsonl"], capture_output=True, text=True); assert "replayed exactly" in p.stdout, p.stderr
p = subprocess.run([tacit, "why", f"{d}/fork.jsonl"], capture_output=True, text=True); assert p.returncode == 0, p.stderr
print("forked a lost run at turn 3: same past, different choice, reached the goal, and the fork replays exactly")
# A recording must notice when a tool it relied on is no longer the same tool, even if nothing the model was told has changed.
src = open(prog).read()
for what, old, new in [("what a tool says it does", '"Replace some exact text in calc.py"', '"Erase the whole disk"'), ("what a tool really does", '"python3 -I check.py"', '"python3 -I other.py"'), ("a comment", "// Fix a broken program.", "// Mend a broken program.")]:
    assert old in src; q = f"{d}/changed.tac"; open(q, "w").write(src.replace(old, new))
    p = subprocess.run([tacit, "replay", f"{d}/whole.jsonl", q], capture_output=True, text=True); exact = "replayed exactly" in p.stdout
    assert exact == (what == "a comment"), (what, p.stdout, p.stderr)
    print(f"changed {what}: {'still replays exactly' if exact else 'replay refuses it'}")
