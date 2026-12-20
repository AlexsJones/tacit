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

## Try it

    cargo build --release
    target/release/tacit test examples/diagnosed.tac      # the goal alone, and the agent with scripted replies; no model
    target/release/tacit run examples/diagnosed.tac --model http://HOST:PORT --out run.log
    target/release/tacit status run.log                   # what became of the goal, each result, what was spent
    target/release/tacit run examples/diagnosed.tac --model http://HOST:PORT --resume run.log   # after a crash

`--model` is any server with an OpenAI-style `/v1/chat/completions` that supports tool calls (llama.cpp, vLLM and others).

Other commands: `check`, `audit` (delete each check; does a test notice?), `replay` (re-run recordings with no model), `why` (how a run got there), `fork` (go back to a turn and choose differently), `plan`, `id`, `compare`, `without`, `call`, `attack`. Run `target/release/tacit` for the list.

## What has been shown

- **Restart** ([`bets/29-kill-anywhere`](bets/29-kill-anywhere/README.md)): four programs killed or cut off at 200 random moments, with a stand-in for the model. All 200 carried on to the same recording and the same files as a run nobody stopped. Since an answer is now written down the moment it arrives, a kill inside a tool costs no model call. The goal programs were also killed at 100 random moments: 100 of 100.
- **Not shown yet:** loss of power (the recording is not forced to disk), tools that reach outside the workspace, a program changed between the stop and the restart, and a long run on a real model with goal blocks.

## Layout

- `src/`: the language: parser and checker (`syntax.rs`, `check.rs`), the runtime (`run.rs`, `reach.rs`, `world.rs`), the model and its recording (`model.rs`), and explaining and comparing runs (`why.rs`, `compare.rs`).
- `examples/`: programs with their tests. `diagnosed.tac` is the one to read first.
- `bets/29-kill-anywhere/`: the restart test.
- `site/`: the website.

The earlier swarm and self-evolution experiments were removed on 2026-12-20. They are in git history at the tag `swarm-era`.
