#!/usr/bin/env python3
"""Kill anywhere.

Runs a Tacit program as a real process against a stand-in for the model, stops it at
random moments, carries on from the recording, and compares the end with a run that
nobody stopped. No model is used. Standard library only; run with `python3 -I`.

Two kinds of moment:
  kill  the whole process tree gets SIGKILL at a random time, as when a machine dies.
        A third of the trials are killed a second time, while carrying on.
  cut   the recording is cut at a random byte, as a write that never finished would
        leave it, and the run carries on from that.

    python3 -I bets/29-kill-anywhere/rig.py look              one run of each program, nobody stops it
    python3 -I bets/29-kill-anywhere/rig.py run OUT [KILLS CUTS]   the bet (35 kills and 15 cuts a program)
"""
import hashlib, json, os, random, shutil, signal, subprocess, sys, threading, time
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent.parent
TACIT = ROOT / "target/release/tacit"
FIX = 'use fix {"old": "(len(prices) - 1)", "new": "len(prices)"}'

# name: program, data folder (None: the program's own), does it have tools, and what the stand-in says, in order.
# The replies are those of the programs' own tests, so every run meets refusals as well as answers.
PROGRAMS = {
    "incident": ("examples/incident.tac", None, False,
                 ["search i.logs: ERROR", "ledger-db", "search i.deploys: ledger-db", "d-1002", "search i.config: ledger-db", "team-ledger"]),
    "loops": ("examples/loops.tac", None, False, ["hardware", "accounts", "hardware", "true"]),
    "repair": ("examples/repair/repair.tac", None, True,
               ["arrive failing: test_total", "arrive failing: average", "arrive failing: test_average", "arrive fault: mean", "arrive fault: average", FIX]),
    "doubt": ("bets/29-kill-anywhere/doubt.tac", "examples/repair", True,
              ["arrive fault: total", 'use fix {"old": "s = 0", "new": "s = 5"}', 'use fix {"old": "s + p", "new": "s - p"}',
               "arrive fault: total", "arrive fault: average", FIX]),
}
# Programs with a goal block (2026-12-20), run with ONLY=diagnosed,mend. Not part of the 200 moments of the bet.
GOALS = {
    "diagnosed": ("examples/diagnosed.tac", None, False,
                  ["arrive component: checkout", "arrive component: ledger-db", "arrive deploy: d-1001", "arrive deploy: d-1002", "arrive owner: team-ledger"]),
    # not reached in 12 steps, so the goal is undone and the files are put back
    "mend": ("bets/29-kill-anywhere/mend.tac", "examples/repair", True,
             ["arrive failing: test_average", "arrive fault: average", 'use fix {"old": "s = 0", "new": "s = 5"}', "open r.source", "open r.report",
              "search r.source: def", "search r.report: FAILED", "open r.source", "open r.report", "search r.source: return", "search r.source: s", "search r.report: test"]),
}
ALL = {**PROGRAMS, **GOALS}


def chosen():
    only = [n for n in os.environ.get("ONLY", "").split(",") if n]
    return [(n, ALL[n]) for n in only] if only else list(PROGRAMS.items())


def to_call(s):
    """The same reading of a scripted reply as `Model::Script` in src/model.rs."""
    if s.startswith("open "): return "open", {"name": s[5:]}
    if s.startswith("search ") and ": " in s: n, p = s[7:].split(": ", 1); return "search", {"name": n, "pattern": p}
    if s.startswith("arrive ") and ": " in s: n, v = s[7:].split(": ", 1); return f"arrive_{n}", {"value": v}
    if s.startswith("use "): n, _, a = s[4:].partition(" "); return n, json.loads(a or "{}")
    return "answer", {"value": s}


