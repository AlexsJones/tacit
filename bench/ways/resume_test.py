"""Kill a run with no warning after every model turn in turn, resume it, and compare with one that was never interrupted. Uses a scripted stand-in for the model."""
import http.server, json, os, signal, subprocess, sys, tempfile, threading, time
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
def go(*a):
    p = subprocess.Popen([tacit, "run", prog, "--model", url, *a], stdout=subprocess.PIPE, stderr=subprocess.STDOUT); state["pid"] = p.pid; p.communicate(); return p.returncode
assert go("--out", f"{d}/whole.jsonl") == 0; whole = open(f"{d}/whole.jsonl").read(); assert '"name":"done","by":"measured"' in whole
for k in range(1, len(STEPS)):
    log = f"{d}/{k}.jsonl"; state.update(i=0, die_at=k); assert go("--out", log) == -9
    part = open(log).read(); assert whole.startswith(part) and part != whole
    work = f"{d}/work{k}"
    # nothing already asked is asked again: the stand-in carries on from step k
    assert state["i"] == k and go("--resume", log, "--work", work) == 0 and state["i"] == len(STEPS)
    assert open(log).read() == whole and "len(prices)\n" in open(f"{work}/calc.py").read()
    print(f"killed after turn {k}: resumed, recording identical, files identical, no turn repeated")
