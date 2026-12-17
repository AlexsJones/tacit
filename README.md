# Tacit

Tacit is the first CIEL: a collective intelligence evolution language. Agents write it, run it and change it, and a fixed kernel they cannot change decides what counts. Early prototype. Design notes live in Obsidian under `creation/Tacit`.

    cargo build --release
    target/release/tacit                          # lists the commands
    target/release/tacit test examples/loops.tac  # language tests, no model needed
    cargo test --release                          # undo, derived code, shapes

**Now: is Tacit better to leave behind than notes?** That test is in [`bets/06-race/`](bets/06-race/README.md), and runs on any large model server with one command:

    BASE_URL=http://HOST:PORT/v1 MODEL=glm-5.3 ./bets/06-race/run.sh

The small bets that led to it are in `bets/01-read` to `bets/05-evolve`, each with what it tested and what it did not show. The older and much bigger experiment in [`evolution/`](evolution/README.md) is on hold. Do not run that one by mistake.

Improve a program by itself (make the incidents first with `bench/make.py bench/cases 16 1000 bench/goals`):

    bench/serve.sh 2B &                           # local model on port 8123, GPU; add `cpu` for CPU
    target/release/tacit evolve bench/weak.tac bench/goals/incident.goal --cases bench/cases --want bench/goals \
      --learn 00,01,02,03,04,05 --confirm 06,07,08,09,10,11,12,13,14,15 --model http://127.0.0.1:8123 --out runs/evo
    python3 -I bench/exam.py runs/evo runs/exam http://127.0.0.1:8123   # freeze, then test on 20 new incidents

Interrupted runs resume when you repeat the command. `evolved/iteration-1` holds the first evolved program, its lineage, report and exam result. Recordings stay in `runs/`, which is not committed.
