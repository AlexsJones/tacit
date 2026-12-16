"""Writes what people need to read, and packs what is worth sending back. No model."""
import gzip, json, os, re, shutil, socket, tarfile, time
pct = lambda x: f"{x:.0%}"; gain = lambda v: f"{v['gain']:+.0%} ({v['low']:+.0%} to {v['high']:+.0%})"
def write(e):
    OUT, get = e.OUT, e.get; F = f"{OUT}/feedback"; shutil.rmtree(F, ignore_errors=True); os.makedirs(F); has = lambda n: os.path.exists(f"{OUT}/{n}"); load = lambda n: get(f"{OUT}/{n}") if has(n) else None
    ex, de, ag, lv = load("exam.json"), load("delta.json"), load("again.json"), load("level.json"); G = [load(f"grown/{t}.json") for t, _ in e.swarms() if has(f"grown/{t}.json")]
    s = [f"# Tacit evolution: what happened\n\nMade {time.strftime('%F %T')}. Size `{e.SIZE}`. Model `{os.environ.get('MODEL', 'not given')}`. Step limit {e.STEPS}.\n"]; add = s.append
    # The answer first.
    add("## The short answer\n")
    if ex:
        T = {t: x for t, x in ex["swarms"].items() if x["winner"] and t.startswith("tacit")}; N = {t: x for t, x in ex["swarms"].items() if t.startswith("notes")}; n = next(iter(T.values()))["against baseline"]["n"]
        add(f"Fresh agents, {n} sets of books nobody had seen. Right means every balance matches people's answer.\n\n| | Completely right | Against the baseline | Tokens a run |\n|---|---|---|---|\n| Baseline template | {pct(ex['baseline'][0])} | | {-ex['baseline'][2]:,.0f} |")
        for t, x in [*T.items(), *N.items()]: add(f"| {'Evolved language' if t in T else 'Evolved notes (control)'}, swarm {t[5:]} | {pct(x['score'][0])} | {gain(x['against baseline'])}, p={x['against baseline']['p']:.2g} | {-x['score'][2]:,.0f} |")
        h, k = sum(e.real(x["against baseline"]) for x in T.values()), sum(e.real(x["against notes"]) for x in T.values()); w = sum(x["against baseline"]["p"] < .05 and x["against baseline"]["gain"] < 0 for x in T.values())
        add(f"\n- **Does evolving the language help?** In {h} of {len(T)} swarms it was clearly better than the baseline. In {w} it was clearly worse.\n- **Is it the language, or only the practice?** In {k} of {len(T)} swarms it clearly beat notes made with the same loop and the same number of runs.")
        for t, x in T.items(): add(f"  - `{t}` against `notes{t[5:]}`: {gain(x['against notes'])}, p={x['against notes']['p']:.2g}")
    else: add("The exam has not been run yet.")
    if ag: add(f"- **Does the delta make the next swarm better?** On harder books, a swarm that started from what was shown to matter, against one that started from the baseline: {gain(ag['warm against cold'])}, p={ag['warm against cold']['p']:.2g}. Baseline {pct(ag['baseline'][0])}, cold {pct(ag['cold']['score'][0])}, warm {pct(ag['warm']['score'][0])}.\n  - **Head start:** the parts shown to matter got {pct(ag['core, before any more growing'][0])} right before the new swarm changed anything. The cold swarm reached {pct(ag['cold']['score'][0])} after {max(1, e.Z['gens'] // 2)} generation(s) and {ag['cold runs']:,} runs.")
    if lv: add(f"\nThe books had {lv['kinds']} kinds of mess and {lv['size']} invoices. The baseline got {pct(lv['baseline'])} right when that was chosen." + ("" if .2 <= lv["baseline"] <= .75 else " **That is outside 20% to 75%, so a real difference may be hidden.**"))
    add("\n## Getting closer, generation by generation\n\n`Start` is the language the swarm began with, on the same new books each time. `Best` is flattered, because it is the luckiest of many versions. The exam above is the fair number.\n")
    for g in G + [x for x in (load("grown/again-cold.json"), load("grown/again-warm.json")) if x]:
        add(f"**{g['tag']}**\n\n| Generation | Best version | Start | Versions made |\n|---|---|---|---|"); [add(f"| {h['generation']} | {pct(h['best'][0])} | {pct(h['start'][0])} | {h.get('made', '')}{' of ' + str(h['of']) if 'of' in h else ''} |") for h in g["history"]]; add("")
    if de and de.get("parts"):
        add(f"## The delta: how the winner got there\n\n`{de['winner']}` from `{de['swarm']}`, against the baseline. Every part was taken out of the winner, and tried alone in the baseline. **Matters** means one of those clearly changed how often agents were right. {de['tests']} tests share the 5% risk of being fooled by luck, so each needs p < {.05 / de['tests']:.2g}.\n\n| Part | Lost without it | Gained alone | Matters |\n|---|---|---|---|")
        for r in de["parts"]: add(f"| {r['kind']} `{r['name']}`" + (f", which takes {', '.join(r['goes with it'])} with it" if r["goes with it"] else "") + f" | {gain(r['lost without it'])} | {gain(r['gained alone']) if r['gained alone'] else ''} | {'**yes**' if r['matters'] else 'not shown'} |")
        c = de["core"]; add(f"\n**Only the parts that matter, and what they need** ({', '.join(c['parts']) or 'none'}): {pct(c['score'][0])} right. Against the whole winner {gain(c['against winner'])}. Against the baseline {gain(c['against baseline'])}.\n\n### Why each part is there\n")
        for r in de["parts"]:
            if r["kind"] != "group": add(f"- `{r['name']}`"); [add(f"  - {h['node']}, {h['op']}: {h['because']}") for h in r["history"]]
    # Can it be trusted?
    logs = [os.path.join(a, f) for a, _, fs in os.walk(f"{OUT}/runs") for f in fs if f.endswith(".jsonl")]; sam = e.dice("replay").sample(sorted(logs), min(200, len(logs))); ok = sum(x is True for x in e.pool(lambda l: e.tacit("replay", l).returncode == 0, [(l,) for l in sam]))
    res = [get(l[:-6] + ".json") for l in logs if os.path.exists(l[:-6] + ".json")]; nodes = [get(os.path.join(f"{OUT}/nodes", f)) for f in os.listdir(f"{OUT}/nodes") if f.endswith(".json") and not f.endswith(".author.json")]; made = [n for n in nodes if "-g" in n["node"] and "tokens" in n]
    add(f"\n## Can this be trusted?\n\n- **Replayed:** {ok} of {len(sam)} recordings, picked at random, gave exactly the same result with no model.\n- **Runs:** {len(res):,} finished, {len(logs) - len(res):,} not finished. {sum(r['tokens'] for r in res) / 1e6:,.0f} million tokens, {sum(r['fresh'] for r in res) / 1e6:,.0f} million of them not cached.\n- **Authors:** {len(made)} asked, {sum(bool(n['language']) for n in made)} gave a usable version.\n- **Frozen first:** the winners' fingerprints were taken before the exam books were made.\n- **Limits:** one kind of made-up task, one model, and authors who saw how agents did on practice books.")
    why = {}
    for n in made:
        if not n["language"]: why[n["why not"]] = why.get(n["why not"], 0) + 1
    if why: add("- **Authors with nothing usable:** " + "; ".join(f"{k} ({v})" for k, v in why.items()))
    # What is worth sending back: the languages, the numbers, and a few recordings of each kind.
    keep = {"base"} | {g["winner"] for g in G} | ({de["winner"], de["core"]["node"]} if de and de.get("parts") else set())
    for n in keep: e.put(f"{F}/languages/{n}.tac", e.show(e.lang(n)))
    for n in {x["node"] for g in G for x in e.lineage(g["winner"])}:
        for x in (".json", ".author.json"):
            if os.path.exists(f"{OUT}/nodes/{n}{x}"): e.put(f"{F}/lineage/{n}{x}", open(f"{OUT}/nodes/{n}{x}").read())
    for n in ("level.json", "exam.json", "delta.json", "again.json", "frozen.json", "evolve.log"):
        if has(n): e.put(f"{F}/numbers/{n}", open(f"{OUT}/{n}").read())
    for g in os.listdir(f"{OUT}/grown") if has("grown") else []: e.put(f"{F}/numbers/{g}", open(f"{OUT}/grown/{g}").read())
    for n in sorted(keep):
        R = [r for r in res if f"/runs/{n}/" in r["log"]]
        for k in ("right", "wrong", "stopped"):
            for r in [r for r in R if r["result"] == k][:4]: e.put(f"{F}/recordings/{n}-{k}-{os.path.basename(r['log'])}", open(r["log"]).read())
    e.put(f"{F}/REPORT.md", "\n".join(s) + "\n"); e.put(f"{F}/NOTES.md", NOTES)
    # Nothing about the machine or the service leaves with it.
    hide = [(os.environ.get("API_KEY", ""), "<key>"), (os.environ.get("BASE_URL", "").rstrip("/"), "<server>"), (re.sub(r"^https?://|/.*$", "", os.environ.get("BASE_URL", "")), "<server>"), (OUT, "<out>"), (os.path.dirname(e.here), "<tacit>"), (os.path.expanduser("~"), "<home>"), (socket.gethostname(), "<machine>")]; hide = [(a, b) for a, b in hide if len(a) > 3 and a not in ("localhost",)]
    for a, _, fs in os.walk(F):
        for f in fs:
            p = os.path.join(a, f); t = open(p).read(); u = t
            for x, y in hide: u = u.replace(x, y)
            if u != t: open(p, "w").write(u)
    with tarfile.open(f"{OUT}/feedback.tar.gz", "w:gz") as z: z.add(F, "feedback")
    print(open(f"{F}/REPORT.md").read()[:3500]); e.say(f"read {F}/REPORT.md, add what you saw to NOTES.md, and send back {OUT}/feedback.tar.gz ({os.path.getsize(f'{OUT}/feedback.tar.gz') / 1e6:.1f} MB; run the report again if you change the notes)")
NOTES = """# What you saw

Anything here helps. Leave out what you do not know.

- **The model:** exact name, how it was served, its limits on context and speed.
- **What broke, or had to be changed to make it run:**
- **What surprised you in the runs or the languages:**
- **Anything the report says that looks wrong:**
- **What you would try next:**
"""
