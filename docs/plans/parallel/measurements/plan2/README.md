# `parallel` plan2 evidence — all cores by default

One session, 2026-12-08 (UTC), the plan 1 host class: aarch64 Apple VM, 6
CPUs online, cgroup quota 4, `available_parallelism` 4 (1 under `taskset -c
1`), no PMU. Cap 10 s, 192 MB, seed 0, one process at a time. Every command
is in [`readings.sh`](readings.sh) (`env r1 r3 r4 r2 r5`); host probe in
[`env.json`](env.json). Single-thread rows run the driver and both sides
under `taskset -c 1` with `--candidate-threads 1`; multi-thread readings
under `taskset -c 0-3`, candidate defaults (no `--threads`).

Binaries (`scripts/build_bin.sh`, `bundled-data`; [`builds/`](builds/)):
`pre` = `e74eb33` (the plan 1 tree), sha256 `8b3e6158…aeca28`, plan 1's
`final`; `final` = this plan's worktree, sha256 `64012768…7c5189`. The
plan-session probe is in [`probe/`](probe/README.md).

## Result

| Reading | Value | File |
| --- | --- | --- |
| 0. Preflight | `make test-full` green (also twice before the move of the resolver into `values.rs`); default threads 4 unpinned, 4 under `0-3`, 1 under `1` | [`env.json`](env.json) |
| 1. Tree, `final` | `tree-v1` **48/48**; `--repeat` on the 3 guard cells identical counters and bytes; their `.pvr` sha256 equal to `pre`'s | [`identity/`](identity/) |
| 2. Single-thread, `goal-v1` strong vs `m1t`, 3 repeats | **1.0340**, 20/20, claims 20/20 both checkers; lengths and `child_evals` equal plan 1's | [`goal-strong/`](goal-strong/) |
| 2. `goal-v1` held-out 5 | **0.9392**, 5/5 | [`goal-held-out/`](goal-held-out/) |
| 2. `matched-v1` strong | **1.0374**, 20/20 | [`matched-strong/`](matched-strong/) |
| 2. Guard, hand, 3 cells | **0.9414**, 3/3 | [`guard/`](guard/) |
| 3. Multi-thread, `best-v1` strong vs `m1t`, defaults (4 threads), 5 repeats | **0.3867** over 23 cells; ours 24/24 found 5/5, the reference 23/24 (`9c65` 4 of 5); claims 23/23 both checkers | [`best-strong/`](best-strong/) |
| 3. `best-v1` held-out 5, after strong | **0.4112**, 5/5, delta **+0.0245** | [`best-held-out/`](best-held-out/) |
| 3. Equal threads, `m4t` vs `--threads 4`, `ab.py`, 5 repeats | **0.8887** over the 14 cells where `m4t` is stable and both sides found 5/5 (plan 1's rule); 0.9199 over all 24 | [`equal-threads.json`](equal-threads.json) |
| 4. Stress, defaults, `best-v1` 29 cells x 10 | **290/290** found and accepted by both checkers; 0 stalls; max wall 4.35 s | [`stress-best.json`](stress-best.json) |
| 4. Stress, `18985` x 50 more | 48/50 found, 48 accepted; **2 stalls**; max wall 10.01 s | [`stress-18985.json`](stress-18985.json) |
| 5. Oversubscription, `--threads 16` / `64` on 4 CPUs, `core` `4445` `e026` x 3 | 9/9 and 9/9 accepted by both checkers; max wall 0.25 s | [`stress-t16.json`](stress-t16.json), [`stress-t64.json`](stress-t64.json) |

Every booked candidate run recorded its effective `config.threads`: 1 in
the single-thread rows, 4 in the multi-thread rows and the equal-threads
`t4` side (`summary.json` `candidate_threads`, `results.json`
`config_threads`).

## `18985` over 60 default runs (reading 4)

49 under 1 s (median 0.69 s), 3 at 2.7–3.0 s, 6 at 3.1–8.1 s, 2 found no
win in 10 s (3.3%). One thread at seed 0 takes 2.0 s; 1-thread seeds fail
3 of 10, provari 2 of 10 ([`probe/`](probe/README.md)). In the booked row
all five runs took 0.53–0.61 s.

## Notes

- **Reference claim on `3004`.** The reference's claim run (one extra run
  after the timed ones) reached the cap without a win (10.02 s), so no
  reference `.pvr` exists for it; its five timed runs proved it in
  9.57–9.68 s. Nothing was rejected.
- **Thread noise.** In reading 3 eight cells spread 20% or more on our side
  (`3004`, `4610`, `62e7`, `8ac9`, `9c65`, `acb4`, `ca6a`, `core`); the
  reference's largest spread is 9%. Only reference spread marks a cell
  unstable (`bench.md`).
- **Equal threads.** provari `m4t` is unstable on 10 of 24 cells here
  (plan 1: 6) and missed `18985` in 2 of 5 runs; our `t4` side found every
  cell 5/5.
- **Blind spots.** No PMU, so no `instructions:u`; threaded counters vary
  by design and are not compared; reading 3's reference runs one thread
  inside the 4-CPU pin; one host, one session; `P >= 8` hosts (smaller
  table share) are not measured, reading 5 shows correctness only.
