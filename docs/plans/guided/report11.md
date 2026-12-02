# Report 11 — `G8`: provari's guide kernels

**Plan:** [`plan11.md`](plan11.md) (`G8`, lever L3). **Session:**
plan→execution, 2026-12-02. **Elapsed time:** ~1.5 h, including data, three
builds, the tree check and the rows. **Status:** executed on x86_64. Gates
1–3 and 5–8 passed. Gate 4 passed except one test that also fails on HEAD
(below). Adopted, row booked.

## Owner summary

1. **Did it work?** Yes. With provari's fast guide code, one thread takes
   1.07x provari's time instead of 1.71x on this machine. The search is
   unchanged.
2. **Where are we?** Re-baselined, Apple aarch64 -> this x86_64 machine,
   because the session ran here. On one thread, defaults: **1.07x**
   provari's time, 19/20 proved. Before: 1.71x, 16/20, re-read here (1.58x
   on the Apple machine). Target: below 1.0x.
3. **Surprise.** The old code read 1.71x here, not the expected 2.0–2.3x.
   Per node we are now within 5% of provari (0.95–1.14x per position).
   Three positions we used to miss at the time limit are proved again.
4. **Needed from you.** Nothing.
5. **Next.** Find where the remaining 7% goes: about 5% is time per node
   and 1.5% extra nodes. Plan 10's per-node split, re-run on the new
   code, picks the next lever.

## Goal and verdict

Goal: make the learned guide's time per node match provari's on the
measuring host by copying provari `v0.5.0`'s AVX2 kernels behind run-time
detection. The trees must not move. **Met.** Candidate / re-baseline
**0.6248** (gate 5: ≤ 0.65 is on target). The expected outcome was
1.05–1.15x. The row reads **1.0664**.

## Results

Evidence: [`measurements/plan11/`](measurements/plan11/README.md); gate
figures in `analysis.json`.

| Reading (`goal-v1`, cap 10 s, `m1t`) | Base (re-baseline) | Candidate |
| --- | ---: | ---: |
| strong coverage, geomean | 16/20, 1.7068 | **19/20, 1.0664** |
| the 16 cells both prove | 1.7068 | 1.0451 (0.6124x) |
| held-out | 5/5, 1.6712 | 5/5, **0.9999** |
| `core` time per node vs provari | 1.969 | **1.048** |
| `core` `instructions:u` | 18.471e9 | **8.628e9** (0.467x) |

- **Coverage.** Three cells that the base misses at the cap are proved
  again: `1afa6ba696a7`, `b9a7ed7eb368`, `c2bf494a61e0`. `1051b3d28a27`
  stays censored (bound 1.0937), as on every earlier row.
- **Time per node** on plan 10's four cells, ours / provari's: 1.100 /
  1.096 / 1.035 / 1.048 (plan 10: 2.56 / 2.25 / 1.97 / 1.99). On all 24
  claimed cells: 0.95–1.14.
