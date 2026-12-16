"""Show how a run grew its language.   usage: words.py LOG..."""
import json, sys
for f in sys.argv[1:]:
    print(f"-- {f}"); made = {}
    for l in open(f):
        e = json.loads(l); k = e["event"]
        if k == "turn" and e["tool"] not in ("coin", "write_code", "open", "search"): print("  ", e["tool"], str(e["args"])[:130])
        if k == "refused word": print("   refused:", e["name"], "|", e["why"][:260].replace("\n", " / "))
        if k == "coin": print("   ** NEW WORD", e["name"], "| because:", e["because"][:170])
        if k == "dropped word": print("   ** DROPPED", e["name"], "|", e["why"][:200].replace("\n", " / "))
        if k == "commit": print("   ==", e["value"], "accepted" if e["ok"] else f"refused {e['failed']}")
    n = [json.loads(l) for l in open(f)]; print("   turns", sum(e["event"] == "turn" for e in n), " tokens", sum(e.get("prompt", 0) + e.get("output", 0) for e in n if e["event"] == "turn"))
