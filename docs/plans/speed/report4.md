# Report 4 — V7: the profile refresh

**Plan:** [plan4](plan4.md). **Session:** execution, 2026-12-13.
**Elapsed time:** ~2.5 h (preflight 15 min, train and builds 15, A/A 25,
A/B and guard 45, proofs and identity 20, rows 45, gates and docs the rest).
The plan's 5.5 h estimate was generous.
**Status:** executed; **V7 adopted**. Gates 1–7 pass. A ledger row is booked.

## Owner summary

1. **Did it work?** Yes. Retraining the committed profile on the current
   tree is 9.4% off the long band with identical counters and proof bytes;
   the new profile is in `pgo/` and `make release` reproduces the measured
   binary.
2. **Where are we?** Headline **0.755x** provari's time on one thread (was
   0.826x; target below 1.0), goal **0.240x** with all cores (was 0.238x;
   target 0.5 or less), guard **0.955x** (was 1.102x; target 1.05 or less).
   The first two are below target; the guard now meets its target.
3. **Surprise.** The refresh brings the hand guard under 1.05 as well
   (0.955), so the stale profile was costing the hand path more than the
   model path. The same-session old headline reads 0.783, not 0.826: part
   of the apparent move is session drift, not the profile.
4. **Needed from you.** Nothing. Direction is pre-registered: V3 next, then
   `proof-db`.
5. **Next.** V3, the upstream castling-rights ask.

## Goal and verdict

Goal: replace the committed profile with one trained on the current tree,
same search, if it lowers the long band by the pre-registered bar and the
headline does not regress; otherwise record the refresh negative and leave
`pgo/` untouched.

Met. The fresh profile is **0.9060** on the 20-repeat long band (bar 0.95),
0/12 cells worse than 1.01, every counter and `.pvr` byte identical. The
headline moves **0.7828 -> 0.7551** (old and new in the same session; on the
17 cells both rows claim, 0.8280 -> 0.7551), held-out is **0.8932** against a
0.9051 bar, the guard row is **0.9549**, and the goal score is **0.2404**.
The profile is adopted and gate 6 reproduces the measured digest.

## Results

Evidence: [`measurements/plan4/`](measurements/plan4/README.md); commands in
`readings.sh`, gates in `gates.json`.

| Reading | Value | Evidence |
| --- | ---: | --- |
| Profile | `52cd23a5…`, commit `483b30e`, 10 runs, LLVM 23.1.5 | `builds/trained-profile.json` |
| A/A long, 20 repeats | **0.99972**, max `\|r−1\|` 0.00470 | `aa/long.json` |
| A/A short, 5 then 20 repeats | 0.9756 then 1.0784, 3/4 unstable | `aa/short*.json` |
| **A/B long, 20 repeats** | **0.9060**, worst cell 0.9125 | `ab/long.json` |
| A/B short, 5 repeats | 0.9685, `ae87` 1.1217 unstable | `ab/short.json` |
| Guard candidate/old | **0.8703** (`1eb8` 0.8854, `core` 0.8679, `db6a` 0.8580) | `guard/cand-vs-base.json` |
| Guard vs provari, 5 repeats | **0.9396** | `guard/cand-vs-provari.json` |
| Guard row, 3 repeats | **0.9549** (`1eb8` 1.0690, `core` 0.9281, `db6a` 0.8777) | `guard/row/` |
| Defaults candidate/old | **0.9137** (13/24 claimed, 0 stalls) | `threaded/` |
| **Headline, old / new** | **0.7828** (19 claimed) / **0.7551** (17 claimed) | `goal-strong-old/`, `goal-strong-new/` |
| Headline on 17 common cells | 0.8280 -> 0.7551 (0.912) | same |
| Headline long band | 0.9309 -> **0.8427** = nodes 0.878 × time/node **1.0697 -> 0.9682** | same |
| Held-out, new | **0.8932** (4/5; bar 0.9051) | `goal-held-out-new/` |
| **Goal score, old / new** | **0.2471** (15/24) / **0.2404** (17/24) | `best-strong-old/`, `best-strong-new/` |
| Goal score, 15 common cells | 0.2471 -> 0.2306 (0.933) | same |
| Release digest | `01343361…fd2c32`, 0 warnings | `builds/release-adopted.json` |

