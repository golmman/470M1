# Report 1 — S1: the cost table, with S2

**Plan:** [plan1](plan1.md). **Session:** execution, 2026-12-08.
**Elapsed time:** ~1.2 h in one sitting: preflight, S2 and builds ~15 min,
measurements 27 min (19:53–20:20 UTC), attribution, sizing and docs ~30 min.
**Status:** executed; gates 1, 2, 4–7 passed, gate 3 passed except
callgrind (diagnostic only); the stop rule says `solo` continues.

## Owner summary

1. **Did it work?** Yes. We now know where our one-thread run is slower,
   and four measured levers together reach 0.94x provari's time on paper,
   so `solo` continues.
2. **Where are we?** Headline unchanged: **1.083x** provari's time on one
   thread (re-read 1.084x today, same program), target below 1.0x.
3. **Surprise.** The largest per-position gap is in the move rules, not the
   learned guide; and the cheapest big lever is at start-up: our program
   spends about 2.9 ms of each run reading the learned guide's data.
4. **Needed from you.** **Direction (question 7): next plan on the
   start-up data read (recommended) or on our longer proofs?** The two
   estimates are equal within error (0.045 and 0.049 on the score); the
   start-up cost is measured and leaves the search unchanged, the longer
   proofs are a ceiling that two earlier plans missed. If you say nothing:
   the start-up data read. Question 6 is still open: its default (yes, a
   start-up cut counts, with the long positions' score beside it) holds.
5. **Next.** Plan 2: read the learned guide's data without parsing it,
   start-up A/A then A/B, both checkers on every claim.

## Goal and verdict

Met. The plan expected no gain and a verdict hinging on whether the start-up
cost had a removable part of about 3 ms; it has 2.9 ms of CPU in the guide's
data parse, but the verdict does not hinge on it: without that lever the
combined estimate is still 0.980. No product code changed; the measured
binary has parallel plan 3's digest.

## Gates

| Gate | Rule | Result |
| --- | --- | --- |
| 1 No product change | `git status` only `docs/`, `bench/`; nodes and mate equal plan 3's | **pass**: `solo1` = `final` (`64012768…`); 0 differences in mate, nodes, `child_evals` over 20 cells x 2 sides |
| 2 Correctness, tests | `make test` green; claims accepted by both checkers | **pass**: green (180 cargo, 53 python tests); 20/20 candidate proofs accepted by both, 20/20 reference proofs by `provari check`; no veto |
| 3 Instrument | line-tables builds equal plain; walls ±5%; ≥ 8,000 samples; other ≤ 3%; callgrind trees equal | **pass** except callgrind: counters equal on every profiled run; each run's `ms` 1.000–1.038 of plain; min 9,672 samples; other ≤ 2.5% (provari), 1.1% (ours). **Callgrind fails**: 6 of 8 trees differ (below) |
| 4 Gap reproduced | long W 1.1396 ± 0.04, `ms`-based P 1.0727 ± 0.03 | **pass**: 1.1407, 1.0738 |
| 5 Closure | unsampled Δ ≤ 0.02 us/node | **pass**: −0.0003 mean, at most 0.0028 on a cell |
| 6 Noise floor | one sign on ≥ 10/12, \|Δ\| ≥ 0.02, above the range | rules and guide read; search (+0.015), table (+0.016), other (−0.01999) not |
| 7 Stop rule | counted levers combined < 1.0 | **continue**: 0.9385; at half of each 1.0111 |

## Results

Evidence: [`measurements/plan1/`](measurements/plan1/README.md); commands
in `readings.sh`, sizing in `sizing.py`.

**Time per node** on the 12 long positions: provari 1.595 us, ours 1.712
(+0.116, +7.3%). The gap by area: rules **+0.061** (11 of 12 positions),
guide **+0.048** (12 of 12), search +0.015, table +0.016, other −0.020
(likely attribution: library frames without a caller), the rest within
±0.004. Guide and search read as one sum (the feature step sits in each
side's search files): +0.063.

- **Rules.** Ours 0.834 us/node: 0.54 in `atomic-movegen`, 0.29 in our
  `board.rs` and `moves/`. The gap varies by position (−0.005 to +0.150,
  largest on `dfc0`, `8ac9`, `1051`), so it follows which positions the
  search visits, not a flat per-node tax. Callgrind (diagnostic) agrees on
  instructions: ours more on `61e7` and `dfc0`, fewer on `db6a`.
- **Guide.** `change_rows` (the first layer's incremental update) is 0.153
  us/node against provari's 0.100. Callgrind gives ours about 3% more guide
  instructions per node, the profile 13% more time: slower work, likely
  memory traffic, not more work.
- **Start-up** (`e026`, median wall): provari 10.35 ms, ours 11.55. Our
  learned guide's set-up is 9.71 ms (11.55 − 1.83 with the hand guide),
  provari's 5.26 (10.08 − 4.82); our base without it is 3 ms cheaper than
  provari's. The profile puts 2.9 ms of our start-up CPU in the guide's
  data parse (`many<1, i8>` 2.55 ms) and 7.4 ms in the kernel (provari
  6.7), likely page faults on that data (2,762 faults, 263 with the hand
  guide; kernel functions are hidden here).
- **Nodes.** Census on all 20: longer proofs carry log node excess 0.93,
  wider −0.62; the longer class at parity reads 1.0349.

## Lever table (gate 7)

Score from 1.0838 (the session, modelled); each lever alone, at its estimate.

| # | Lever | Basis | Estimate | Score | Cheapest decisive experiment |
| --- | --- | --- | ---: | ---: | --- |
| 1 | longer-proof nodes at parity | census longer class | −0.049 (ceiling) | 1.0349 | `PD23`'s length-capped first pass on the 7 longer cells: node ratio and wall per cell |
| 2 | guide data read without parsing | start-up arm (9.71 ms ceiling), profile 2.88 ms | −0.045 | 1.0384 | borrow the bundled weights in place (or lay them out at build time); `ab.py` on `e026`, 20 interleaved, A/A first; second arm `MADV_HUGEPAGE` for the faults |
| 3 | rules at parity | read area +0.061 us/node | −0.032 (ceiling) | 1.0516 | per-function split on `dfc0` and `69b38` (largest and smallest gap) to name the `atomic-movegen` and `moves/` functions; asks go to a `wishlistN.md` (S4) |
| 4 | guide at parity | read area +0.048 us/node | −0.025 (ceiling) | 1.0587 | `change_rows` row layout or prefetch prototype, `instructions` vs wall on `core` |

Combined **0.9385**; half of each **1.0111**; without lever 2 0.9804;
without lever 1 0.9829. All four stay; lever 2 is the only one that is a
measured cost rather than a parity ceiling. Not counted: search, table and
other (under the noise floor), the wider class (the tie-order artifact of
guided report 22), and the arms' "guide set-up at provari's" (1.0106): it
compares hand arms that do not do the same work.

## Scope changes (Detail)

- `solo1` was built under its own name, so `final` stays; equal digests.
- Start-up arms use `ab.py`'s rusage (wall, page faults, CPU) instead of
  `perf stat` (`PD22`).
- Gate 3's wall check reads each profiled run's own `ms`: the wall around
  `perf record` adds perf's start-up.
- `69b38` took 5 profiled repeats per side to pass 8,000 samples
  (`--min-samples`).
- A per-file split was added to `profile.py` after the main profile and
  read from a 1-repeat run (`files.json`).
- The start-up lever's estimate is the guide's parse CPU, not the plan's
  "parity with provari's guide set-up", for the reason under the lever table.
- Callgrind was kept as a diagnostic after it failed gate 3, rather than
  cut.

## Problems, open parts, missing tests

- **Callgrind trees differ.** `--seconds 600` raises both programs' proof
  share (`proofs_needed` scales with seconds), shrinks the table and changes
  the tree; provari's `18985` searched 10.0 M nodes instead of 1.23 M. The
  trap is now in `gotchas.md` and the tool's blind spots.
- `profile.py` had two bugs found by this session's runs (`--max-repeats`
  capped `--repeats`; provari's null `child_evals` crashed `report`); both
  fixed with tests before any number was read; the 8-run fixed profile was
  re-run with 30.
- Not seen: cycles or cache misses (no PMU), kernel functions (hidden), the
  owner of the "other" library frames.
- A two-sided row's README prints "candidate `hand`" for `--candidate-defaults`
  rows (pre-existing in `run_bench.py`); cosmetic, not fixed here.
- `profile.py callgrind` is tested on synthetic files only.

## Next steps

1. Plan 2 on question 7's answer (default: the guide data read), A/A then
   A/B on start-up, keep bar pre-registered, both checkers on every claim.
2. Then the longer proofs (lever 1), then rules (lever 3, with a wishlist),
   then guide (lever 4).
