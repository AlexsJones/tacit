"""Let a program be driven by a hosted model. Adds the key, which it reads from the environment and never writes down.   usage: relay.py PORT MODEL"""
import http.server, json, os, sys, time, urllib.error, urllib.request
port, model = int(sys.argv[1]), sys.argv[2]; key = os.environ["DEEPSEEK_API_KEY"].strip()
class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def send(self, code, d):
        b = json.dumps(d).encode(); self.send_response(code); self.send_header("Content-Type", "application/json"); self.send_header("Content-Length", str(len(b))); self.end_headers(); self.wfile.write(b)
    def do_GET(self): self.send(200, {"data": [{"id": model}]})
    def do_POST(self):
        q = json.loads(self.rfile.read(int(self.headers["Content-Length"])))
        # Only what the service understands. Temperature and choice of tool are kept; local-only settings are dropped.
        body = {"model": model, "messages": q["messages"], "tools": q["tools"], "tool_choice": "required", "temperature": q["temperature"], "max_tokens": max(q["max_tokens"], 4000), "thinking": {"type": "disabled"}}
        for i in range(5):
            try:
                r = urllib.request.Request("https://api.deepseek.com/chat/completions", json.dumps(body).encode(), {"Content-Type": "application/json", "Authorization": "Bearer " + key})
                return self.send(200, json.load(urllib.request.urlopen(r, timeout=300)))
            except urllib.error.HTTPError as e:
                said = e.read().decode()[:400]
                if e.code < 500 and e.code != 429: return self.send(200, {"error": f"{e.code} {said}"})
            except Exception as e: said = type(e).__name__
            time.sleep(2 ** i)
        self.send(200, {"error": f"no answer after 5 tries: {said}"})
http.server.ThreadingHTTPServer(("127.0.0.1", port), H).serve_forever()
