# Tacit

Tacit is a small language for running AI agents as code: a harness.

- **People write the goal:** what they want back, the checks they accept, and its limits in steps, time and tokens. Agents cannot change it.
- **An agent finds the way,** through waypoints that are only questions. The program, not the model, decides when the work is done.
- **Every step is recorded,** and the recording is the state. A run can be killed at any moment and carried on from it. Only the step that was in flight is done again.
- **Every part can be tested with no model:** a goal alone, a whole run with scripted replies, and any old run replayed exactly.

An early prototype, in Rust. The whole language is in [`LANGUAGE.md`](LANGUAGE.md).

```tacit
goal diagnosed(i: Incident) "We know what failed first, which deploy last changed it, and which team owns it" {
    gives component: Text, deploy: Text, owner: Text
    accept mentions(i.config, component),
           mentions(first(grep(i.logs, "ERROR")), component),
           mentions(last(grep(i.deploys, component)), deploy),
           mentions(grep(i.config, "{component}.owner"), owner)
    within 12 steps, 5 minutes, 30000 tokens
}

agent diagnose(i: Incident) {
    reach diagnosed {
        waypoint component "Which component failed first? The earliest ERROR line names the root cause."
        waypoint deploy "Which deploy id most recently changed {component}?" after component
        waypoint owner "Which team owns {component}?" after component
    }
}
```

## Get started

It needs [Rust](https://rustup.rs), and for a real model, [llama.cpp](https://github.com/ggml-org/llama.cpp).

    git clone https://github.com/AlexsJones/tacit
    cd tacit
    cargo build --release
    export PATH=$PWD/target/release:$PATH

    tacit test examples/diagnosed.tac        # 11 passed: the goal alone, and the agent with scripted replies; no model

In a second shell, a 4B model that runs on a laptop's CPU (the first start downloads about 3.5 GB):

    llama-server -hf unsloth/Qwen3.5-4B-GGUF:Q4_K_M --jinja -c 16384 --port 8080

Then run the goal, see what became of it, and carry on after a Ctrl-C:

    tacit run examples/diagnosed.tac --model http://127.0.0.1:8080 --out run.log
    tacit status run.log
    tacit run examples/diagnosed.tac --model http://127.0.0.1:8080 --resume run.log

`--model` is any server with an OpenAI-style `/v1/chat/completions` that supports tool calls. If a slow machine runs out of time, `tacit status` says so: raise the minutes in the goal's `within` line.

Other commands: `check`, `audit` (delete each check; does a test notice?), `replay` (re-run recordings with no model), `why` (how a run got there), `fork` (go back to a turn and choose differently), `plan`, `id`, `compare`, `without`, `call`, `attack`. Run `tacit` for the list.

## What has been shown

- **Restart** ([`bets/29-kill-anywhere`](bets/29-kill-anywhere/README.md)): four programs killed or cut off at 200 random moments, with a stand-in for the model. All 200 carried on to the same recording and the same files as a run nobody stopped. Since an answer is now written down the moment it arrives, a kill inside a tool costs no model call. The goal programs were also killed at 100 random moments: 100 of 100.
- **A real model:** from a fresh clone, Qwen3.5 4B on the CPU reached the goal in under a minute, and runs stopped with Ctrl-C or killed outright carried on to it. On a GPU, Qwen3.6 35B-A3B fixed the bug in `examples/repair` (`bets/29-kill-anywhere/mend.tac`) in 20 seconds, carried on after kills with the same `--work` folder, and, given a goal it could not reach, put the file back as it was.
- **Limits hold to the end:** a goal got to only after its time or tokens ran out is not reached. Every event of the recording is on the disk before the run goes on.

## Layout

- `src/`: the language: parser and checker (`syntax.rs`, `check.rs`), the runtime (`run.rs`, `reach.rs`, `world.rs`), the model and its recording (`model.rs`), and explaining and comparing runs (`why.rs`, `compare.rs`).
- `examples/`: programs with their tests. `diagnosed.tac` is the one to read first.
- `bets/29-kill-anywhere/`: the restart test.
- `site/`: the website.

The earlier swarm and self-evolution experiments were removed on 2026-12-20. They are in git history at the tag `swarm-era`.
