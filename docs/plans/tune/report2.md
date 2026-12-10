# Report 2 — T2: adopt `EF_B`

**Plan:** [plan2](plan2.md). **Session:** execution, 2026-12-09/10.
**Elapsed time:** ~1 h 50 min of work: 22:50–23:50 UTC (tool, value
pick, `EF_B` 16 build, golden, A/A, keep A/B), the owner's answer
overnight, 08:00–08:40 (`EF_B` 8 build, A/B, rows, stress, `make
test-full`), then the report.
**Status:** executed; `EF_B` 16 failed gate 6; on question 17 `EF_B` 8
was re-read and passed gates 1–7: **`EF_B` 5 → 8 adopted**.

## Owner summary

1. **Did it work?** Yes, on the second value. The constant now set to 8
   makes the search examine a fifth fewer nodes on the long positions,
   and every proof passed both checkers.
2. **Where are we?** Headline **0.738x** provari's time on one thread (was
   0.887x), target below 1.0x: met. Goal score **0.191x** with all cores
   (was 0.207x), target 0.5x or less.
3. **Surprise.** The value the trials picked, 16, cut the long positions'
   time by a third but slowed the short ones by 14%, so it failed the keep
   rule. The trials had already shown that on our short positions. The
   pick rule read only the long ones. Also, the held-out positions
   barely moved (0.840 → 0.845).
4. **Needed from you.** Nothing. Question 17 (Direction) is answered:
   re-read with 8.
5. **Next.** Close `tune` (T4: report and the three audits), then `speed`
   plan 2 with a profile re-trained on the new search, then `proof-db`.

## Goal and verdict

Goal: ship T1's lever as the compiled default, at 8 or at a larger value
that beats 8 on fresh seeds, if it lowers the one-thread score. **Met at
8**, after 16 failed. Against the plan's estimates:

- value: 8 kept ~60%, 10–16 ~40% → gate 2 chose **16**, gate 6 rejected
  it, and 8 was re-read (question 17);
- keep A/B vs today's program: strong ~0.91 → **0.8115**, long ~0.85
  → **0.7988** (nodes 0.8112), short ~0.99 → **0.7549**;
- headline ~0.80 (0.76–0.86) → **0.738**, below the band; goal score
  0.19–0.21 → **0.1908**; held-out 0.75–0.95 → **0.8452**; guard
  0.72–0.88 → **0.9205**, above the band.

## Gates

| Gate | Rule | Result |
| --- | --- | --- |
| 1 Correctness | `make test-full` green; every claim and stress proof accepted by both checkers | **pass**: 498 Rust + 82 Python tests, veto: fixtures accepted, controls rejected; 163 row claims and 87/87 stress proofs accepted by both; 48 claims on the 16 build also accepted |
| 2 Value | seeds 7–9; v ≠ 8 at ≤ score(8) − 0.03 → seeds 10–12 | 8 **0.784**, 10 0.738, 12 0.656, 16 **0.612** → seeds 10–12: 16 **0.662** vs 8 0.854, U 0.621, 0 lost long cells → **16** |
| 3 Build | diff; 0 profile warnings; `TUNE_EF_B` on `tune` = shipped tree | **pass** (16 and 8): warnings 0, `make release` = `ef`, `tune` 48/48 on `tree-v2`. The diff grew (see Scope changes) |
| 4 Tree | `ef` mismatches `tree-v1`; `tree-v2` 48/48 twice; guard repeats identical | **pass** (16 and 8): 0/48 on `tree-v1`, 48/48, 6/6 repeats identical |
| 5 Host | A/A `pgo` vs `pgo`: strong, long within 0.01, short within 0.02, ≤ 5 unstable | **pass** at 5 long repeats: 1.0017, long 1.0024, short 1.0009, 4 unstable |
| 6 Keep (16) | strong ≤ 0.97, long ≤ 0.95, short ≤ 1.05, 20/20; threaded ≤ 1.02 | **fail**: strong 0.7865, long 0.651, short **1.1407**; threaded 0.808 |
| 6 Keep (8) | the same bars | **pass**: 0.8115, long 0.7988, short 0.7549, 20/20 found; threaded 0.9067, 0 stalls either side |
| 7 Rows (8) | coverage ≥ reference's; held-out ≤ strong + 0.15; guard ≤ 1.05; goal score ≤ 0.5 | **pass**: 20/20 vs 20/20; held-out 0.8452 (+0.107); guard 0.9205; goal score 0.1908 (24/24), held-out 0.2218 (5/5) |

## Results

Evidence: [`measurements/plan2/`](measurements/plan2/README.md).

