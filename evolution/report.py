"""Writes what people need to read, applies PLAN.md to it, and packs what is worth sending back. No model."""
import json, os, re, shutil, socket, tarfile, time
pct = lambda x: f"{x:.0%}"; num = lambda x: f"{x:,.0f}" if x else "none right"; S = lambda n, w: f"{n} {w}" + ("" if n == 1 else "s")
NAME = {"base": "Template: the goal and nothing else", "perfect-tacit": "Perfect Tacit, by hand", "perfect-word": "Perfect word alone, by hand", "perfect-notes": "Perfect notes, by hand", "perfect-notes-code": "Perfect notes with code, by hand"}
SHORT = {"kind 30": "kind 30", "kind 40": "kind 40", "early": "paid early", "carried": "carried over", "small": "under £1", "rate": "which rate", "missing": "never arrived"}
def cell(v): return f"{v[0] / v[1]:.0%}" if v[1] else "–"
def grid(rows, rules): return "| | " + " | ".join(SHORT[r] for r in rules) + " |\n|---|" + "---|" * len(rules) + "\n" + "\n".join(f"| {n} | " + " | ".join(("**" + cell(z[r]) + "**") if z[r][1] and z[r][0] / z[r][1] >= .8 else cell(z[r]) for r in rules) + " |" for n, z in rows)
def refused_right(e, logs):
    """Runs where the right answer was given and turned down. Earlier trials hid this: 15 of 56 failures were ours and not the agents'."""
    out = []
    for l in logs:
        r = e.get(l[:-6] + ".json"); want = e.truth(r["book"])["want"]; v = e.events(l)
        for i, x in enumerate(v):
            if x["event"] != "turn" or x["tool"] != "arrive_balances": continue
            a = (x.get("args") or {}).get("value"); a = a if isinstance(a, str) else json.dumps(a); got = next((y for y in v[i + 1:] if y["event"] in ("commit", "turn")), {})
            if e.pence(a) == want and not (got.get("event") == "commit" and got["ok"]): out.append((os.path.relpath(l, e.OUT), r["result"])); break
    return out
def verdict(ex, ce, G=()):
    """PLAN.md, applied."""
    dead = [g["tag"] for g in G if g["arm"] != "notes" and not sum(h.get("made", 0) for h in g["history"])]
    if ce and ce["stop"]: return "**Stopped at the ceiling.** " + " ".join(x[0].upper() + x[1:] + "." for x in ce["stop"])
    if dead and len(dead) >= sum(g["arm"] != "notes" for g in G) / 2: return f"**No answer yet.** No author finished in {', '.join(dead)}, so nothing could evolve there. Those swarms are still the template, and the numbers below say nothing about Tacit. Look at the lines with `!! author` in `numbers/evolve.log`."
    if not ex: return "The exam has not been run yet."
    T = {t: x for t, x in ex["swarms"].items() if not t.startswith("notes")}; go = [t for t, x in T.items() if x["gap closed"] >= .5 and len(x["found"]) >= 2]; low = [t for t, x in T.items() if x["gap closed"] < .2]; half = len(T) / 2
    return f"**{'Go on' if len(go) > half else 'Rethink' if len(low) > half else 'Partly'}.** {len(go)} of {len(T)} language swarms closed at least half of the gap and found at least two house rules. {len(low)} closed less than a fifth."
def against(x, o):
    """Better, cheaper, the same or worse, as PLAN.md says."""
    v = x["against notes"]["right"]; a, b = x["score"]["each"], o["score"]["each"]
    return "better" if v["p"] < .05 and v["gain"] > 0 else "worse" if v["p"] < .05 and v["gain"] < 0 else "cheaper" if a and (not b or a <= .8 * b) else "the same"
