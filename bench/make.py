"""Generate incidents with a known answer and planted decoys. usage: make.py OUT COUNT [FIRST_SEED] [ANSWERS_DIR]
With ANSWERS_DIR the answers go there, out of reach of any program."""
import json, pathlib, random, sys
NAMES = ["ledger-db","checkout","cart-api","search-index","auth-gate","image-cdn","price-engine","mail-relay","stock-sync","fraud-score","session-store","tax-calc"]
WHY = ["connection pool exhausted","certificate expired","disk quota exceeded","schema mismatch on read","thread pool saturated"]
out, count = pathlib.Path(sys.argv[1]), int(sys.argv[2])
first = int(sys.argv[3]) if len(sys.argv) > 3 else 1000
answers = pathlib.Path(sys.argv[4]) if len(sys.argv) > 4 else None
for n in range(count):
    r = random.Random(first + n); names = NAMES[:]; r.shuffle(names)
    root, victims = names[0], names[1:4]
    t = lambda m: f"{9 + m // 60:02}:{m % 60:02}"
    start = r.randint(150, 260)
    logs = []
    for m in range(400):
        if m == start: logs.append(f"{t(m)} ERROR {root} {r.choice(WHY)}")
        elif m > start + 3 and r.random() < .22: logs.append(f"{t(m)} ERROR {r.choice(victims)} upstream timeout after {r.randint(900, 5000)}ms")
        elif r.random() < .05: logs.append(f"{t(m)} WARN {r.choice(names[4:])} slow response {r.randint(400, 900)}ms")
        else: logs.append(f"{t(m)} INFO {r.choice(names)} handled request id={r.randint(10**6, 10**7)} in {r.randint(2, 90)}ms")
    ids = r.sample(range(1000, 9999), 60); deps = []
    for k, i in enumerate(ids): deps.append([k * 4, f"d-{i}", r.choice(names[1:])])
    for k in sorted(r.sample(range(5, 40), 2)): deps[k][2] = root
    last = [d for d in deps if d[2] == root][-1][1]
    teams = [f"team-{x}" for x in ["amber","birch","cobalt","delta","ember","fjord","grove","harbor","iris","jade","kestrel","lumen"]]; r.shuffle(teams)
    conf = []
    for c, team in zip(names, teams):
        conf += [f"{c}.pool_max = {r.randint(10, 90)}", f"{c}.timeout_ms = {r.randint(200, 5000)}", f"{c}.owner = {team}", f"{c}.region = eu-{r.randint(1, 3)}", f"{c}.replicas = {r.randint(1, 9)}"]
    r.shuffle(conf)
    d = out / f"{n:02}"; d.mkdir(parents=True, exist_ok=True)
    (d / "logs.txt").write_text("\n".join(logs)); (d / "config.txt").write_text("\n".join(conf))
    (d / "deploys.txt").write_text("\n".join(f"{t(m)} {i} {c} rollout by {r.choice(['ana','bo','cy','dee'])}" for m, i, c in deps))
    (d / "runbook.txt").write_text("\n".join(f"Step {k}: if {r.choice(names)} is degraded, page {r.choice(teams)} and check dashboard {r.randint(1, 40)}." for k in range(120)))
    (d / "metrics.txt").write_text("\n".join(f"{t(k)} {r.choice(names)} p99={r.randint(20, 900)}ms rps={r.randint(5, 900)}" for k in range(200)))
    if answers: answers.mkdir(parents=True, exist_ok=True)
    (answers / f"{n:02}.json" if answers else d / "truth.json").write_text(json.dumps({"component": root, "deploy": last, "owner": teams[0]}))
