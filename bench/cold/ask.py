"""Can a model that has never seen the language write it? One prompt holds the whole definition. The compiler judges first, then hidden cases.
usage: ask.py OUT WRITER SAMPLES      WRITER is claude:MODEL or deepseek:MODEL.   Replies are kept; nothing is asked twice."""
import json, os, re, subprocess, sys, time, urllib.request
here = os.path.dirname(os.path.abspath(__file__)); root = f"{here}/../.."
out, writer, samples = sys.argv[1], sys.argv[2], int(sys.argv[3]); kind, model = writer.split(":", 1)
tacit = os.environ.get("TACIT", f"{root}/target/release/tacit"); KINDS = ("repair", "reconcile", "diagnose")
def ask(msgs):
    """msgs: the conversation so far. Returns text, tokens in, tokens out, dollars (or None), model."""
    if kind == "deepseek":
        body = json.dumps({"model": model, "messages": msgs, "max_tokens": 64000}).encode()
        r = urllib.request.Request("https://api.deepseek.com/chat/completions", body, {"Content-Type": "application/json", "Authorization": "Bearer " + os.environ["DEEPSEEK_API_KEY"].strip()})
        d = json.load(urllib.request.urlopen(r, timeout=1200)); u = d["usage"]
        return d["choices"][0]["message"]["content"], u["prompt_tokens"], u["completion_tokens"], None, d.get("model", model)
    # An empty folder, no tools, no settings: the prompt is all it has.
    d = os.environ.get("EMPTY", "/tmp/cold-empty"); os.makedirs(d, exist_ok=True); assert not os.listdir(d)
    text = msgs[0]["content"] if len(msgs) == 1 else "\n\n".join(f"<{m['role']}>\n{m['content']}\n</{m['role']}>" for m in msgs) + "\n\nReply to the last user message."
    p = subprocess.run(["claude", "-p", "--safe-mode", "--tools", "", "--strict-mcp-config", "--no-session-persistence", "--system-prompt", "You are an expert programmer.", "--model", model, "--output-format", "json"], input=text, cwd=d, capture_output=True, text=True, timeout=1500)
    if p.returncode: raise RuntimeError(p.stderr[:300] or p.stdout[:300])
    r = json.loads(p.stdout); u = r["usage"]
    return r["result"], u["input_tokens"] + u["cache_read_input_tokens"] + u["cache_creation_input_tokens"], u["output_tokens"], r["total_cost_usd"], "+".join(r["modelUsage"])
def programs(text):
    got = {}
    for b in re.findall(r"```tacit\s*\n(.*?)```", text, re.S):
        m = re.match(r"\s*//\s*(\w+)", b)
        if m and m.group(1) in KINDS: got[m.group(1)] = b
    return got
def compile(f): p = subprocess.run([tacit, "check", f], capture_output=True, text=True); return p.returncode == 0, (p.stdout + p.stderr).replace(os.path.dirname(f) + "/", "").strip()
prompt = open(f"{root}/LANGUAGE.md").read() + "\n\n" + open(f"{here}/tasks.md").read()
for s in range(1, samples + 1):
    d = f"{out}/{kind}-{model}/{s}"; os.makedirs(d, exist_ok=True); msgs = [{"role": "user", "content": prompt}]; line = []
    for turn in ("cold", "retry"):
        f = f"{d}/{turn}.json"
        if not os.path.exists(f):
            t = time.time(); text, i, o, usd, name = ask(msgs)
            json.dump({"model": name, "in": i, "out": o, "usd": usd, "secs": round(time.time() - t), "prompt": msgs[-1]["content"], "reply": text}, open(f, "w"), indent=1)
        r = json.load(open(f)); got = programs(r["reply"]); bad = {}
        for k in KINDS:
            p = f"{d}/{k}.{turn}.tac"
            if k in got: open(p, "w").write(got[k])
            elif turn == "cold": bad[k] = "there was no program marked with this name"; line.append(f"{k}: missing"); continue
            else: continue
            ok, said = compile(p); warn = said.count("warning") + len(re.findall(r"\bW-", said)) if ok else 0
            line.append(f"{k}: {'ok' if ok else 'REFUSED'}{' (' + str(len(re.findall(r'W-[A-Z]+', said))) + ' warnings)' if ok and 'W-' in said else ''}")
            if not ok: bad[k] = said
        if turn == "retry" or not bad: break
        line.append("-> retry ->")
        msgs += [{"role": "assistant", "content": r["reply"]}, {"role": "user", "content": "The compiler refused these. Send each one again in full, corrected, in the same format, and nothing else.\n\n" + "\n\n".join(f"{k}:\n{v}" for k, v in bad.items())}]
    print(f"{writer} {s}  " + "  ".join(line), flush=True)
