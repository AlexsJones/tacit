# How close each finished growing run came: every full answer printed on the way, who wrote it, and what became of it.
import json, glob, sys
src = open("bench/swarm/swarm.py").read(); ns = {}
exec("import json,os,re\n" + src[src.index("def events("):src.index("def cut(")] + src[src.index("def read("):src.index("def mark(")], ns)
out = sys.argv[1]; pilot = "pilot" in out
for f in sorted(glob.glob(f"{out}/grow/*/*.jsonl")):
    ev = ns["events"](f)
    if not ev or ev[-1]["event"] != "end": continue
    w, n = f.split("/")[-2], f.split("/")[-1][:3]; b = int(n[0]) - 1
    book = f"{out}/pilot/w{w[1]}-{b}" if pilot else f"{out}/train/" + (f"w{b}-0" if w == "lone" else f"w{w[1]}-{b}")
    want = ns["read"](open(book + ".want").read()); who, rows = "", []
    for e in ev:
        if e["event"] == "turn": who = "second" if e["tool"] == "write_code" else "first" if e["tool"] == "coin" else "in use"
        if e["event"] == "act" and e["ok"] and e["key"][0] == "month_end":
            got = ns["read"](e["output"])
            if len(got) >= 5: rows.append((who, sum(got.get(c) == v for c, v in want.items())))
        if e["event"] == "coin" and e["name"] == "month_end": rows.append("GOT IN")
        if e["event"] == "refused word" and e["name"] == "month_end": rows.append("refused")
    print(w, n, "|", " ".join(r if isinstance(r, str) else f"{r[0]}:{r[1]}/{len(want)}" for r in rows))