- **Correctness.** `make test-full` green; `tree-v2` **48/48** for the
  baseline and **48/48** for the adopted binary at CPU 4; 19/19 `.pvr`
  byte-equal and accepted by `470MI check` and `provari check` (16 A/B cells
  plus `1eb8`, `core`, `db6a` hand). Every claim in every row accepted
  (reference proofs by `provari check` with tablebases).
- **Why it wins.** The node ratio is unchanged (long 0.878 both rows); time
  per node falls 1.0697 -> 0.9682. The committed profile was trained at
  `8e5134c` with 10 dirty files and rustc 1.100.0; the current tree is
  `483b30e` on 1.100.1. The refresh is data only: no source change.
- **Coverage moves the goal number.** The goal row claims 17 cells, not 15;
  `ae87` (0.4885) and `4445` (0.2210) joined. On the 15 cells both rows
  claim the new binary is 0.933 of the old, so the goal number's small rise
  from 0.2377 is coverage, not a slowdown.
- **Session drift.** The plan's readback was 0.8263 from speed plan 2; this
  session's old row reads 0.7828. The booked comparison is the same-session
  one (0.7551 vs 0.7828, and 0.8280 vs 0.7551 on common cells).

## Scope changes

- **`HEAD` is the docs commit.** The plan names `4600858`; the owner
  committed the plan as `483b30e`, so the trained profile records
  `source.commit` `483b30e`. The commit is docs-only and `git archive HEAD`
  is the measured tree.
- **Untracked evidence dir at training time.** The only `git status` entry
  was this plan's `measurements/plan4/`; `pgo_train.sh HEAD` exports
  `git archive HEAD`, so no untracked file entered the build.
- **Profile path is not in the binary (Detail).** A second candidate build
  from another profile path gives the same digest, so gate 6's `make release`
  check is meaningful; recorded in `builds/`.
- **Guard row repeats (Detail).** The bookable guard row is the driver's
  3-repeat row; the 5-repeat `ab.py` diagnostic is recorded beside it, as in
  speed plan 2.
- **Rows before the copy (Detail).** The gate 5/7 rows ran on the `/tmp`
  candidate before the profile was copied into `pgo/`; gate 6 then showed
  `make release` on the adopted profile is the same digest `01343361…`, so
  the booked rows are the product binary.
- **A/A short resize (Detail).** The plan allows one resize; 5 -> 20 repeats
  still misses 0.02 and leaves 3/4 unstable, so the short band carries no
  factor.

## Problems and open parts

- The long A/A's largest per-cell deviation is 0.00470 (`61e7`), above the
  0.004 bar, while the band geomean is 0.99972. The plan's gate is the band;
  the per-cell figure is recorded as a diagnostic and the keep A/B (0.906) is
  far outside it.
- The headline and goal rows claim different cell sets for old and new
  because provari's own spreads cross 20% on different cells; like-for-like
  figures on the common cells are in the table.
- No PMU; no x86 profile; one host. The profile is trained on six `high200`
  cells outside every set, so held-out is the generality check.

## Missing tests

- No x86 profile: an x86 host builds plain and says so, as before.
- No repeat of the refresh on another tree: the stale-profile rule
  (`initiative.md` risks) still relies on a plan touching hot code re-training.

## Next steps

1. **V3 — the upstream ask.** `wishlistN.md` for the castling-rights fast
   path and any other `atomic-movegen` cost the fresh profile names.
2. **V2 revisit (`plan2a`)** stays separate.
3. **`proof-db`** (`PD28`) follows V3.
