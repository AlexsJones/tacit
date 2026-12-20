# Tacit

Tacit is a language for running AI agents as code: a harness. People write the goal, the checks they accept and its limits; an agent finds the way; the program decides arrival; every step is recorded, so a run can be killed and carried on, and every part can be tested with no model. Early prototype. Design notes live in Obsidian under `creation/Tacit` ("Tacit — Code Harness Thread").

    cargo build --release
    target/release/tacit                               # lists the commands
    target/release/tacit test examples/diagnosed.tac   # a goal block, its agent, and tests of the goal alone
    target/release/tacit status run.log                # what became of each goal in a recording
    cargo test --release

**Now (since 2026-12-20, branch `harness`):** goal blocks (`LANGUAGE.md`, `examples/diagnosed.tac`), and restart tested by killing runs at random moments (`bets/29-kill-anywhere`).

**Parked (2026-12-18): swarms.** Everything below is the earlier question, whether a swarm run by a Tacit program does better than the same swarm without it. It is kept as it was, and nothing below runs unless someone chooses to.

**Parked: does a swarm run by a Tacit program get better outcomes than the same swarm without Tacit?** The goal has five bets. What runs on a large model server, in this order:

    # 1. the second rehearsal, which does not count. First a look of about 15 minutes at which effort lets a worker
    #    finish its answer, then two new companies at that effort. (In the first rehearsal, on 18 December, most answers
    #    on every side used all their tokens and said nothing: bets/17-rehearsal/README.md)
    BASE_URL=http://HOST:PORT/v1 MODEL=zai-org/GLM-5.3 ./bets/17-rehearsal/second.sh
    # 2. bet 3, which counts. Only after the rehearsal was read, and at the effort that it ran at
    BASE_URL=http://HOST:PORT/v1 MODEL=zai-org/GLM-5.3 SPARSE=3 EFFORT=... ./bets/24-bet3/run.sh
    # 3. bet 4, which counts: the main agent improves the program. Only after bet 3
    BASE_URL=http://HOST:PORT/v1 MODEL=zai-org/GLM-5.3 SPARSE=3 ./bets/27-bet4/run.sh

Each folder has a README with what it tests, the pass mark and what it cannot show: [`bets/17-rehearsal`](bets/17-rehearsal/README.md), [`bets/24-bet3`](bets/24-bet3/README.md), [`bets/27-bet4`](bets/27-bet4/README.md). Every script can be stopped and run again, and sends nothing anywhere but to the model server.

**Do not run `bets/06-race/run.sh`.** It is the test of an older goal, which this one replaced. Its files are still used by the scripts above. The small bets are in `bets/01-read` to `bets/26-shown-then-all`, each with what it tested and what it did not show. The older and much bigger experiment in [`evolution/`](evolution/README.md) is on hold. Do not run that one by mistake.

A swarm program is written in Tacit. It sends out workers, reads what they bring back, and holds only lines that the proof lets through. It can make words of its own:

    word read_twice(held, shown, named, facts) {
        let first = prove([held, conditions(held, shown, facts, 3)])
        give prove([first, conditions(first, [shown, named], facts, 3)])
    }

[`bets/27-bet4/texts/SWARM.md`](bets/27-bet4/texts/SWARM.md) is the page about it that an agent gets, and [`bets/17-rehearsal/seen/swarm.tacit`](bets/17-rehearsal/seen/swarm.tacit) is the program that bet 3 runs.

Improve a program by itself (make the incidents first with `bench/make.py bench/cases 16 1000 bench/goals`):

    bench/serve.sh 2B &                           # local model on port 8123, GPU; add `cpu` for CPU
    target/release/tacit evolve bench/weak.tac bench/goals/incident.goal --cases bench/cases --want bench/goals \
      --learn 00,01,02,03,04,05 --confirm 06,07,08,09,10,11,12,13,14,15 --model http://127.0.0.1:8123 --out runs/evo
    python3 -I bench/exam.py runs/evo runs/exam http://127.0.0.1:8123   # freeze, then test on 20 new incidents

Interrupted runs resume when you repeat the command. `evolved/iteration-1` holds the first evolved program, its lineage, report and exam result. Recordings stay in `runs/`, which is not committed.
