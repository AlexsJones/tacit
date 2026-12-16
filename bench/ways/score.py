"""Judge one recording against answers no program can see."""
import json, os, subprocess
BOX = "bwrap --ro-bind /usr /usr --symlink usr/bin /bin --symlink usr/lib64 /lib64 --symlink usr/lib /lib --proc /proc --dev /dev --tmpfs /tmp --unshare-all --die-with-parent --clearenv --setenv PATH /usr/bin".split()
def score(kind, case, log, base, tmp):
    """right, wrong (the program accepted it and it is not so), or stopped (it never arrived)"""
    ev = [json.loads(l) for l in open(log)]
    goal = {"repair": "done", "reconcile": "owed", "diagnose": "owner"}[kind]
    arrived = any(e["event"] == "arrive" and e["name"] == goal for e in ev)
    cost = {"turns": sum(e["event"] == "turn" for e in ev), "tokens": sum(e.get("prompt", 0) + e.get("output", 0) for e in ev if e["event"] == "turn"), "legs": sum(e["event"] == "arrive" for e in ev)}
    if not arrived: return "stopped", cost
    a = f"{base}/answers/{kind}/{case}"
    if kind == "repair":
        code = final(ev)
        d = tmp; os.makedirs(d, exist_ok=True); open(f"{d}/code_under_test.py", "w").write(code); open(f"{d}/hidden.py", "w").write(open(f"{a}/hidden.py").read())
        ok = "all passed" in subprocess.run([*BOX, "--ro-bind", d, "/work", "--chdir", "/work", "timeout", "20", "python3", "-I", "hidden.py"], capture_output=True, text=True).stdout
    else:
        got = [e for e in ev if e["event"] == "commit" and e["name"] == goal and e["ok"]][-1]["value"]
        ok = got == json.load(open(f"{a}/want.json"))["answer"]
    return "right" if ok else "wrong", cost
def final(ev):
    """the repaired file as the run left it, or None if nothing was changed"""
    c = [e["wrote"]["code_under_test.py"] for e in ev if e["event"] == "act" and e["wrote"]]
    return c[-1] if c else None
