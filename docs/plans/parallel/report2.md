# Report 2 — P9: all cores by default

**Plan:** [plan2](plan2.md). **Session:** execution, 2026-12-08.
**Elapsed time:** ~1 h: code, tests and review ~0.3 h, then ~0.6 h of
one-process-at-a-time readings and the docs.
**Status:** executed, every gate passed; the default is now all cores.

## Owner summary

1. **Did it work?** Yes. `470MI` now uses every core by default, and with
   them it takes 0.387 times provari's time on the goal positions, below
   the goal of 0.5 on this machine; every win passed both checkers.
2. **Where are we?** Headline, one thread: **1.034x** provari's time (was
   1.0407x; same program, the change is machine noise), target below 1.0x.
   Goal score with defaults: **0.387x** (was 1.0124x while the default was
   one thread), target 0.5x or less: **met on this 4-core machine**.
3. **Surprise.** The position that sometimes stalls with threads stalled in
   only 2 of 60 runs (we allowed 9), and provari's own 4-thread runs were the
   less steady side: it missed that position in 2 of 5 runs, we never did.
4. **Needed from you.** **Goal (question 2, still open): keep measuring the
   goal against provari on one thread?** Our 4 threads take 0.89 times
   provari's 4-thread time here. Recommendation: keep the goal as it is and
   keep showing the 4-thread comparison beside it. If you say nothing: keep.
5. **Next.** The closing plan for `parallel` (audits, docs), with a proposal
   for the next goal, since this one is met.

## Goal and verdict

Met. An absent `--threads` (and TOML `threads`) now means
`available_parallelism()` clamped to 1..=64; `--threads 1` is byte-identical
to plan 1; every one-thread instrument, test and row names `--threads 1`.
The plan expected the multi-thread row near 0.39 (0.36–0.45) and the
single-thread row near 1.04; they read **0.3867** and **1.0340**.

## Gates

| Gate | Rule | Result |
| --- | --- | --- |
| 1 Correctness | `make test-full`; zero vetoes, no panic, no run past cap + 1 s over readings 4–5, `>= 75` proofs | **pass**: `make test-full` green three times; **356/356** found proofs accepted by both checkers (290 + 48 + 9 + 9), 0 vetoes, 0 panics, longest run 10.01 s |
| 2 One thread | `tree-v1` 48/48, `--repeat` identical, guard `.pvr` equal to `pre` | **pass**: 48/48; identical counters and bytes; guard proof sha256 equal to `pre`'s |
| 3 Effective threads | 1 in single-thread rows, 4 in multi-thread rows | **pass**: every candidate run recorded 1 (`goal-v1`, held-out, `matched-v1`, guard) or 4 (`best-v1` strong and held-out, `t4`) |
| 4 Multi-thread score | `<= 0.5`, coverage `>=` reference's, claims accepted, held-out `<= +0.15` | **pass**: **0.3867** over 23 cells; ours 24/24 proved 5/5, the reference 23/24; claims 23/23; held-out **0.4112** (+0.0245) |
| 5 Stalls | no other cell stalls where one thread proves it under 5 s; `18985` `<= 9` of 60 | **pass**: no other stall in 290 runs; `18985` **2 of 60** |
| 6 Single-thread | a reading, expected within 1% of 1.0407 | **1.0340** (-0.65%), 20/20; lengths and `child_evals` equal plan 1's, both sides 3–4% slower in wall than plan 1 |
| 7 Scope | no set, cap, reference or search change; no rewritten row | **pass** |

## Results

Evidence: [`measurements/plan2/`](measurements/plan2/README.md); commands in
its `readings.sh`.

- **Multi-thread score (reading 3).** `best-v1` strong vs `m1t`, defaults
  under `taskset -c 0-3`, 5 repeats: **0.3867** (plan 1's opt-in
  `--threads 4`: 0.3859). Our side found all 24 cells in 5 of 5 runs,
  including `3004`, `9c65` and `ca6a`, which one thread misses; the
  reference missed `9c65` once (no factor). `18985` read 0.53–0.61 s in all
  five runs (factor 0.30). Held-out **0.4112**, 5/5. Booked.
- **Equal threads.** provari `m4t` against our `--threads 4`, `ab.py`, 5
  repeats: **0.8887** over the 14 cells where `m4t` is stable and both
  proved 5/5 (plan 1's rule gave 0.921 over 18); 0.9199 over all 24.
  provari was unstable on 10 cells.
- **Single-thread (reading 2).** `goal-v1` strong **1.0340**, 20/20;
  held-out **0.9392**, 5/5; `matched-v1` strong **1.0374**, 20/20; guard
  **0.9414**, 3/3. Each row booked; claims accepted by both checkers.
- **Stalls (reading 4).** 290 default runs over all 29 `best-v1` cells: no
  stall, two `18985` runs above 3x its median. `18985` over 60 runs: 49
  under 1 s, 9 at 2.7–8.1 s, 2 without a win in 10 s.
- **Oversubscription (reading 5).** `--threads 16` and `64` on 4 CPUs:
  18/18 accepted, nothing slow on these short cells.

## What was built

- `Threads::available` (`src/app/values.rs`) resolves the default from an
  injected `available_parallelism()` result; `config::prove` keeps flag >
  key > default; a failed probe falls back to 1 with a `debug` line. Help
  text names the default.
- Tests: the resolver (1, 4, 64, 65, 1000, error); flag and key precedence
  including file `threads = 1` beaten by `--threads 2`; `--json`
  `config.threads` absent equals the host's count; `taskset -c 0` gives 1;
  every binary test that compares counters or `.pvr` bytes passes
  `--threads 1`.
- Tools: `identity.py` and `divergence.py --prove` pass `--threads 1`;
  `ab.py` gives a side naming no `--threads` one thread; `runs.prove`
  returns the effective threads; `run_bench.py` records `config_threads` per
  run, `candidate_threads` in the summary and README, and fails a row whose
  runs disagree or differ from `--candidate-threads` before any claim;
  single-thread Makefile targets pass `--candidate-threads 1`;
  `bench/stress.py` (from plan 1's one-off) with stub-binary tests.
- Docs: `bench.md` columns and candidate protocol, the `gotchas.md` pin
  line, `bench/README.md`.

## Scope changes and decisions (Detail)

- The resolver lives on `Threads` in `values.rs`, not in `config.rs`: the
  value's rule beside the value, and it keeps `config.rs` under 10.3 KB of
  code.
- `tests/fixtures/config/defaults.toml` drops `threads = 1` (a comment
  says the default is the host's count, which a file cannot spell).
- `census.py` runs only `470MI line`, no search, so it is unchanged.
- The equal-threads subset follows plan 1's rule (`m4t` stable, both 5/5).

## Problems

- Threaded walls spread widely on our side (8 of 24 cells at 20% or more in
  reading 3); the medians held, but single-cell threaded factors need more
  repeats than 5.

## Open parts and missing tests

- `P >= 8` hosts get a smaller table share (`PD21` split per thread);
  unmeasured. Reading 5 shows correctness only.
- No test pins a threaded wall bound; the `18985` tail has no test.
- No `instructions:u` on a PMU host for the one-thread path.
- `product.md` still words `beat-provari` as "default settings"; `PD24`
  reads it as defaults with `--threads 1`. The closure documentation audit
  should align the wording.

## Next steps

1. P10 closure: the three audits, docs, status, and a goal-change proposal
   at the boundary (the goal is met on this host).
2. The `18985` detour stays outside `parallel` (`PD24`).
