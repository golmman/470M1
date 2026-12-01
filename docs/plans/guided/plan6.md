# Plan 6 — G8: the tree lever — grade the defender's replies

**Item:** G8. **Session:** plan→execution. **Status:** executed; gate 3
failed, no row. **Report:** [`report6.md`](report6.md).

## Goal

Plan 4 booked **1.5924** (19/20); plan 5 closed the child scan as a
per-node miss and names **tree shape** as the next lever. This plan runs its
cheapest decisive experiment: give the defender's replies the network grade
the attacker's plain group already gets (`--guide model --grade`), as a new
opt-in flag. L2 graded only the attacker's group and lost (1.0353 vs 0.97);
defence ordering is where a longer proof is paid for, and plan 4's candidate
proofs are longer on several large cells (`c2bf…` 37 vs 36).

This is a **tree change**: counters and `.pvr` may move under the flag.
`--guide hand` and `--guide model` without it stay byte-identical; the
default stays `hand`; no milestone claim. If the four-cell gate passes, book
one `matched-v1` strong row and held-out after; otherwise no adoption, no row,
and the lever is a finding.

## Probes (read-only, 2026-12-01, HEAD `9ab677b`)

| Fact | Value |
| --- | --- |
| Baseline | plan 4's tree, bundled `ea18febc…0882`; matched **1.5924** (19/20), held-out 1.4607, guard 1.0055; plan 5 restored it exactly |
| L2 closed | attacker plain grade **1.0353** vs `<= 0.97`, `deep-win` 1.1598; no row ([report3](report3.md)) |
| Cells | `deep-win` (mate 20) and the longest claimed proofs: `c2bf494a61e0` (37, 1.927), `1afa6ba696a7` (37, 1.580), `dfc0cc9f9cf8` (34, 2.420) |
| Grade source | provari `b87d179` `src/dfpn/atomic.rs` `grade`, `GRADED = UNGRADED = 3`; our port grades quiet attacker moves only |

## Steps

1. **Baseline (45 min).** `git archive HEAD` to `/tmp/470M1-base-plan6`, copy
   the two `data/` files, build release `--features bundled-data` to `/tmp`,
   sha256. Record hand and model counters, mates and `.pvr` on the guard
   cells, plan 4's five model cells and the four cells, three 1-thread
   repeats. A mismatch stops the plan.
2. **Flag and seam (1 h).** Add `--grade-defences` / `[prove]
   grade_defences` (default `false`), `ProveConfig.grade_defences`, the
   `--json` field, and `ModelGuide::with_grade_defences`. Widen `Guide` with
   `grade_defences` (no-op) and `grades_defences` (default `false`);
   `Hand`/`NoGuide` stay pure. Without `--guide model` it is a usage error.
3. **Grade body (1 h).** After `children` at a **defender** position, before
   `replay_threat`, grade only `fresh` children: value from
   `Network::update` (full move, not `update_quiet`),
   `transform_for(..., attacker)` and `output_for(..., attacker)`, so lower is
   better for the defender. Keep the `GRADED` lowest at their disproof; raise
   the rest's `disproof` by `UNGRADED`, capped at `1 << 24`. Proof numbers,
   order, settled children and the parent's step are untouched. Split
   `grade.rs` if it crosses the file budget.
4. **Experiment (1 h).** Same binary/session, `N = 1`, 10 s, 192 MB, seed 0,
   `/tmp` bundled: `--guide model` against `--grade-defences`, three
   interleaved repeats on the four cells. Record medians, spreads, proof
   lengths and `child_evals`. One diagnostic repeat each on `core` and
   `1051…`, not in the gate. Gate 3 decides.
5. **Row, only if gate 3 passes (1.5 h).** Add
   `--candidate-grade-defences` to the driver and its command-shape test;
   build the pinned oracle; run `matched-v1` `strong` (`--guide model
   --grade-defences` against provari `--guide model --threads 1 --seed 0`),
   then held-out after strong. Book the geomean even if `> 1.0`; every claim
   accepted by both checkers. Adopt only if strong is below **1.5924**. If
   gate 3 fails, restore the tree and book no row.
6. **Guard and report (1 h).** `--guide hand` and `--guide model` without the
   flag against step 1; `make test-full`; report elapsed time, the four-cell
   delta, the row (or its absence), and whether proof length moved.