class StandIn:
    """Answers like a model server. The same request always gets the same reply, so a question
    asked again after a kill is answered as before; a new request gets the next reply of the script."""
    def __init__(self, delay): self.delay, self.lock, self.trials, self.scripts = delay, threading.Lock(), {}, {}

    def reply(self, trial, body):
        script = self.scripts[trial]
        key = hashlib.sha256(json.dumps([body.get("messages"), body.get("tools"), body.get("max_tokens")], sort_keys=True).encode()).hexdigest()
        with self.lock:
            t = self.trials.setdefault(trial, {"seen": {}, "calls": 0})
            t["calls"] += 1
            i = t["seen"].setdefault(key, len(t["seen"]))
        if i >= len(script): return {"error": {"message": f"the script has only {len(script)} replies"}}
        name, args = to_call(script[i])
        offered = [x["function"]["name"] for x in body.get("tools") or []]
        if name not in offered: return {"error": {"message": f"scripted reply {i} wants `{name}`; on offer: {offered}"}}
        time.sleep(self.delay)
        a = json.dumps(args)
        return {"choices": [{"message": {"role": "assistant", "content": "", "tool_calls": [{"id": "c0", "type": "function", "function": {"name": name, "arguments": a}}]}}],
                "usage": {"prompt_tokens": len(json.dumps(body.get("messages"))) // 4, "completion_tokens": len(a) // 4, "prompt_tokens_details": {"cached_tokens": 0}}}

    def serve(self):
        me = self

        class H(BaseHTTPRequestHandler):
            def log_message(self, *a): pass

            def send(self, v):
                b = json.dumps(v).encode()
                try:
                    self.send_response(200); self.send_header("Content-Type", "application/json"); self.send_header("Content-Length", str(len(b))); self.end_headers(); self.wfile.write(b)
                except OSError: pass  # whoever asked was killed

            def do_GET(self): self.send({"data": [{"id": "stand-in"}]})

            def do_POST(self):
                trial = self.path.split("/")[2]
                body = json.loads(self.rfile.read(int(self.headers.get("Content-Length", 0))))
                self.send(me.reply(trial, body))

        srv = ThreadingHTTPServer(("127.0.0.1", 0), H); srv.daemon_threads = True
        threading.Thread(target=srv.serve_forever, daemon=True).start()
        return f"http://127.0.0.1:{srv.server_address[1]}"


def start(name, url, log, work, errs):
    prog, data, tools, _ = ALL[name]
    cmd = [str(TACIT), "run", prog, "--model", url, "--resume" if log.exists() else "--out", str(log)]
    if tools: cmd += ["--work", str(work)]
    if data: cmd += ["--data", data]
    return subprocess.Popen(cmd, cwd=ROOT, stdout=subprocess.DEVNULL, stderr=open(errs, "ab"), start_new_session=True)


def descendants(pid):
    out, stack = [], [pid]
    while stack:
        p = stack.pop()
        try:
            for t in os.listdir(f"/proc/{p}/task"):
                kids = [int(x) for x in open(f"/proc/{p}/task/{t}/children").read().split()]
                out += kids; stack += kids
        except OSError: pass
    return out


def kill_tree(pid):
    """Stop everything first, so that nothing new is born, then kill it all at once."""
    def sig(p, s):
        try: os.kill(p, s)
        except ProcessLookupError: pass
    sig(pid, signal.SIGSTOP)
    kids = descendants(pid)
    for k in kids: sig(k, signal.SIGSTOP)
    kids = sorted(set(kids + descendants(pid)))
    names = []
    for k in kids:
        try: names.append(open(f"/proc/{k}/comm").read().strip())
        except OSError: pass
    for p in [pid] + kids: sig(p, signal.SIGKILL)
    return "model" if "curl" in names else "tool" if names else "tacit"


def recording(path):
    """Every event as text, without the one field that is a time."""
    out = []
    for line in open(path, errors="replace").read().splitlines():
        try: e = json.loads(line); e.pop("ms", None); out.append(json.dumps(e, sort_keys=True))
        except ValueError: out.append("NOT AN EVENT: " + line[:80])
    return out


def files(folder):
    return {str(p.relative_to(folder)): p.read_bytes() for p in sorted(Path(folder).rglob("*")) if p.is_file() and "__pycache__" not in p.parts}


def whole(name, url, out, trial):
    """One run that nobody stops. Returns how long it took."""
    log, work = out / f"{trial}.log", out / f"{trial}.work"
    began = time.time()
    code = start(name, url, log, work, out / f"{trial}.err").wait(timeout=300)
    return time.time() - began, code


def trial_kill(name, url, out, trial, rng, span, kills_wanted):
    log, n, kills, code = out / f"{trial}.log", 0, [], None
    while True:
        work = out / f"{trial}.work{n}"; n += 1
        p = start(name, url, log, work, out / f"{trial}.err")
        if len(kills) < kills_wanted:
            try: code = p.wait(timeout=rng.uniform(0, span))
            except subprocess.TimeoutExpired:
                had = len(recording(log)) if log.exists() else -1
                where = kill_tree(p.pid); p.wait()
                kills.append({"where": where, "events_kept": had, "while": "carrying on" if kills else "first run"})
                continue
        else: code = p.wait(timeout=300)
        return kills, code, work


def trial_cut(name, url, out, trial, rng, ref_bytes):
    log, work = out / f"{trial}.log", out / f"{trial}.work0"
    at = rng.randrange(0, len(ref_bytes))
    log.write_bytes(ref_bytes[:at])
    code = start(name, url, log, work, out / f"{trial}.err").wait(timeout=300)
    return {"at_byte": at, "of": len(ref_bytes), "events_kept": sum(1 for l in ref_bytes[:at].split(b"\n")[:-1] if l)}, code, work


def bet(out, kills_each, cuts_each):
    out = Path(out); out.mkdir(parents=True, exist_ok=False)
    # How long the stand-in takes to answer. The bet used 0.05 s; with DELAY=0 more kills land in tools and in Tacit itself.
    stand = StandIn(float(os.environ.get("DELAY", "0.05"))); base = stand.serve()
    results, lines = open(out / "results.jsonl", "w"), []
    total = {"moments": 0, "same": 0}
    for name, (prog, data, tools, script) in chosen():
        rng, d = random.Random(f"kill-anywhere-{name}"), out / name
        d.mkdir()

        def url(t): stand.scripts[t] = script; return f"{base}/t/{t}"
        span, code0 = whole(name, url(f"{name}-ref"), d, "ref")
        ref_log, ref_files, ref_calls = recording(d / "ref.log"), files(d / "ref.work") if tools else {}, stand.trials[f"{name}-ref"]["calls"]
        ref_bytes = (d / "ref.log").read_bytes()
        # A cut starts from a recording the stand-in never saw being made. It has to answer the
        # questions of that run as it did then, or the next one gets the wrong reply of the script.
        ref_seen = dict(stand.trials[f"{name}-ref"]["seen"])
        if code0 != 0 or ref_log[-1:] == [] or stand.trials[f"{name}-ref"]["calls"] != len(script):
            sys.exit(f"{name}: the run that nobody stops did not go as scripted (exit {code0}, {ref_calls} of {len(script)} replies used). See {d}/ref.err")
        tally = {"kill": [0, 0], "cut": [0, 0], "where": {}, "extra_calls": {}, "finished_first": 0}
        t = 0

        def judge(kind, what, code, work, tid):
            same_log = (d / f"{tid}.log").exists() and recording(d / f"{tid}.log") == ref_log
            same_files = (files(work) == ref_files) if tools else True
            calls = stand.trials.get(f"{name}-{tid}", {"calls": 0})["calls"]
            moments = len(what) if kind == "kill" else 1
            ok = same_log and same_files and code == code0
            tally[kind][0] += moments; tally[kind][1] += moments if ok else 0
            if kind == "kill": tally["extra_calls"][calls - ref_calls] = tally["extra_calls"].get(calls - ref_calls, 0) + 1
            results.write(json.dumps({"program": name, "trial": tid, "kind": kind, "what": what, "same_recording": same_log, "same_files": same_files, "exit": code, "model_calls": calls, "of": ref_calls}) + "\n"); results.flush()
            if ok:  # keep only what went wrong
                for f in d.glob(f"{tid}.*"): shutil.rmtree(f) if f.is_dir() else f.unlink()

        while tally["kill"][0] < kills_each:
            t += 1; tid = f"k{t}"
            wanted = min(2 if t % 3 == 0 else 1, kills_each - tally["kill"][0])
            kills, code, work = trial_kill(name, url(f"{name}-{tid}"), d, tid, rng, span, wanted)
            if not kills:  # it finished before the moment came
                tally["finished_first"] += 1
                for f in d.glob(f"{tid}.*"): shutil.rmtree(f) if f.is_dir() else f.unlink()
                continue
            for k in kills: tally["where"][k["where"]] = tally["where"].get(k["where"], 0) + 1
            judge("kill", kills, code, work, tid)
        for c in range(1, cuts_each + 1):
            tid = f"c{c}"
            stand.trials[f"{name}-{tid}"] = {"seen": dict(ref_seen), "calls": 0}
            cut, code, work = trial_cut(name, url(f"{name}-{tid}"), d, tid, rng, ref_bytes)
            judge("cut", cut, code, work, tid)
        k, c = tally["kill"], tally["cut"]
        total["moments"] += k[0] + c[0]; total["same"] += k[1] + c[1]
        lines.append(f"{name:9s} one run {span:5.2f} s, {ref_calls} model calls, {len(ref_log)} events | kills {k[1]} of {k[0]} the same (in tacit {tally['where'].get('tacit', 0)}, in a tool {tally['where'].get('tool', 0)}, waiting for the model {tally['where'].get('model', 0)}) | cuts {c[1]} of {c[0]} the same | model calls asked again, per kill trial: {dict(sorted(tally['extra_calls'].items()))}")
        print(lines[-1], flush=True)
    lines.append(f"\nThe same recording and the same files as a run nobody stopped: {total['same']} of {total['moments']} moments.")
    print(lines[-1])
    (out / "summary.txt").write_text("\n".join(lines) + "\n")
    return total["same"] == total["moments"]


def look():
    stand = StandIn(0.0); base = stand.serve()
    out = Path(os.environ.get("TMPDIR", "/tmp")) / f"tacit-kill-look-{os.getpid()}"; out.mkdir()
    for name, (prog, data, tools, script) in chosen():
        stand.scripts[name] = script
        span, code = whole(name, f"{base}/t/{name}", out, name)
        log = recording(out / f"{name}.log") if (out / f"{name}.log").exists() else []
        print(f"{name}: exit {code}, {span:.2f} s, {stand.trials.get(name, {'calls': 0})['calls']} of {len(script)} replies used, {len(log)} events, last: {log[-1][:150] if log else 'nothing'}")
        err = (out / f"{name}.err").read_text().strip()
        if err: print("   stderr:", err[:400])
    print("kept in", out)


if __name__ == "__main__":
    a = sys.argv[1:]
    if a[:1] == ["look"]: look()
    elif a[:1] == ["run"] and len(a) >= 2: sys.exit(0 if bet(a[1], int(a[2]) if len(a) > 2 else 35, int(a[3]) if len(a) > 3 else 15) else 1)
    else: sys.exit(__doc__)
