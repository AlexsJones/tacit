"""Run words made by different workers on the same cases. No model is used, and the known answers only score the result at the end.
usage: cross.py CASES ANSWERS LOG..."""
import json, subprocess, sys, os
cases, answers, logs = sys.argv[1], sys.argv[2], sys.argv[3:]
def run(code, args, d):
    cmd = ["bwrap", "--ro-bind", "/usr", "/usr", "--symlink", "usr/lib64", "/lib64", "--symlink", "usr/lib", "/lib", "--symlink", "usr/bin", "/bin", "--proc", "/proc", "--dev", "/dev", "--ro-bind", os.path.abspath(d), "/w", "--chdir", "/w", "--unshare-all", "--die-with-parent", "--clearenv", "--setenv", "PATH", "/usr/bin", "python3", "-I", "-c", code, *args]
    try: r = subprocess.run(cmd, capture_output=True, text=True, timeout=20)
    except subprocess.TimeoutExpired: return "!timeout"
    return r.stdout.strip() if r.returncode == 0 else "!" + (r.stderr.strip().splitlines() or ["failed"])[-1][:80]
words = {}
for f in logs:
    a = b = None
    for l in open(f):
        e = json.loads(l)
        if e["event"] == "turn" and e["tool"] == "coin": a = e["args"]
        if e["event"] == "turn" and e["tool"] == "write_code": b = e["args"].get("code", "")
        if e["event"] == "coin": words[os.path.basename(f)] = (a["code"], b, a["examples"][0]["given"], a["says"])
for w, (_, _, g, says) in words.items(): print(w, g, "|", says[:420], "\n")
n = dict(cases=0, inside=0, across=0, wrong=0, caught_inside=0, caught_across=0)
for c in sorted(os.listdir(cases)):
    want = json.load(open(f"{answers}/{c}/want.json"))["answer"]
    out = {w: (run(a, g, f"{cases}/{c}"), run(b, g, f"{cases}/{c}")) for w, (a, b, g, _) in words.items()}
    across = len({o[0] for o in out.values()}) > 1
    for w, (x, y) in out.items():
        n["cases"] += 1; bad = x != want; n["wrong"] += bad; n["inside"] += x != y; n["caught_inside"] += bad and x != y; n["caught_across"] += bad and across
    n["across"] += across
    print(c, "want", want, " ".join(f"{w.split('.')[1]}:{x}{'' if x == y else '/' + y}{' ok' if x == want else ' WRONG'}" for w, (x, y) in out.items()), "| workers differ" if across else "| all the same")
print(n)