| Reading | Value |
| --- | --- |
| Headline, `goal-v1` strong vs `m1t`, 3 repeats | **0.738**, 20/20; short 0.5757 (7), mid 0.8559 (2), long **0.8414** (11) = nodes 0.8764 × time per node 0.9622 (was 1.0472 = 1.0804 × 0.9722) |
| Held-out | **0.8452**, 5/5 (was 0.8400) |
| Guard, hand guide vs provari's | **0.9205** (`core` 0.8941, `1eb8` 1.0291, `db6a` 0.8476; was 0.8024) |
| Goal score, `best-v1` defaults, 5 repeats | **0.1908**, 24/24; without `18985` 0.1936 (its factor 0.1366); held-out 0.2218 |
| T1's risers (`best-v1`, before → now) | `3004` 0.196 → 0.218, `d5fc` 0.179 → 0.222, `ca6a` 0.171 → 0.161 |
| Proof length, `goal-v1` strong | 447 moves over 20 wins vs the reference's 450 (shorter 7, equal 7, longer 6); before 461 |
| Hand guard pair `ef`/`pgo`, 20 repeats | 8: **1.1506**; 16: 1.1253 (diagnostic) |
| Threaded `ef`/`pgo`, `best-v1`, defaults | 8: 0.9067 (12 claimed, `18985` unstable); 16: 0.7909 |

- **Why 16 failed.** On the seven short positions 16 grows the tree. Their
  node ratio is 1.17 on seed 0, and 1.19 and 1.16 on seeds 7–9 and 10–12.
  At 8 they read 0.90 and 0.84. Gate 2's score reads the long pairs only.
  Its short diagnostic pooled all 60 short cells, mostly `atomic_solver`
  fixtures, and read 0.98, which hid this. `4445` alone reads 2.60 at 16.
- **Held-out.** Strong gained 17% and held-out did not move (+0.6%). The
  bar is met (the delta is +0.107 against 0.15), but the gain is mostly
  on the cells we tune on. Five cells: `core` 1.087 and `62e7` 1.016 are
  above 1.
- **The hand guide pays.** The hand path uses EF-PN's formula with the
  same `EF_B`. Against today's program it is 15% slower (pair 1.15), and
  the guard ruler moves 0.80 → 0.92. That is inside its bar, but it was
  never probed before this plan.
- **Per-cell costs at 8.** On the A/B, `8ac9` reads 1.47 (mate 27 → 37)
  and `3f93` 1.18. 19 of the 20 headline cells are still faster than
  provari's.

## Scope changes

- **Question 17 (Direction, answered: re-read with 8).** 16 failed gate 6.
  8 was built and read on the same A/A and base, with gate 6's bars
  unchanged. 16's evidence is kept (`*-16`). This was a second try at the
  same gate, a mild multiple-testing risk. The short-band data from the
  seeds supported it before the run.
- **Two more test edits (Detail).** The probe's "no pinned counters in
  `cargo test`" was wrong. `seed_zero_keeps_the_core_tree_unchanged` and
  `one_thread_repeats_exactly` pin the core tree, so both were re-pinned
  to 8's counters. `tree-v2` and the `TUNE_EF_B=8` run cross-check them.
  `progress_is_on_stderr…` assumed `DEEP` outlasts the first progress
  tick. At 16 the hand guide proves it in about 1 s, so the test now uses
  the start position, which no tuning will prove in 2 s.
- **`sweep_score.py` groups (Detail).** `--group NAME=FILE` names S and U.
  Sweep results do not record cell groups.
- **`gates.py` (Detail).** The gates were written before the A/A. The only
  later edit unwrapped `identity.py`'s `expect`/`repeat` keys. Its
  interpretations are in its docstring.

## Problems, open parts, missing tests

- The value pick did not read the bench's short cells. A later pick should
  gate on the short positions in the sets, not on a pooled diagnostic.
- `tree-v2` was first written from 16 and then rewritten from 8. The
  16 golden is kept at `identity-16/tree-v2-16.json`.
- The threaded pair claims 12 of 24 cells (12 unstable at 8 threads), so
  its geomean is thin.
- One aarch64 host; the re-trained profile is aarch64 only; x86 unread.
- No test pins `EF_B`'s value. The unit test checks the formula. The
  pinned counters and `tree-v2` catch a value change.

## Next steps

1. **T4: close `tune`** with its report and the three audits. Candidates
   for the closure's ideas: values 10–12 with a short-cell bar (16 cut the
   long positions' time by a third); a separate weight for the hand path
   (the guard pair costs 15%); the fresh-vs-explored ratio (plan 2's
   blind spot).
2. `speed` plan 2 (accumulator tiles) on the new search. Its same-search
   gate now names `tree-v2`.
3. `proof-db` after both (`PD27`, `PD28`).
