"""Evolve a program's checks against the breaker. People's goals judge; the builder only sees training cases.
usage: evolve.py search|model OUT_DIR [TACIT_BINARY] [BUILDER_URL]"""
import collections, itertools, json, pathlib, re, subprocess, sys, time, urllib.request
root = pathlib.Path(__file__).resolve().parent.parent
how, out = sys.argv[1], pathlib.Path(sys.argv[2]); out.mkdir(parents=True, exist_ok=True)
T = sys.argv[3] if len(sys.argv) > 3 else root / "target/release/tacit"
URL = sys.argv[4] if len(sys.argv) > 4 else "http://127.0.0.1:8124"
CASES, WANT, GOALS = root / "bench/cases", root / "bench/goals", root / "bench/goals/incident.goal"
TRAIN, HELD = [f"{n:02}" for n in range(6)], [f"{n:02}" for n in range(6, 16)]
BELIEFS = ["component", "deploy", "owner"]
def sh(*a): return subprocess.run([T, *map(str, a)], capture_output=True, text=True)
def hunt(f, cases):
    p = sh("break", f, GOALS, "--cases", CASES, "--want", WANT, "--only", ",".join(cases))
    return json.loads(p.stdout) if p.returncode == 0 else {"error": p.stderr.strip()}
def mutate(f, edit, to):
    p = sh("mutate", f, json.dumps(edit))
    if p.returncode: return p.stderr.strip()
    to.write_text(p.stdout); return None
def gate(f, edit, before):
    """An edit is accepted only if it refuses no right answer, opens no hole elsewhere, and closes some here."""
    tmp = out / "try.tac"; b = edit.get("belief")
    err = mutate(f, edit, tmp)
    if err: return None, "refused by the compiler: " + err
    h = hunt(tmp, TRAIN)
    if "error" in h: return None, "failed to run: " + h["error"]
    strict = sum(v["too_strict"] for v in h.values())
    if strict: return None, f"refuses the right answer in {strict} training cases"
    if any(h[x]["holes"] > before[x]["holes"] for x in BELIEFS): return None, "lets through more wrong answers than before"
    if h[b]["holes"] >= before[b]["holes"]: return None, f"closes nothing: {h[b]['holes']} wrong answers still pass"
    return h, f"{before[b]['holes']} -> {h[b]['holes']} wrong answers pass"

data = {c: {n: (CASES / c / f"{n}.txt").read_text() for n in ["logs", "deploys", "config"]} for c in TRAIN}
want = {c: json.loads((WANT / f"{c}.json").read_text()) for c in TRAIN}
def search(belief):
    """Brute force over one small shape: mentions(first|last|all(grep(value, pattern)), belief)."""
    earlier = BELIEFS[:BELIEFS.index(belief)]
    for n in ["logs", "deploys", "config"]:
        words = [set(re.findall(r"[A-Za-z_]{3,}", data[c][n])) for c in TRAIN]
        common = sorted(set.intersection(*words) - {p for w in want.values() for v in w.values() for p in v.split("-")})
        pats = [f'"{w}"' for w in common] + earlier + [f'"{{{b}}}.{w}"' for b in earlier for w in common]
        for p, w in itertools.product(pats, ["{}", "first({})", "last({})"]):
            yield {"op": "replace_checks", "belief": belief, "check": f"mentions({w.format(f'grep(i.{n}, {p})')}, {belief})"}

