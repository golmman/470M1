# Report 1 — V1: the profile-guided build

**Plan:** [plan1](plan1.md). **Session:** execution, 2026-12-09.
**Elapsed time:** tool work and the first readings until ~19:03 UTC, when
the session crashed; restore and readings 19:05–21:12 (A/A twice, A/B and
rows ~1 h 45 min of that); report and docs ~20 min.
**Status:** executed; gates 1–6 passed; **V1 adopted**.

## Owner summary

1. **Did it work?** Yes. The program built with a record of its own runs
   is 9% faster on one thread, with the same search and the same proofs,
   and every proof passed both checkers.
2. **Where are we?** Headline **0.887x** provari's time on one thread
   (was 0.986x), target below 1.0x: met with an 11% margin. Goal score
   **0.207x** with all cores (was 0.245x), target 0.5x or less.
3. **Surprise.** The machine was replaced mid-plan and every temporary
   file was lost. The rebuilt programs were byte-identical, so only time
   was lost. Also, provari's hand-guide ruler improved most: 0.80 (was 0.94).
4. **Needed from you.** Nothing.
5. **Next.** `tune` plan 1, the probe of the search's constants and ε,
   as `PD28` orders; then `speed` plan 2 (accumulator tiles).

## Goal and verdict

Goal: ship `470MI` built with a profile of its own runs, search unchanged,
if it cuts the one-thread score by the pre-registered bar. Against the
plan's estimates:

- headline ~0.90 (0.88–0.93) → **0.8866**;
- long band ~1.05 → **1.0472** (= nodes 1.0804 × time per node **0.9722**,
  was 1.0752);
- short band ~0.93 of today → **0.892** of today (0.7881 → 0.7027);
- goal score 0.22–0.245 → **0.2065**, 0.2090 without `18985` (see Results).

## Gates

| Gate | Rule | Result |
| --- | --- | --- |
| 1 Correctness | `make test-full` green; every claim accepted by both checkers | **pass**: green in the new container (497 tests; veto: 9 fixtures accepted, the control rejected); 51 A/A, A/B, guard and threaded claims, 8 unclaimed-cell proofs and 104 row claims, all accepted; max wall 9.95 s |
| 2 Same search | `tree-v1` 48/48 on `pgo`; A/B nodes, `child_evals`, mate equal; `.pvr` bytes equal on 20 + 3 guard cells | **pass**: 48/48; counters and mates equal on every A/B and guard-pair cell; `.pvr` equal on 16 cells claimed in both A/A and A/B, and on the other 4 by a run of each program; guard bytes equal for both guides |
| 3 Tool | wrong or missing `llvm-profdata` exit 2; one file per run; 0 mismatch warnings | **pass**: exit 2 on `/usr/bin`'s 22.1.8, a missing tool and both variables set; 10 runs, 10 files; 0 warnings on `pgo`, 6 on a deliberately stale build |
| 4 Host resolution | A/A long `\|r−1\| <= 0.004`, short `<= 0.02`, `<= 5` unstable | **pass after the one resize**: at 5 short repeats long 1.0005, short **0.9725** (miss); at 20: long 1.0001, short 1.0016, 4 unstable |
| 5 Keep | strong `<= 0.95`, long `<= 0.95`, short `<= 1.00`; hand guard `<= 1.00`; threaded `<= 1.02`, stalls not above `close` | **pass**: strong **0.9112** (17 claimed), long 0.9066, short 0.925; hand guard 0.8528; threaded 0.9652, 0 unfound runs on either side |
| 6 Rows | headline vs `m1t`; held-out `<=` strong + 0.15; guard `<= 1.05`; goal score `<= 0.5` | **pass**: **0.8866**, 20/20 vs 20/20; held-out 0.8400 (5/5); guard 0.8024; goal score 0.2065, 24/24 vs 24/24 |

## Results

Evidence: [`measurements/plan1/`](measurements/plan1/README.md); commands
in `readings.sh`, gates in `gates.json` and `gates6.json`.

