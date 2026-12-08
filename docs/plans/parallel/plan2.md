# Plan 2 — P9: all cores by default

**Item:** P9, with P7 and P8 for its tools and readings
([initiative](initiative.md)). **Session:** plan 2026-12-08 -> execution.
**Status:** executed, gates passed. **Report:** [`report2.md`](report2.md).

## Goal

Make `470MI prove` use every core the machine gives it by default, keep
`--threads 1` byte-identical, and book the first multi-thread score with
defaults (owner, question 1, 2026-12-08, [`PD24`](../../decisions.md#pd24--all-cores-by-default)).

**Readback.** Goal: multi-thread score `<= 0.5` with defaults. Headline,
single-thread: 1.0407 (plan 1, this host class), target `< 1.0`; goal score
with defaults 1.0124, opt-in `--threads 4` 0.3859. This plan does not move
the headline. It turns the opt-in reading into the defaults' row.
**Expected:** the multi-thread row near **0.39** (0.36–0.45), coverage at
least the reference's; the single-thread row unchanged at about 1.04.

## Probes (read-only, 2026-12-08)

Evidence: [`measurements/plan2/probe/`](measurements/plan2/probe/README.md).

| Fact | Value |
| --- | --- |
| Host | as plan 1: aarch64 VM, cgroup quota 4, `nproc` 4, no PMU; Rust 1.100 |
| `18985` modes | every run, at any thread count, ends near 1.0–1.6M nodes, near 7M, or at 20M+; 4 threads: 0 of 20 failed now, 4 of 28 in plan 1 |
| One thread | seeds 3, 5, 9 find no win in 10 s (seed 3: 59.9 s, 40M nodes, same first move `Bg5`); seed 0 takes 2.0 s |
| provari, one thread | seeds 5, 9 no win; 4, 7, 8 at 8.4–10.05 s; 5 of 10 fast |
| Other cells | seeds 1–4 move walls by up to ±30% (geomean 1.02); no other cell has the tail |
| Memory split | proofs are counted per thread: `split(192, 15·N)` gives (128, 64) at `N <= 4`, (72, 120) at 8, (48, 144) at 16 |

The `18985` tail is the search's, not the threads': a 1% nudge to the guide
sends it into a 7M or 40M-node line. The initiative's plan 2 inputs are not
run: any thread that settles the root stops the others at once
(`search_root`), and the slow mode is set by 0.6 s at 30% table fill.

## Design (Detail decisions, recorded)

1. **Default.** An absent `--threads` and TOML `threads` mean
   `std::thread::available_parallelism()` clamped to `1..=MAX_THREADS` (64).
   It is resolved in `src/app/config.rs`, since the library reads no
   environment (`PD9`), and falls back to 1 with a debug line on error. No
   `auto` keyword. `--json` `config.threads` and the text result print the
   effective number.
2. **Pins follow.** `available_parallelism` honours the CPU affinity, so
   under `taskset -c 1` the default is one thread. Multi-thread rows run under
   `taskset -c 0-(P-1)`, never a one-CPU pin. New gotcha.
3. **One-thread instruments name it.** `identity.py`, `divergence.py`,
   `census.py`, `ab.py` (a `470MI` side naming no `--threads` gets 1), the
   `tree-v1`, veto and fixture commands, every test asserting counters,
   trees or bytes, and the single-thread Makefile targets pass `--threads 1`
   (`--candidate-threads 1`).
4. **The driver records threads.** `run_bench.py` reads each candidate run's
   `config.threads` from `--json` and writes it into the results, the summary
   and the README. A row fails if its runs disagree, or differ from
   `--candidate-threads` when that is given.
5. **Stress tool.** Plan 1's `measurements/plan1/stress.py` has its second
   use here, so it becomes `bench/stress.py` (`PD22`). It takes
   `--threads` optional (absent: defaults), `--repeats` and `--cells`, checks
   every `.pvr` with both checkers, and writes per-cell found, stall (no win
   at cap) and tail (wall `> 3x` the cell's median) counts. It gets a
   stub-binary test in `test_tools.py` and a README row.
6. **Split unchanged.** The per-thread proof count stays (`PD21`); hosts
   with `P >= 8` get a smaller table (probes), untested: an open part.

## Steps

1. Default resolution (design 1). Tests: the resolver with an injected
   count (absent, clamped to 64, error -> 1, flag and key win); CLI tests of
   `--json` `config.threads` absent and given, and file `threads = 1` beaten
   by `--threads 2`.
2. `--threads 1` everywhere in design 3; `make test-full` green.
3. Driver threads record (design 4) with tests; `bench/stress.py` (design 5).
4. Docs: `bench.md` protocol and candidate command rows (single-thread rows
   name `--threads 1`, multi-thread rows the pin), the `gotchas.md` pin
   line, CLI help text for `--threads`.
5. Readings, then `report2.md`; rows, scoreboard and dashboard.

## Readings (in order, one process at a time)

0. **Preflight.** `make test-full`; host probe into `env.json` with
   `available_parallelism` (expect 4); `scripts/build_bin.sh` builds `pre`
   (`e74eb33`, the plan 1 tree) and `final`.
1. **One thread unchanged** (`PD14` refactor gate): `identity.py --expect
   bench/golden/tree-v1.json` and `--repeat` on the guard cells with
   `final`; guard `.pvr` `cmp` against `pre`. No wall A/B: the `--threads 1`
   path is unchanged code.
2. **Single-thread score:** `make bench-goal-default` (3 repeats, now
   `--candidate-threads 1`), row booked; then its held-out cells, the guard
   row and `matched-v1` strong at `--threads 1` (report 1, next step 2).
3. **Multi-thread score:** `make bench-best-default` under `taskset -c 0-3`,
   defaults, 5 repeats, `--claim`, row booked; held-out after; the
   equal-threads line (`m4t` against ours with `--threads 4`, `ab.py --cpu
   0-3`, 5 repeats) beside it (question 2's default: `m1t` stays the ruler).
4. **Stall count and stress:** `bench/stress.py`, defaults, `taskset -c
   0-3`, all 29 `best-v1` cells x 10, then `18985` x 50 more (60 in all),
   every `.pvr` through both checkers.
5. **Oversubscription:** `--threads 16` and `--threads 64` on 4 CPUs,
   `core`, `4445`, `e026` x 3 each, through `stress.py`: correctness for
   larger hosts, not speed.

## Gates (pre-registered)

1. **Correctness.** `make test-full`; zero vetoes, no panic and no run past
   cap + 1 s over readings 4–5 (about 360 proofs, `>= 75` required). Any veto
   stops the plan and reverts the default to 1.
2. **One thread unchanged.** `tree-v1` 48/48, `--repeat` identical, guard
   `.pvr` equal to `pre`.
3. **Effective threads.** Every booked candidate run records 1 in the
   single-thread rows and 4 in the multi-thread rows; a mismatch voids the
   row.
4. **Multi-thread score** (done definition 6): `best-v1` strong geomean
   `<= 0.5`, coverage `>=` the reference's, every claim accepted, held-out
   no more than 0.15 above strong. A miss reverts the default to 1.
5. **Stalls.** No cell other than `18985` finds no win at defaults in
   reading 4 where one thread proves it under 5 s; `18985` fails in at most
   9 of 60 runs (15%; before: 4 of 48 at 4 threads, 3 of 10 one-thread seeds,
   provari 2 of 10). A miss reverts the default to 1 and is reported with the
   rates.
6. **Single-thread score.** A reading: expected within 1% of 1.0407 (same
   tree); a wider move is host noise to explain, not a revert.
7. **Scope.** No set, cap or reference change; no search change; no
   rewritten row.

## Effort, split rule, report

About 3.5 h: code and tests ~1.5 h, readings ~2 h. If the readings overrun
one sitting, stop after readings 1, 3 and 4 with their rows. Reading 2's
extra rows and reading 5 move to the next plan, as a stated split. The report
follows `workflow.md`, with stall rates per cell and evidence under
`measurements/plan2/`. If gate 4 passes, the goal is met on this host, so the
next plan is closure (P10) and a goal-change proposal at the boundary.

## Risks and non-goals

Non-goals: the `18985` detour. It is the search's own and lies outside
`parallel` (`PD24`). Also out: table-size or split changes, scaling past
`P = 4`, provari re-pin.

| Risk | Mitigation |
| --- | --- |
| A default run silently measures one thread under a pin | design 2 and 4, gate 3 |
| A counter test turns flaky | design 3; `make test-full` run twice |
| `18985` censored in the booked row (~34% at 8% per run, 5 repeats) | coverage still `>=` the reference's; censored is a result (`bench.md` rule 3) |
| Hosts with `P >= 8` lose table share | design 6; reading 5 checks correctness; open part for the first such host |
