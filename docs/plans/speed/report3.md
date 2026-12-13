# Report 3 — V4: the children layout

**Plan:** [plan3](plan3.md). **Session:** execution, 2026-12-12.
**Elapsed time:** ~4 h (preflight 20 min, probe and scratch counters 40,
candidate and builds 40, A/A and A/B 100, proofs and docs the rest). The
plan's 5 h estimate held.
**Status:** executed; **V4 negative**; no ledger row; the guard diagnostic is
recorded. Gates 1–4 pass, gate 5 passes on the long band and fails on the
short, gate 6 is the negative, gate 7 is not applicable.

## Owner summary

1. **Did it work?** No. The split children layout is 0.5% slower on every
   long cell; the 9% the candidate showed is a stale profile refresh, not V4.
2. **Where are we?** Headline **0.826x** provari's time on one thread,
   unchanged; goal **0.238x** with all cores; guard **1.11x**. The first two
   are below their targets; the guard is above its 1.05 target on this host.
3. **Surprise.** The committed profile is stale: retraining it on the
   unchanged tree is worth **9.25%** on the long band, far more than any
   layout change. The plan's premise that the baseline kept a profile trained
   on HEAD was false.
4. **Needed from you.** **Direction:** insert a profile-refresh plan before
   V3? Recommendation **yes**; it is a measured 9% for a data-file change and
   needs its own gates. If you say nothing, plan 4 is the profile refresh.
5. **Next.** Plan 4 retrains the committed profile on HEAD and runs the full
   headline, held-out, guard and goal-score gates; then V3.

## Goal and verdict

Goal: cut `combine`'s time per node on the long band by making the child list
read less, without moving a counter or a proof byte, **or** record V4
negative with evidence and hand the next lever to V3.

The second outcome was reached. Gate 3 passed — `combine` self is 0.170/0.167
us/node, **7.0–7.1%** of node time, and the conservative gap to provari is
**+0.0115 us/node** — so the candidate was built. The candidate with its own
retrained profile reads **0.9093** on the 20-repeat long band, but the same
layout with the committed profile reads **1.0050** (all 12 cells worse), and
unchanged HEAD with a freshly trained profile reads **0.9075**. The gain is
the profile refresh, not V4. The plan's keep bar (0.98) fails for the layout.

## Results

Evidence: [`measurements/plan3/`](measurements/plan3/README.md); commands in
`readings.sh`, gates in `gates.json`.

| Reading | Value | Evidence |
| --- | ---: | --- |
| Probe `combine` self, `dfc0` / `1051` | 0.1704 / 0.1667 us/node | `profile/record.json` |
| Probe `combine` share of node time | 7.14% / 7.00% | `gates.json` gate 3 |
| Probe calls per node / children per combine | 1.435–1.547 / 19.1–22.0 | `calls/counts.json` |
| A/A long, 20 repeats | **0.99974**, max `|r−1|` 0.00186 | `aa/long.json` |
| A/A short, 5 then 20 repeats | 0.9261 then 0.9677, all 4 unstable | `aa/short*.json` |
| **V4 alone**, long band, 20 repeats | **1.0050**, 12/12 cells worse | `ab/v4-long.json` |
| **Profile refresh alone**, long band | **0.9075**, 0/12 cells worse | `ab/headpgo-long.json` |
| V4 + refresh, long band | 0.9093 | `ab/cand-long.json` |
| Guard, `--guide hand`, 5 repeats | **1.1068** (`core` 1.0683, `1eb8` 1.2438, `db6a` 1.0206) | `guard-check.json` |

- **Correctness.** `make test-full` green; `tree-v2` **48/48** for the
  baseline and **48/48** for the V4 binary at CPU 4; `.pvr` bytes equal and
  accepted by both checkers on all 16 A/B cells and the three guard cells
  (19 checks; `db6a` both model and hand) (`proofs.json`).
  Every A/B cell's `found`, `mate`, `nodes`, `child_evals` and `expansions`
  are identical. All builds show 0 profile-mismatch warnings.
- **Why the layout loses.** The hot read is ~20 children at a 40-byte stride
  (~13 cache lines); the dense array is ~3. But the split adds a second
  allocation and a sync on every expansion and on every child update, and the
  combine loop was not memory-bound enough to pay for it: 0.5% slower, every
  long cell. The profile-guided build's layout already hid much of the read.
- **Why the refresh wins.** The committed `pgo/aarch64.profdata` was trained
  at an older tree (`8e5134c`, dirty 10), not on HEAD. A fresh profile from
  the unchanged HEAD tree moves the long band by 9.25% with identical
  counters, proofs and tree. The plan's design 5 said the baseline kept the
  profile trained on HEAD; it did not.

## Scope changes

- **Debug-info probe build (Detail).** The release binary has no line tables,
  so `combine` is inlined into `mid` and `profile.py` cannot see it. A
  debug-info copy of the release binary (same source, PGO profile, 0
  warnings) was gated by counters and wall (`0.9994` of release) before use.
- **Attribution builds (Detail).** The plan's candidate used a profile
  retrained on the V4 tree. Two extra binaries isolate the gain: V4 with the
  committed profile, and HEAD with a fresh profile. Both are evidence, not
  product.
- **Short A/A resize (Detail).** The plan allows one resize; 5 → 20 repeats
  still misses the 0.02 bar (all four cells unstable). The short cells carry
  no factor; the keep decision is the long band.
- **A/B tool (Detail).** The A/A and keep A/B used `bench/ab.py` on the band's
  cell list, not `run_bench.py --baseline-bin`: the driver's row path needs a
  pre-registered set file, and the plan's band subset is not one. `ab.py` is
  the existing cell-subset A/B tool; it runs the same interleaved `base,cand`
  order and reports the same counters check.
- **No product code adopted.** The layout was reverted; the tree is HEAD.

## Problems and open parts

- The plan's baseline-profile premise is false: the committed profile was not
  trained on HEAD. The 9% refresh is a new lever and needs its own plan,
  gates and provenance row; it is not booked here.
- Gate 3's "gap to provari" is not directly measurable: provari's `combine` is
  inlined too. The reported gap (our `combine`+`mid` minus provari's `mid`)
  is an upper bound; its mean passes, but `1051` alone reads +0.0091.
- Gate 5's short bar (0.02) is below this host's short-cell resolution
  (spreads 12–75%). The A/A long band passes cleanly.
- The guard remains **1.1068**, above 1.05; the hand-path `EF_B` is still the
  tune backlog row.
- Missing: a PMU (no cycles or cache misses), line tables for provari, a
  second host, and a full row for the profile refresh.

## Next steps

1. **Plan 4 — profile refresh (recommended).** Retrain `pgo/aarch64.profdata`
   on HEAD, replace its provenance row, and run the plan 1 gates: `tree-v2`,
   `.pvr` bytes, headline `goal-v1` strong, held-out, guard, goal score, both
   checkers. Expected long band 0.908, headline ~0.75; confidence high on the
   long band, low on the short.
2. **V3 — the upstream ask.** `wishlistN.md` for the castling-rights fast path
   and any other `atomic-movegen` cost the fresh profile names.
3. **V2 revisit (`plan2a`)** remains separate and is not part of this plan.
4. **`proof-db`** (`PD28`) follows V3.
