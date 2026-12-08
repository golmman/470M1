# Report 1 — P1–P8: provari's shared-table threads behind `--threads N`

**Plan:** [plan1](plan1.md). **Session:** execution, 2026-12-07/08.
**Elapsed time:** ~2.2 h: Stage A and B code with three review rounds and
`make test-full` (~1 h), then ~1 h of one-process-at-a-time readings.
**Status:** executed, every gate passed; threads stay opt-in (default 1).

## Owner summary

1. **Did it work?** Yes. `470MI --threads 4` takes 0.386 times provari's
   one-thread time on the goal positions, every win passed both checkers,
   and one-thread runs are unchanged to the byte.
2. **Where are we?** Re-baselined on this machine (a 4-core container; the
   last readings were on a 1-core one and, for the goal, another host):
   one thread **1.0407x** provari's time (was 1.0477x), target below 1.0x;
   goal score with defaults **1.0124x** (was 1.52x), target 0.5x or less.
   Not a default yet, `--threads 4` reads **0.386x**.
3. **Surprise.** Our threads scale better than provari's own (4 threads take
   0.38 of one thread's time, provari 0.45), and our 4 threads beat
   provari's 4 threads (0.92x). One position, `18985`, sometimes stalls at 4
   threads: in 4 of 28 runs it found no win in 10 s.
4. **Needed from you.** **Goal (question 1, open since 2026-12-07): use all
   cores by default?** Recommendation: yes, after one short plan that fixes
   the `18985` stall, since a default must prove every position provari
   proves. If you say nothing, threads stay off and plan 2 studies the stall.
5. **Next.** Plan 2: why `18985` stalls at 4 threads, then the default switch
   (P9) if you say yes.

## Goal and verdict

Met. `--threads N` (1..=64, TOML `threads`, `config.threads` in `--json`)
runs provari `v0.5.0`'s Lazy SMP over one shared table and proof table;
`--threads 1` is the old search byte for byte. The plan expected the
4-thread reading near 0.47 (0.45–0.6); it reads **0.386**, below the band.

## Gates

| Gate | Rule | Result |
| --- | --- | --- |
| 1 Provenance | rows, notices, licence gate, nothing from `/tmp` | **pass**: 4 rows in `PROVENANCE.md`, `Provenance:` lines in `table/`, `proofs/`, `dfpn/{store,together,spread,pause}.rs`; licence gate green |
| 2 Correctness | `make test-full`; contract and stress tests; zero vetoes; no panic or run past cap + 1 s | **pass**: `make test-full` green (veto 9/9 fixtures, controls rejected); 75/75 stress proofs and 26/26 opt-in claims accepted by both checkers; longest threaded run 10.01 s |
| 3 One thread | `tree-v1` 48/48, `--repeat` identical, A/A within 1%, A/B `<= 1.01` | **pass**: 48/48, identical, guard `.pvr` equal to `pre`; A/A **1.0006**, A/B **1.0007** |
| 4 Stop rule | `deep-win` 2 threads `< 0.75` of 1 | **pass**: **0.572** |
| 5 Scaling | 4 vs 1 thread `<= 0.50` on track | **pass**: **0.379** (2 threads 0.612) |
| 6 Opt-in | stated beside the row, books none | **pass**: 0.3859, no row |
| 7 Scope | default 1, no set, cap or row edit | **pass** |

## Results

Evidence: [`measurements/plan1/`](measurements/plan1/README.md).

- **Re-baseline (reading 1, `pre` binary, `PD19`).** `goal-v1` strong
  **1.0407**, 20/20, same lengths as plan 20; `best-v1` strong **1.0124**
  over 21 cells, ours censored on `3004`, `9c65`, `ca6a`. Both rows booked.
- **One thread (reading 2).** The tree, counters and proof bytes are equal to
  `pre`; the wall A/B is 1.0007 after an A/A of 1.0006. No PMU on this host,
  so `instructions:u` waits for one.
- **Scaling (reading 4).** 4 threads: 0.827 on the 4 cells under 0.05 s,
  0.402 on 5 middle cells, **0.277** on the 11 of 0.5 s or more (provari
  0.89 / — / 0.348 in plan 8). All 100 threaded runs found a win.
- **Opt-in (reading 6).** `best-v1` strong vs `m1t`, `--threads 4`:
  **0.3859** over 21 cells; held-out **0.4323** (5/5, +0.046, inside the
  +0.15 bound). Ours censored on `18985` (1 of 5 runs), the reference on
  `3004` and `9c65`, which 4 threads proved every time; `ca6a`, censored at
  one thread, is proved. Equal-threads line: provari `m4t` vs our 4 threads
  **0.921** over the 18 cells stable and proved 5/5 on both sides; provari
  had 6 unstable cells.
- **Proof length.** Threads change the tree, so lengths move both ways
  (`core` 12 against the reference's 15, `1eb8` 14 against 23, `b9a7` 26
  against 31, `62e7` 27 against 19); every one passed both checkers.

## What was built

- **Stage A** (P1–P3): `table/` (mod, filter, pages, tests) and `proofs/`
  (mod, entry, shared, tests) split under 10 KB; table slots as two
  `AtomicU64` in today's bit order, check bits mixed with the second word
  when shared; proofs as three `AtomicU32` with provari's stretch versions,
  made cyclic for our wrap-around table (stretch size bounded so the locks
  cannot deadlock, argument in `proofs/mod.rs`); `Store` behind `Arc`;
  model and network behind `Arc`.
- **Stage B** (P4–P6): `dfpn/together.rs` (threads, seeds `seed + k ·
  SEED_SPREAD`, shared stop and totals, helper stack 256 MB),
  `dfpn/spread.rs` (16-node re-read, `busy` marks, `crowd`),
  `dfpn/pause.rs` (copied), `Guide::helper`, memo split per thread
  (1 MB / N), proof need counted per thread; `Threads` value, flag, key.
- **P7**: `run_bench.py --candidate-threads N`; `ab.py`/`identity.py`
  `--cpu` take a CPU list (default `1`); tests.

## Scope changes and decisions (Detail)

- The equal-threads line is an `ab.py` reading: `run_bench.py` refuses a
  reference `--threads 4` on `best-v1` (selected at one thread).
- Proofs need is counted once per thread (no change at `N <= 4`, 10 s).
- `--json` `memo_mb` reports the plan's share; hits are thread 0's.
- `scripts/build_bin.sh worktree` now skips deleted tracked files.
- A one-thread wall check after each stage (guard cells) caught a 0.9% cost
  from the crowding closure at one thread; the fix gave 0.9985.

## Problems

- `18985` at 4 threads: 17 of 28 runs 0.47–0.65 s (one thread 2.09 s), 7
  took 2.6–5.2 s, 4 found no win in 10 s. provari `m4t` is unstable there
  too. Leading hypothesis, untested: threads trade a winning line found by
  one thread for crowded numbers in the others, and the root's
  first-to-settle rule waits on a thread that wandered.
- The 4-thread A/A reads 1.0077 but 10 of 20 cells spread 20% or more:
  threaded single-cell factors need many repeats.

## Open parts and missing tests

- P9 (default switch) waits for question 1; P10 closure.
- No `instructions:u` on a PMU host for the one-thread path.
- No test pins a threaded upper bound on wall; the `18985` tail has no test.
- `dfpn/mod.rs` is 11.8 KB, over only through its `//!` docs (code 4.4 KB).

## Next steps

1. Plan 2: the `18985` stall (node census per thread, refresh and spread
   settings), then the default switch if question 1 is yes.
2. Re-read the guard, `matched-v1` and held-out lines on this host when the
   default switch books its rows.
