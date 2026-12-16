"""What happened in some runs, one line a turn.   usage: look.py [WIDTH] LOG..."""
import json, sys
a = sys.argv[1:]; w = int(a.pop(0)) if a[0].isdigit() else 160
for f in a:
    print("--", f)
    for l in open(f):
        e = json.loads(l); k = e["event"]
        if k == "turn" and e["tool"] == "coin": x = e["args"]; print("  coin", x.get("name"), x.get("takes"), "|", str(x.get("says"))[:w], "|", str(x.get("examples"))[:w])
        elif k == "turn" and e["tool"] != "write_code": print(" ", e["tool"], str(e["args"])[:w].replace("\\n", "/"))
        elif k == "act": print("     ->", e["ok"], e["output"][:w].replace("\n", " / "))
        elif k == "commit": print("   ==", str(e["value"])[:w], e["ok"], e["failed"])
        elif k in ("refused word", "coin", "dropped word"): print("   **", k, e["name"], "|", e.get("why", "")[:w * 2].replace("\n", " / "))