- **Factor = time per node × node ratio.** Over the 19 claimed cells the
  geomeans are 1.0509 × 1.0147 = 1.0664: the rest of the gap is mostly
  per node. The cells above 1.2 (`dfc0` 1.49, `b9a7` 1.35, `dd3f` 1.32,
  `61e7` 1.27, `8896` 1.26, `c2bf` 1.25) are 1.05–1.14 per node, so nodes
  make most of their factor. Three of them have longer proofs (34/32,
  29/25, 31/24 against provari's mates).

## Gates

1. **Bit-exact. Passed.** `kernels_as_portable` passes on this AVX2 host
   (`env.json`). It uses upstream's seed and trials, compares each
   dispatcher with its portable twin, and adds `list`. `model_parity`
   passes with `data/` present.
2. **Same tree. Passed.** The 21 cells proved by both binaries have equal
   nodes, `child_evals`, mate and `.pvr` bytes. `tree-check.json` checks 5
   cells × {default, `--guide hand`} with proofs: 10/10 equal, 10/10
   accepted by both checkers. The candidate's `child_evals` equal plan 9's
   cell for cell. The guard's `.pvr` files equal plan 9's.
3. **Claims. Passed.** 19/19 strong, 5/5 held-out and 3/3 guard candidate
   proofs were accepted by `470MI check` and `provari check`, and `make
   veto` passes.
4. **Tests. Passed, but one test fails on HEAD as well.** Lint, the
   licence gate (unchanged), all unit and integration tests, the slow
   tests, `make unsafe-feature` and `make veto` are green.
   `tests/logging.rs::info_prints_one_summary_and_debug_adds_lines` fails
   under the parallel suite on this 4-CPU host. It wants a mate in 1
   logged at `0.0s` and gets `0.1s`. A pristine `git archive HEAD` tree
   fails the same way. The test passes alone and with `--test-threads=1`.
   The kernels do not cause it: that test runs `--guide hand`.
5. **Wall. On target:** 0.6248 ≤ 0.65. Coverage 19/20 is above the
   re-baseline's 16/20. Provari proved 20/20 in both sessions.
6. **Mechanism. Passed.** Time per node is 1.035–1.100 against the ≤ 1.25
   limit. `instructions:u` on `core` fell 53%.
7. **Held-out and guard. Passed.** Held-out is 5/5 (the re-baseline also
   5/5) at 0.9999, below the strong 1.0664 + 0.15. Guard 3/3 at **0.9491**
   (≤ 1.05).
8. **Docs. Passed.** Every figure traces to `measurements/plan11/`. This
   report is under 12 KB, and the new source files are under 10 KB
   (largest 8.4 KB).

## Scope changes and problems

- **Order (Detail).** The port and tests ran first. Then base and
  candidate were measured back to back (20:36–21:00 UTC), with no compile
  or test running during the timed runs. That is a closer same-session
  pair than the plan's order, which had a build between the two readings.
- **Layout (Detail).** The kernels are in `guide/nnue/avx2/{mod,layer,dense}.rs`.
  `avx2::list` takes `values` and `chunks` and returns the counts, so
  `Transformed`'s fields stay private. Upstream asserts carry `invariant:`
  messages. `avx2::fill` is not ported: our `fill` is test-only.
- **`core` time per node** comes from `core_runs.py` (3 interleaved plain
  repeats), because `core` is not in `goal-v1`.
- **Driver finding.** `counters_identical` mixes the reference's counters
  with the candidate's, so it reads `false` whenever both sides prove.
  Plan 9's summaries show the same. `analysis.py` checks the candidate's
  repeats on their own: all identical.
- **Cap moves the tree.** At 120 s (the tree check) `memory::split` gives
  the table less of the 192 MB, so `1afa6ba696a7` proves in 33 moves, not
  37. Both binaries agree at both caps. The cap is part of a row.

## Blind spots

- One CPU family. On aarch64 the guide is still portable and gains
  nothing; plan 9's 1.58x there is not re-read.
- AVX2 only; no AVX-512 or VNNI path (provari has none either).
- This row is per host. Its 1.07x does not compare with plan 9's 1.58x.
- The remaining per-node 3–14% is not attributed here.

## Missing tests

- The `logging` timing test needs a margin or a serial run. That is a fix
  for the next code plan.
- `run_bench.py` has no test that `counters_identical` reads one side's
  repeats only.

## Open parts and next steps

- **Option 1 (Recommended):** re-run plan 10's per-node census on the
  candidate (`core` and the four cells) to attribute the remaining 5.1%
  per node. Plan 10 had the model step (scalar on both sides) and
  numbers/iteration at +4.5% each of the old gap. Estimated gain: up to
  5%, which reaches about 1.015x. Cheapest decisive check: the `core`
  census alone.
- **Option 2 (changes the formulation):** below 1.0x without per-node
  work, through smaller trees on the long-proof cells (`889610a7f3d7`
  31/24, `61e7a0c5244b` 29/25, `18985b7b1ff9` 28/23). Estimated gain: up
  to the node-ratio share, 1.5% of the geomean. Not enough on its own.
- **Option 3:** the NEON + dotprod arm on the Apple host, when a plan
  runs there.
