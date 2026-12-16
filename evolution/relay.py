"""Passes Tacit's model calls on to any OpenAI-compatible server.   usage: relay.py PORT
BASE_URL  the server, up to and including /v1         MODEL  the model's name there
API_KEY   if it needs one. Read from the environment only, and never written down or shown
EXTRA     JSON added to every request, such as {"chat_template_kwargs": {"enable_thinking": false}}
CHOICE    "required" (default), or "auto" for servers that cannot insist on a tool call
MAX_TOKENS  the least room to leave for a reply (default 8000)"""
import http.server, json, os, random, sys, time, urllib.error, urllib.request
BASE, MODEL, KEY = os.environ["BASE_URL"].rstrip("/"), os.environ["MODEL"], os.environ.get("API_KEY", "").strip()
EXTRA, CHOICE, ROOM = json.loads(os.environ.get("EXTRA") or "{}"), os.environ.get("CHOICE", "required"), int(os.environ.get("MAX_TOKENS", "8000"))
def ask(q, tries=9):
    """One reply, or {"error": ...}. A busy or broken server is waited for. A refusal is reported at once."""
    body = {"model": MODEL, "messages": q["messages"], "tools": q["tools"], "tool_choice": CHOICE, "temperature": q.get("temperature", 0.6), "max_tokens": max(q.get("max_tokens", 0), ROOM), **EXTRA}
    said, nudged = "", 0
    for i in range(tries):
        try:
            h = {"Content-Type": "application/json", **({"Authorization": "Bearer " + KEY} if KEY else {})}
            d = json.load(urllib.request.urlopen(urllib.request.Request(BASE + "/chat/completions", json.dumps(body).encode(), h), timeout=900))
            m = (d.get("choices") or [{}])[0].get("message") or {}
            if m.get("tool_calls") or nudged == 2: return d
            # It talked and did not act. Ask again, and say so.
            nudged += 1; body["messages"] = q["messages"] + [{"role": "assistant", "content": (m.get("content") or "(nothing)")[:2000]}, {"role": "user", "content": "Call exactly one of the tools now. Plain text does nothing here."}]; continue
        except urllib.error.HTTPError as e:
            said = f"{e.code} {e.read().decode(errors='replace')[:400]}"
            if e.code < 500 and e.code not in (408, 409, 425, 429): return {"error": said}
        except Exception as e: said = type(e).__name__
        time.sleep(min(60, 2 ** i) * (0.5 + random.random()))
    return {"error": f"no answer after {tries} tries: {said}"}
class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def send(self, d):
        b = json.dumps(d).encode(); self.send_response(200); self.send_header("Content-Type", "application/json"); self.send_header("Content-Length", str(len(b))); self.end_headers(); self.wfile.write(b)
    def do_GET(self): self.send({"data": [{"id": MODEL}]})
    def do_POST(self): self.send(ask(json.loads(self.rfile.read(int(self.headers["Content-Length"])))))
class S(http.server.ThreadingHTTPServer): request_queue_size = 2048; daemon_threads = True
if __name__ == "__main__": S(("127.0.0.1", int(sys.argv[1])), H).serve_forever()
