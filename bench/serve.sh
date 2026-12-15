#!/bin/sh
# usage: serve.sh 2B|4B [gpu|cpu]   one small model on port 8123
D="-ngl 99 -fa on"; [ "$2" = cpu ] && D="--device none -ngl 0 -tb 10"
exec nice -n 10 /home/linuxbrew/.linuxbrew/bin/llama-server -m ~/models/hf_hub_models/Qwen3.5-small/Qwen3.5-$1-Q4_K_M.gguf $D -t 8 --jinja --host 127.0.0.1 --port 8123 -c 32768 -np 1