def write(e):
    OUT, get = e.OUT, e.get; F = f"{OUT}/feedback"; kept = open(f"{F}/NOTES.md").read() if os.path.exists(f"{F}/NOTES.md") else NOTES; shutil.rmtree(F, ignore_errors=True); os.makedirs(F); load = lambda n: get(f"{OUT}/{n}.json") if os.path.exists(f"{OUT}/{n}.json") else None
    ce, ex, pa, de, jo = (load(n) for n in ("ceiling", "exam", "path", "delta", "join")); G = [x for x in (load(f"grown/{t}") for t, _ in e.swarms()) if x]; rules = list(e.RULES); s = []; add = s.append
    add(f"# Can a swarm find out what nobody wrote down?\n\nMade {time.strftime('%F %T')}. Size `{e.SIZE}`. Model `{os.environ.get('MODEL', 'not given')}`. Step limit {e.STEPS}. The rules for reading this were written beforehand, in `PLAN.md`.\n\n## The short answer\n\n{verdict(ex, ce, G)}\n")
    if e.SIZE in ("smoke", "trial"): add(f"*This was a `{e.SIZE}` run. It shows whether everything works. Its numbers are too small to mean anything.*\n")
    if ex:
        W = ex["swarms"]; L = {t: x for t, x in W.items() if not t.startswith("notes")}; base = ex["languages"]["base"]; n = base["n"]; row = lambda name, x, more="| | ": f"| {name} | {pct(x['right'])} | {pct(x['near'])} {more}| {num(x['each'])} | {x['steps']:.0f} |"
        add(f"{S(n, 'month')} that nobody had seen, the same ones for every language. A month is right only if every balance in it is.\n\n| Fresh agents with | Months completely right | Balances right | Gap closed | House rules found | Tokens for each right month | Steps |\n|---|---|---|---|---|---|---|")
        add(row(NAME["base"], base)); [add(row(f"**{t}**, grown by its swarm", x["score"], f"| {pct(x['gap closed'])} | {len(x['found'])} of 7 ")) for t, x in W.items()]; [add(row(NAME[k], x)) for k, x in ex["languages"].items() if k != "base"]
        add("\n**The other questions**\n")
        add(f"- **Does evolving help?** {sum(e.real(x['against template']) for x in L.values())} of {len(L)} language swarms were clearly better than the template."); [add(f"  - `{t}`: {e.gain(x['against template'])}") for t, x in L.items()]
        P = {t: against(x, W[t.replace("tacit", "notes").replace("trails", "notes")]) for t, x in L.items() if "against notes" in x}
        if P: add(f"- **Is it the language, and not only the practice?** Against notes grown with the same loop and the same number of runs, {sum(v == 'better' for v in P.values())} of {len(P)} were right more often, and {sum(v == 'cheaper' for v in P.values())} more were as good for at least 20% fewer tokens. {sum(v == 'worse' for v in P.values())} were worse."); [add(f"  - `{t}`: {v}. Completely right {e.gain(L[t]['against notes']['right'])}") for t, v in P.items()]
        R = {t: x["against tacit"]["right"] for t, x in L.items() if "against tacit" in x}
        if R: add(f"- **Do trails help?** {sum(e.real(v) for v in R.values())} of {len(R)} swarms with trails were clearly better than the one without."); [add(f"  - `{t}`: {e.gain(v)}") for t, v in R.items()]
        if jo: add(f"- **Do swarms get further together?** {'Yes' if e.real(jo['against alone']) else 'Not shown'}. Best swarm alone {pct(jo['score'][jo['start']]['right'])}, together {pct(jo['score'][jo['winner']]['right'])}: {e.gain(jo['against alone'])}. House rules found: {len(jo['found'][jo['start']])} alone, {len(jo['found'][jo['winner']])} together." + (f" It took {', '.join('`' + x['name'] + '` from `' + x['from'] + '`' for x in jo['took'])}." if jo["took"] else " It took nothing from another swarm."))
        add("\n## Which house rules were found\n\nOf the customers that each rule touches, how many balances were right. **Bold** is 80% or more.\n"); add(grid([(NAME["base"].split(":")[0], ex["rules"]["base"]), *[(t, ex["rules"][x["winner"]]) for t, x in W.items()], *[(NAME[k], ex["rules"][k]) for k in ("perfect-tacit", "perfect-notes")]], rules)); add("\n" + "\n".join(f"- **{SHORT[r]}:** {e.RULES[r]}" for r in rules))
    if pa:
        add("\n## The path: how each swarm got there\n\nEvery ancestor of each winner, on the same months. This is the difference between the template and the result, one change at a time.\n")
        for t, l in pa.items():
            add(f"### {t}\n\n" + grid([(f"{i}. `{x['node']}`, {pct(x['score']['near'])} of balances" if i else f"0. Template, {pct(x['score']['near'])} of balances", x["rules"]) for i, x in enumerate(l)], rules) + "\n")
            for i, x in enumerate(l[1:], 1): add(f"{i}. `{x['node']}`" + (f", found {', '.join(SHORT[r] for r in x['found'] if r not in l[i - 1]['found'])}" if set(x["found"]) - set(l[i - 1]["found"]) else "")); [add(f"   - {y['op']} {'`' + y['name'] + '`' if y.get('name') else ''}{' from `' + y['from'] + '`' if y.get('from') else ''}: {str(y.get('because', '')).strip()[:600]}") for y in x["edits"]]
            add("")
    if de and de.get("parts"):
        add(f"## The delta: what each part is worth\n\n`{de['winner']}`, the best winner, against the same thing with one part taken out. {de['tests']} tests share the 5% risk of being fooled by luck.\n\n| Part | Balances lost without it | Gained alone | House rules it carries | Matters |\n|---|---|---|---|---|")
        for r in de["parts"]: add(f"| {r['kind']} `{r['name']}`" + (f", which takes {', '.join(r['goes with it'])} with it" if r["goes with it"] else "") + f" | {e.gain(r['lost without it'])} | {e.gain(r['gained alone']) if r['gained alone'] else ''} | {', '.join(SHORT[x] for x in r['carries'])} | {'**yes**' if r['matters'] else 'not shown'} |")
    if ce:
        c = ce["score"]; add(f"\n## The ceiling: what perfect knowledge is worth, in each form\n\n{S(c['base']['n'], 'month')}. Nothing here evolved.\n\n| Fresh agents with | Months completely right | Balances right | Tokens for each right month | Steps |\n|---|---|---|---|---|"); [add(f"| {NAME[k]} | {pct(x['right'])} | {pct(x['near'])} | {num(x['each'])} | {x['steps']:.0f} |") for k, x in c.items()]
        add(""); [add(f"- Perfect Tacit against {NAME[k].lower()}: {e.gain(v['right'])}") for k, v in ce["perfect-tacit against"].items() if k != "base"]
    if G:
        add("\n## Generation by generation\n\nBalances right, for the best version and for the template, on the same new months each time. The best is flattered, because it is the luckiest of many. The exam is the fair number.\n")
        for g in G + ([x] if (x := load("grown/join")) else []): add(f"- **{g['tag']}:** " + ", ".join(f"{pct(h['best']['near'])} ({pct(h['start']['near'])})" for h in g["history"]) + f". Versions made: {sum(h.get('made', 0) for h in g['history'])} of {sum(h.get('of', 0) for h in g['history'])}.")
        for g in G:
            Tr = [x for x in g["trails"].values() if x.get("strength", 0) > .02][:8]
            if Tr: add(f"\n**Trails in `{g['tag']}`**" + ("" if g["arm"] == "trails" else ", which its authors never saw") + ". A clue, and not a proof.\n\n| Part | Strength | Balances right with it | Without it |\n|---|---|---|---|"); [add(f"| {x['kind']} `{x['name']}` from `{x['node']}` | {x['strength']:+.0%} | {x['with'][0] / max(1, x['with'][1]):.0%} of {x['with'][1]} runs | {x['without'][0] / max(1, x['without'][1]):.0%} of {x['without'][1]} |") for x in Tr]
    # Can it be trusted?
    logs = sorted(os.path.join(a, f) for a, _, fs in os.walk(f"{OUT}/runs") for f in fs if f.endswith(".jsonl")); done = [l for l in logs if os.path.exists(l[:-6] + ".json")]; sam = e.dice("replay").sample(done, min(300, len(done))); ok = sum(e.pool(lambda l: e.tacit("replay", l).returncode == 0, [(l,) for l in sam])); res = [get(l[:-6] + ".json") for l in done]
    made = [n for n in (get(os.path.join(f"{OUT}/nodes", f)) for f in os.listdir(f"{OUT}/nodes") if f.endswith(".json") and not f.endswith(".author.json")) if "why not" in n and "-g" in n["node"]]; gone = sum(f.endswith(".lost") and not os.path.exists(f"{OUT}/nodes/{f[:-5]}.json") for f in os.listdir(f"{OUT}/nodes")); miss = refused_right(e, done); lost = [l for l, r in miss if r != "right"]; hand = [r for r in res if "/perfect-tacit/" in r["log"]]; plain = [sum(r["plain"][i] for r in res) for i in (0, 1)]
    add(f"\n## Can this be trusted?\n\n- **Replayed:** {ok} of {len(sam)} recordings, picked at random, gave exactly the same result with no model.\n- **Runs:** {len(res):,} finished, {len(logs) - len(res):,} not finished. {sum(r['tokens'] for r in res) / 1e6:,.0f} million tokens, {sum(r['fresh'] for r in res) / 1e6:,.0f} million of them not cached.\n- **Ran out of steps:** {sum(r['result'] == 'stopped' for r in res):,} runs.\n- **Right answers refused by the language:** {len(miss)} runs, and {len(lost)} of them never recovered." + (" **Look at these first: the language is getting in the way.** " + ", ".join(f"`{l}`" for l in lost[:6]) if lost else ""))
    add(f"- **Customers that no house rule touches:** {pct(plain[0] / max(1, plain[1]))} right, over all runs. What is missing here is slips, and not knowledge.\n- **Authors:** {len(made):,} asked, {sum(bool(n['language']) for n in made):,} gave a usable version.\n- **Frozen first:** the winners' fingerprints were taken before the exam months were made." if made else f"- **Customers that no house rule touches:** {pct(plain[0] / max(1, plain[1]))} right, over all runs.")
    if gone: add(f"- **Authors who never got an answer from the server:** {gone}. They were not counted above.")
    saw = [n for n in made if n["node"].startswith("trails") and n["language"]]; why = {}
    for n in made:
        if not n["language"]: why[n["why not"]] = why.get(n["why not"], 0) + 1
    if saw: add(f"- **Trails were used:** {sum(any(x.get('op') == 'take' for x in n['edits']) for n in saw)} of the {sum(bool(n.get('saw trails')) for n in saw)} authors who saw trails took a part from one.")
    if why: add("- **Authors with nothing usable:** " + "; ".join(f"{k} ({v})" for k, v in why.items()))
    # What is worth sending back: the languages, the numbers, every author on the way to a winner, and a few recordings of each kind.
    keep = {"base", *[x["winner"] for x in G], *([jo["winner"]] if jo else []), *(list(ce["score"]) if ce else [])}
    for n in keep: e.put(f"{F}/languages/{n}.tac", e.show(e.lang(n)))
    way = {x["node"] for g in [*G, *([load("grown/join")] if jo else [])] for x in e.lineage(g["winner"])}; some = e.dice("authors").sample(sorted(n["node"] for n in made), min(12, len(made)))
    for n in way | set(some):
        for x in (".json", ".author.json"):
            if os.path.exists(f"{OUT}/nodes/{n}{x}"): e.put(f"{F}/authors/{n}{x}", open(f"{OUT}/nodes/{n}{x}").read())
    for n in ("ceiling.json", "exam.json", "path.json", "delta.json", "join.json", "frozen.json", "frozen-join.json", "evolve.log", "relay.log"):
        if os.path.exists(f"{OUT}/{n}"): e.put(f"{F}/numbers/{n}", open(f"{OUT}/{n}").read())
    for g in os.listdir(f"{OUT}/grown") if os.path.isdir(f"{OUT}/grown") else []: e.put(f"{F}/numbers/{g}", open(f"{OUT}/grown/{g}").read())
    e.put(f"{F}/numbers/runs.jsonl", "".join(json.dumps({"language": r["log"].split("/runs/")[1].split("/")[0], "month": r["book"].split("/books/")[1], **{k: r[k] for k in ("result", "near", "rules", "plain", "turns", "tokens", "fresh", "seconds")}}, ensure_ascii=False) + "\n" for r in res))
    for n in sorted(keep):
        for k in ("right", "wrong", "stopped"):
            for r in [r for r in res if f"/runs/{n}/" in r["log"] and r["result"] == k][:4]: e.put(f"{F}/recordings/{n}-{k}-{os.path.basename(r['log'])}", open(r["log"]).read())
    for l in lost[:20]: e.put(f"{F}/recordings/refused-{l.replace('/', '-')}", open(f"{OUT}/{l}").read())
    e.put(f"{F}/REPORT.md", "\n".join(s) + "\n"); e.put(f"{F}/NOTES.md", kept); shutil.copy(f"{e.here}/PLAN.md", f"{F}/PLAN.md")
    # Nothing about the machine or the service leaves with it.
    hide = [(os.environ.get("API_KEY", ""), "<key>"), (os.environ.get("BASE_URL", "").rstrip("/"), "<server>"), (re.sub(r"^https?://|/.*$", "", os.environ.get("BASE_URL", "")), "<server>"), (OUT, "<out>"), (os.path.dirname(e.here), "<tacit>"), (os.path.expanduser("~"), "<home>"), (socket.gethostname(), "<machine>")]; hide = [(a, b) for a, b in hide if len(a) > 3 and a not in ("localhost",)]
    for a, _, fs in os.walk(F):
        for f in fs:
            p = os.path.join(a, f); t = open(p).read(); u = t
            for x, y in hide: u = u.replace(x, y)
            if u != t: open(p, "w").write(u)
    with tarfile.open(f"{OUT}/feedback.tar.gz", "w:gz") as z: z.add(F, "feedback")
    print(open(f"{F}/REPORT.md").read()[:5000]); e.say(f"read {F}/REPORT.md, add what you saw to NOTES.md, run this stage again, and send back {OUT}/feedback.tar.gz ({os.path.getsize(f'{OUT}/feedback.tar.gz') / 1e6:.1f} MB)")
NOTES = """# What you saw

Anything here helps. Leave out what you do not know. This file is kept when the report is written again.

- **The model:** exact name, how it was served, its limits on context and speed.
- **What broke, or had to be changed to make it run:**
- **What surprised you in the runs or the languages:**
- **Anything the report says that looks wrong:**
- **What you would try next:**
"""