- **Same program, faster.** Against `close` (the shipped plain build),
  `pgo` reads 0.90–0.92 on every long cell and 0.91–0.95 on the short
  ones it can resolve. With hand guidance it reads 0.85 (`core` 0.86,
  `deep-win` 0.85). That is the probe's 0.904, repeated on 20 repeats.
- **Headline.** 0.8866 against `solo` plan 5's 0.9860. provari's own
  times match plan 5's within 0.4% on the same cells, so the new
  container times like the old one. Our side is 0.902 of plan 5's.
  The long positions' time per node is now **below provari's** (0.972).
  They still read 1.047 because our search is 8% larger.
- **Goal score.** 0.2065 against 0.2448. On the 23 cells other than
  `18985` our side is 0.932 of plan 5's: that part is the profile.
  `18985` itself ran 0.24–0.32 s in all five runs; plan 5 caught its
  threaded tail (2.2–2.8 s) in three of five. Without `18985` the score
  is 0.2090, was 0.2282. The paired threaded A/B (0.9652, `18985`
  unstable there) is the profile's real effect on threads.
- **`make release`** on the committed profile gives a binary identical
  to `pgo` (`657ec343…`), with no notice and no mismatch warning.

## Scope changes

- **Container reset (Detail).** After the identity step the machine was
  replaced (`0a94a44e9403` → `930c8996c999`; same kernel, 8 CPUs, cgroup
  quota). `/tmp` and rustup's `llvm-tools` were gone. I reinstalled the
  tools, rebuilt the oracle (same digest) and the tablebases (same
  manifest), and rebuilt `close` and `pgo` from the same sources and
  profile. Both came out byte-identical, so the build, tool and identity
  evidence stands. The old `env.json` is kept as `env-0a94a44e9403.json`,
  and `make test-full` re-ran here. Every timed reading is from the new
  container.
- **Gate 4 resize (Detail, pre-registered).** The short cells went from 5
  to 20 repeats (first A/A kept in `aa-r5/`). At 20 the four cells under
  30 ms flag unstable: the reference spread rule trips on a 1 ms timer.
  The A/B therefore reads the short band on 3 cells (54–128 ms). The
  unstable cells' identity is covered by the `.pvr` runs.
- **Gate script defect (Detail).** The `.pvr` byte check counted a cell
  claimed in the A/B but not in the A/A (unstable there) as a difference.
  It is now `missing`, and the gate requires every missing cell to be
  covered by the unclaimed-cell runs. Re-read with no new run
  (`logs/regate.log`, local only). The bytes never differed.
- **Profile size.** The committed profile is 1.2 MB, not the plan's
  190 KB. This list has ten runs in three configurations, while the
  probe merged six model-guide runs and lost some files. I did not
  investigate the gap. `make pgo` regenerates it.
- `decompose.json` was not written by the rows step (rc 0, no file).
  I re-ran it by hand on the same row.

## Problems, open parts, missing tests

- The profile is read on one aarch64 host. x86 builds plain and says so.
  No x86 reading.
- A profile goes stale as hot code changes. The re-train rule is in
  `gotchas.md`, and `build.json` counts mismatch warnings (6 on a
  one-line change in `dfpn/expand.rs`, so the counter is not blind).
- The A/B cannot resolve cells under 30 ms at 20 repeats. The rows
  against provari (3 repeats) still read them.
- The goal score's drop is partly `18985`'s missing tail. A goal-score
  comparison should read it apart (as here) or with more repeats.
- Still not run: `cargo test --features bundled-data` (audit 9 C1).

## Next steps

`PD28`'s order: `tune` plan 1 next (counters only, unaffected by this
build; its readback needs the new headline). Then `speed` plan 2, V2
(`change_rows` at 16 NEON registers), by its own A/A-first keep A/B,
re-training the profile first because it touches `guide/`. The stop
rule no longer applies, since V1 is adopted.
