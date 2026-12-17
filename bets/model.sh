#!/usr/bin/env bash
# model.sh start|stop   The local model on port 8124. Does not start while a game is running.
cd "$(dirname "$0")/../evolution/out-local" || exit 1; D=~/models/hf_hub_models/Qwen4-35B-A3B-GGUF
case "$1" in
  start) g=$(bash -c "$(sed -n '/^game()/p' night.sh); game"); [ -n "$g" ] && { echo "a game is running: $g"; exit 3; }
    curl -s -m 3 http://127.0.0.1:8124/health | grep -q ok && { echo "already up"; exit 0; }
    nohup nice -n 5 ./llama/bin/llama-server -m $D/Qwen4-35B-A3B-UD-Q4_K_XL-00001-of-00002.gguf -ngl 99 -ot per_layer_token_embd=CPU -fa on -b 2048 -ub 512 -t 8 --jinja --host 127.0.0.1 --port 8124 -c 262144 -np 4 --kv-unified --cache-type-k q8_0 --cache-type-v q8_0 --cache-ram 4096 --temp 0.7 --top-p 0.8 --top-k 20 > server.log 2>&1 &
    for _ in $(seq 90); do sleep 2; curl -s -m 3 http://127.0.0.1:8124/health | grep -q ok && { echo up; exit 0; }; done; echo "did not start"; exit 1;;
  stop) pkill -f 'llama-server.*--port 812[4]'; echo stopped;;
esac