GUIDE = """You improve the checks in a small program. A check must be true for the right answer and false for every wrong one.
Functions: grep(text, pattern) keeps matching lines. first(text) is the first line. last(text) is the last line. mentions(text, word) is true if the whole word is in the text. They nest.
Strings can include other values in braces, like "{component}.region".
Available values: i.logs, i.deploys, i.config, and beliefs committed earlier in the program. You cannot see the expected answers from inside a check.
Find what is special about the line the right answer comes from, and write a general rule, never a specific name."""
def propose(program, belief, h, tried, seed):
    ev = []
    for x in h[belief]["examples"][:3]:
        c, r = x["case"], x["right"]
        ev.append(f"Incident {c}: right answer {r!r}, but these wrong answers also pass: {x['wrong_but_passes']}. Earlier beliefs: { {b: want[c][b] for b in BELIEFS[:BELIEFS.index(belief)]} }")
        for n in data[c]:
            L = data[c][n].splitlines(); key = want[c]["component"]
            if n == "logs": L = [l for l in L if "ERROR" in l or "WARN" in l]
            elif n == "deploys": L = [l for l in L if key in l]
            else: L = [l for l in L if key in l]
            ev.append(f"  some lines of i.{n}:\n    " + "\n    ".join(L[:6]))
    body = {"temperature": 0.8, "seed": seed, "max_tokens": 500, "tool_choice": "required", "chat_template_kwargs": {"enable_thinking": False},
        "messages": [{"role": "system", "content": GUIDE}, {"role": "user", "content": f"Program:\n{program}\n\nThe check on `{belief}` is too weak.\n" + "\n".join(ev) + (("\n\nAlready tried:\n" + "\n".join(tried[-6:])) if tried else "") + f"\n\nPropose one better check for `{belief}`."}],
        "tools": [{"type": "function", "function": {"name": "edit", "description": "Replace the check.", "parameters": {"type": "object", "properties": {"because": {"type": "string", "description": "one sentence: what marks out the right line"}, "check": {"type": "string", "description": f"an expression such as mentions(grep(i.config, \"region\"), {belief})"}}, "required": ["because", "check"]}}}]}
    r = urllib.request.urlopen(urllib.request.Request(URL + "/v1/chat/completions", json.dumps(body).encode(), {"Content-Type": "application/json"}), timeout=300)
    try: a = json.loads(json.load(r)["choices"][0]["message"]["tool_calls"][0]["function"]["arguments"])
    except (KeyError, IndexError, TypeError, ValueError): return None
    return {"op": "replace_checks", "belief": belief, "check": str(a.get("check", "")), "because": str(a.get("because", ""))}

cur = out / "current.tac"; cur.write_text((root / "bench/weak.tac").read_text())
h = hunt(cur, TRAIN); log, t0, tries = [], time.time(), collections.Counter()
for b in BELIEFS:
    tried, seen = [], set()
    if how == "search":
        best = None
        for e in search(b):
            if h[b]["holes"] == 0: break
            tries[b] += 1
            nh, why = gate(cur, e, h)
            if nh and (best is None or nh[b]["holes"] < best[0][b]["holes"]): best = (nh, e, why)
            if best and best[0][b]["holes"] == 0: break
        if best: mutate(cur, best[1], out / "n.tac"); (out / "n.tac").replace(cur); h = best[0]; log.append({**best[1], "result": best[2]}); print(f"  {b}: {best[1]['check']}   {best[2]}   ({tries[b]} tried)", flush=True)
    else:
        for k in range(24):
            if h[b]["holes"] == 0: break
            e = propose(cur.read_text(), b, h, tried, 100 + k); tries[b] += 1
            if not e or e["check"] in seen: print(f"  {b} #{k+1} repeat  {e and e['check'][:90]}", flush=True); continue
            seen.add(e["check"]); nh, why = gate(cur, e, h); tried.append(f"{e['check']}  ->  {why}")
            print(f"  {b} #{k+1} {'ACCEPT' if nh else 'reject'}  {e['check'][:100]}   {why[:90]}", flush=True)
            log.append({**e, "accepted": bool(nh), "result": why})
            if nh: mutate(cur, e, out / "n.tac"); (out / "n.tac").replace(cur); h = nh
held = hunt(cur, HELD)
(out / "history.json").write_text(json.dumps({"how": how, "tries": tries, "seconds": time.time() - t0, "train": h, "held_out": held, "log": log}, indent=1))
print(f"{how}: {sum(tries.values())} proposals, {time.time()-t0:.0f}s")
for b in BELIEFS: print(f"  {b:10} held-out: {held[b]['holes']} wrong answers pass, {held[b]['too_strict']} right answers refused, of {held[b]['tried']} tried")
