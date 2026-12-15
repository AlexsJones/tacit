#!/usr/bin/env bash
# Run the comparison for each model size on CPU only. usage: serve-cpu.sh 4B 2B
cd "$(dirname "$0")/.."; mkdir -p runs
for s in "$@"; do
  nice -n 10 /home/linuxbrew/.linuxbrew/bin/llama-server -m ~/models/hf_hub_models/Qwen3.5-small/Qwen3.5-$s-Q4_K_M.gguf \
    --device none -ngl 0 -t 8 -tb 10 --jinja --host 127.0.0.1 --port 8123 -c 32768 -np 1 > runs/server-$s.log 2>&1 &
  P=$!; trap 'kill $P 2>/dev/null' EXIT
  until curl -sf localhost:8123/health >/dev/null; do kill -0 $P || exit 1; sleep 1; done
  python3 -I bench/bench.py qwen3.5-$s; kill $P; wait $P 2>/dev/null
done