## Tests

- **Grade parity:** fixed FEN/move set (both sides, quiet, captures, checks,
  promotions, king moves, castling, legal en passant, explosion-adjacent):
  `update → transform_for → output_for(attacker)` equals
  `Network::evaluate(pos.play(m))`, bit-exact; a mismatch is a veto. Pins
  report 3's sign bug.
- **Grade contract:** only `fresh` defender children; only `disproof`
  changes (×3, capped); proof, order and settled children do not; the kept
  set is the network's best three; `Hand`/`NoGuide` do nothing.
- **Default off:** new `--guide model` gives plan 4 counters, mates and
  `.pvr` on its five model cells; `--guide hand` gives the baseline on the
  three guard cells.
- **Config/CLI and driver:** default < file < flag; bad values, the flag with
  `hand`/`none`, and unknown keys error; `--json` carries the value; candidate
  argv includes the flag only when requested, and the digest gates still bite.
- **Determinism:** three completed 1-thread graded searches repeat counters;
  logging and proof collection do not move the tree.

## Gates (pre-registered)

1. **Correctness.** `make test-full` green: lint, licence, fast and slow,
   `unsafe-feature`, veto, differential 0/0, model parity bit-exact. Every row
   claim accepted by both checkers; disagreement is a veto.
2. **Default / guard (`PD14`).** `--guide hand` counters, mates and `.pvr`
   identical to step 1 on the three guard cells, guard geomean `<= 1.05`,
   `core` hand instructions within `+0.5%`. `--guide model` without the flag
   identical on plan 4's five model cells. The flag is the only tree mover.
3. **Decisive experiment.** Both arms prove all four cells and the
   common-cell geomean is **`< 0.97`** over three interleaved repeats. Below
   the bar: no adoption, no row, restore the tree, report the delta.
4. **Row (conditional).** If gate 3 passes, `matched-v1` `strong` states
   coverage (20/20 reference expected; 19/20 not worse), geomean, per-cell
   factors and claim acceptance; held-out after strong with coverage `>=` the
   reference's and geomean `<= strong + 0.15`. No re-run for coverage; the
   flag stays opt-in.
5. **Measurement protocol.** Cap 10 s, 192 MB, `N = 1` (`PD13`), one host
   and session, three interleaved repeats; sets and digests driver-gated; no
   earlier row rewritten; proof length beside the same-session reference
   mate.
6. **Scope and provenance.** No new guide, training, data, default switch,
   threads, tablebases, checker/proof-format change, set/cap edit or re-pin.
   One `PROVENANCE.md` row and upstream notice if the new fragment copies
   `grade`, else the licence gate confirms none is. No `wishlistN.md`.

## Reframe (the option that changes the formulation)

The milestone needs **20/20**, and only `1051b3d28a27` blocks coverage: the
reference proves it in 6.13 s, the candidate cuts at 10 s. A four-cell geomean
can pass and still leave 19/20. Option: make **coverage** the primary gate and
`1051…` the fifth experiment cell; adopt only if it flips to a proof at 10 s,
with the geomean as companion. Estimated gain: coverage 20/20 plus its factor
(now a 1.6309 bound) in the mean. Cheapest experiment: the step-4 diagnostic,
three repeats. Do not build it here; it decides whether plan 7 is
coverage-first or L3-first (guide share 35.95% of `core`).

## Effort, non-goals, risks

~5–6 h: baseline 0.75, flag and grade 2, tests 1, experiment 1, row/report
1.5. Non-goals: plain `--grade` combinations, a new guide or feature,
training/data, a default switch, threads, tablebases, a table split, a
proof/checker/format change, a set/cap edit, a re-pin, more than one
mechanism. If gate 3 fails, the reverted tree and delta are the deliverable.

| Risk | Mitigation |
| --- | --- |
| Inference eats the tree gain | the experiment is wall; per-defence `update` is measured, not assumed |
| A sign or move-type error silently reorders | full-move parity against `Network::evaluate`; mismatch is a veto |
| The default tree moves | default-off pin on five model and three guard cells |
| Four cells overfit | pre-registered gate, full strong row, held-out after; adoption needs `< 1.5924` |
| A row is read as a search win | state the tree change, proof lengths and default off |
