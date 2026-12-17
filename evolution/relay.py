"""Passes Tacit's model calls on to any OpenAI-compatible server.   usage: relay.py PORT
BASE_URL  the server, up to and including /v1         MODEL  the model's name there
API_KEY   if it needs one. Read from the environment only, and never written down or shown
EXTRA     JSON added to every request, such as {"chat_template_kwargs": {"enable_thinking": false}}
CHOICE    "required" (default), or "auto" for servers that cannot insist on a tool call
MAX_TOKENS  the least room to leave for a reply, thinking included (default 24000)
STREAM    1 (default): answers come in pieces, so a connection is never silent while the model thinks. 0: in one piece.
          On 16 December 2026 every author call on one server was cut after about 60 seconds. A limit on silent connections would
          do that, and pieces get past it. If the requests never reached the model, they do not help.
FIRST     seconds to wait for the first piece of an answer (default 600)      QUIET  and for each one after it (default 300)
LOG       a file that gets one line for each try that failed: when it began and ended, how much had come, and how long nothing had"""
import http.server, json, os, random, sys, time, urllib.error, urllib.request
BASE, MODEL, KEY = os.environ["BASE_URL"].rstrip("/"), os.environ["MODEL"], os.environ.get("API_KEY", "").strip()
EXTRA, CHOICE, ROOM = json.loads(os.environ.get("EXTRA") or "{}"), os.environ.get("CHOICE", "required"), int(os.environ.get("MAX_TOKENS", "24000"))
STREAM = os.environ.get("STREAM", "1") != "0"
FIRST, QUIET, LOG = float(os.environ.get("FIRST", "600")), float(os.environ.get("QUIET", "300")), os.environ.get("LOG")
def gather(r, seen):
    """One whole reply from the pieces of a stream. `seen` counts them. Lines that only keep the connection open are not pieces."""
    out, calls, usage, why, done = [], {}, {}, None, False
    for line in r:
        now = time.time()
        if not line.startswith(b"data:"):
            if now - seen["last"] > (QUIET if seen["pieces"] else FIRST): raise TimeoutError
            continue
        if not seen["pieces"]:
            try: r.fp.raw._sock.settimeout(QUIET)
            except AttributeError: pass
        seen["pieces"] += 1; seen["last"] = now
        s = line[5:].strip()
        if s == b"[DONE]": done = True; break
        d = json.loads(s)
        if d.get("error"): raise ConnectionError(f"the stream said: {json.dumps(d['error'])[:300]}")
        usage = d.get("usage") or usage
        for c in d.get("choices") or []:
            m = c.get("delta") or {}; why = c.get("finish_reason") or why; out.append(m.get("content") or "")
            for t in m.get("tool_calls") or []:
                x = calls.setdefault(t.get("index", 0), {"id": "", "type": "function", "function": {"name": "", "arguments": ""}}); f = t.get("function") or {}
                x["id"] = t.get("id") or x["id"]; x["function"]["name"] = x["function"]["name"] or f.get("name") or ""; x["function"]["arguments"] += f.get("arguments") or ""
    if not why and not done: raise ConnectionError("the stream was cut off")
    return {"choices": [{"index": 0, "finish_reason": why, "message": {"role": "assistant", "content": "".join(out), **({"tool_calls": [calls[i] for i in sorted(calls)]} if calls else {})}}], "usage": usage}
def ask(q, tries=9):
    """One reply, or {"error": ...}. A busy or broken server is waited for. A refusal is reported at once."""
    body = {"model": MODEL, "messages": q["messages"], "tools": q["tools"], "tool_choice": CHOICE, "temperature": q.get("temperature", 0.6), "max_tokens": max(q.get("max_tokens", 0), ROOM), **EXTRA}
    said, nudged, stream = [], 0, STREAM     # what went wrong, try by try, with how long each one lasted: equal times point to a time limit somewhere
    for i in range(tries):
        began = time.time(); seen = {"pieces": 0, "last": began}
        try:
            h = {"Content-Type": "application/json", **({"Authorization": "Bearer " + KEY} if KEY else {})}
            r = urllib.request.urlopen(urllib.request.Request(BASE + "/chat/completions", json.dumps({**body, **({"stream": True, "stream_options": {"include_usage": True}} if stream else {})}).encode(), h), timeout=FIRST if stream else 900)
            d = gather(r, seen) if "event-stream" in (r.headers.get("Content-Type") or "") else json.load(r)
            m = (d.get("choices") or [{}])[0].get("message") or {}
            if m.get("tool_calls") or nudged == 2: return d
            # It talked and did not act. Ask again, and say so.
            nudged += 1; body["messages"] = q["messages"] + [{"role": "assistant", "content": (m.get("content") or "(nothing)")[:2000]}, {"role": "user", "content": "Call exactly one of the tools now. Plain text does nothing here."}]; continue
        except urllib.error.HTTPError as e:
            text = f"{e.code} {e.read().decode(errors='replace')[:400]}"
            if stream and e.code in (400, 422) and "stream" in text.lower(): stream = False; continue     # a server that cannot stream
            if e.code < 500 and e.code not in (408, 409, 425, 429): return {"error": text}
            said.append(f"{time.time() - began:.0f}s {text[:120]}")
        except Exception as e: said.append(f"{time.time() - began:.0f}s {type(e).__name__}" + (f" ({e})" if type(e) is ConnectionError else ""))
        if LOG:     # no address, no name and no text: only when, how long and how much
            t = lambda x: time.strftime("%H:%M:%S", time.gmtime(x)); now = time.time()
            with open(LOG, "a") as f: f.write(f"{t(began)} to {t(now)}  {now - began:5.0f}s  try {i + 1}  sent {len(json.dumps(body)) // 1000} kB  {seen['pieces']} pieces came, the last one {now - seen['last']:.0f}s before the end  {said[-1].split(' ', 1)[1].split(' (the stream said')[0][:40]}\n")
        time.sleep(min(60, 2 ** i) * (0.5 + random.random()))
    return {"error": f"no answer after {tries} tries: " + "; ".join(said)}
class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def send(self, d):
        b = json.dumps(d).encode(); self.send_response(200); self.send_header("Content-Type", "application/json"); self.send_header("Content-Length", str(len(b))); self.end_headers(); self.wfile.write(b)
    def do_GET(self): self.send({"data": [{"id": MODEL}]})
    def do_POST(self): self.send(ask(json.loads(self.rfile.read(int(self.headers["Content-Length"])))))
class S(http.server.ThreadingHTTPServer): request_queue_size = 2048; daemon_threads = True
if __name__ == "__main__": S(("127.0.0.1", int(sys.argv[1])), H).serve_forever()
