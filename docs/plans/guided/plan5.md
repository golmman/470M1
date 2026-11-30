# Plan 5 — G8: the child scan — one scan per move

**Item:** G8. **Session:** plan → execution, 2026-11-30. **Status:** executed;
no adoption, no row (gate 3: best +0.06%). **Report:**
[`report5.md`](report5.md).

## Goal

Plan 4 booked **1.5924** (19/20); its census put **child generation 28.75%**
and **legality 16.03%** of the `core` run's instructions ahead of the guide's
35.95%.
This plan attacks that 44.8%: classify each pseudo-legal move **once**. Today
`children` asks `plain`, then `legal`, then `effect`, and `evaluate` asks
`plain` again; the generator is walked twice. Use `atomic-movegen` 2.11.0's
`EffectContext`/`PostMove` path, or a local fused scan where it cannot give the
tuple in one derivation, and pass the known `plain` flag into `evaluate`. The
change is **tree-invariant**: identical counters, mates and `.pvr` bytes. If it
clears the instruction gate, book one `matched-v1` row and, if time allows, the
missing `goal-v1` row. No tree, guide or default change; a row far above 1.0
is a measurement, not a milestone claim.

## Probes (read-only, 2026-11-30, HEAD `4d40c76`)

| Fact | Value |
| --- | --- |
| Baseline | plan 4's final tree, bundled binary `ea18febc…0882`; row 1.5924 (19/20), held-out 1.4607, guard 1.0055; plan 4's `baseline/` is the mismatch check |
| Census | `core` 498,839,387 Ir; guide 35.95%; child generation 28.75%, legality 16.03%, numbers 8.17%, table 3.79%, proof 0.80%, allocator 5.82%. Largest function `child_effect_with_occupancy` 11.34M (2.27%); `change_rows` 23.55M (4.72%) |
| Duplicate work | `quiet` is reached twice (`plain`, `legal`); `evaluate` re-asks `plain`; seven sites walk `pseudo_legal` |
| Movegen APIs | `EffectContext` gives `effect_and_post`, `post_move_and_key_with`, `is_legal`; `PostMove` gives occupied, rule50, capture, terminality; `for_each_pseudo_legal` avoids `Moves`. No public one-call effect + legality + key; the probe picks the closest |
| Closed | L1's ratio is 1.30–1.51 but no memory-neutral slot; L2 measured **1.0353**, no row |
| Coverage | `1051b3d28a27` is censored on both sides; a per-node lever will not prove it |

## Steps

1. **Baseline.** `git archive HEAD` to `/tmp/470M1-base-plan5`, copy the two
   `data/` files, release build with `--features bundled-data` and debug
   symbols for callgrind, sha256. Record guard counters/mates/`.pvr` on the
   three `baseline/guard` cells and model ones on plan 4's five
   `baseline/model` cells; `core` callgrind at `--evals 200000 --guide model`,
   no `--json`, with plan 4's mapping; a mismatch stops the plan.
2. **Probe (45 min, no commit).** In a `/tmp` instrumented build, count
   `plain`, `legal`, `effect`, `play` and generator calls per expansion on
   `core` and `18985b7b1ff9`. Choose `EffectContext` + `hash_after_with`,
   `post_move_and_key_with` + `classification`, or a local `Mover::scan` reusing
   `Mover::new`'s maps. If no route removes a duplicate without a rule change,
   write `wishlistN.md` and stop; no fork.
3. **Implement.** Add a small `moves/scan.rs` (split `rules.rs` if touched) that
   yields per move `plain`, `legal` and the legal move's `Effect` from one
   classification; use `for_each_pseudo_legal` in `children`, `open_group`,
   `last_children`. Pass `plain` into `evaluate` and delete its second
   `mover.plain`. Keep `mates`/`replay` on the old path until gate 3 passes.
   Preserve generation order exactly.
4. **Differential.** Every pseudo-legal move of the movegen conformance cases,
   our fixture corpus and seeded play-outs: new scan equals old
   `plain`/`legal`/`effect` and `gives_check`/`explodes_them`, bit-exact;
   divergence is a veto. Pin counters, mates and `.pvr` on five cells, three
   1-thread repeats.
5. **Measure.** Repeat `core` callgrind: total, child generation, legality,
   `plain` self cost. Guard wall on three cells, three interleaved repeats. A
   passing gate 3 allows `mates`/`replay`; re-run the differential and
   five-cell pin.
6. **Rows.** If gates 1–5 pass, run `matched-v1` `strong` (19/20 expected) and
   `held-out` after it; book the geomean even if `> 1.0`. If time remains, book
   `goal-v1` `strong` at `N = 1` beside, never inside, the matched geomean. No
   re-run for coverage.
7. **Report** with elapsed time; if time runs out, steps 1–5 and the finding
   are the deliverable. State the instruction delta, the row, and whether the
   per-node ceiling was reached.

## Tests

- **Scan contract:** the step-4 differential as a unit/integration test;
  `plain`, `legal`, `effect`, check and explosion agree bit-exact.
- **Tree pin:** `--guide hand` counters/mates/`.pvr` identical on guard cells;
  `--guide model` identical on `core`, `deep-win`, three strong cells; three
  repeats. A debug assert pins `evaluate`'s `plain` argument, then goes.
- **Config/CLI:** no new flag; config and driver tests stay green.
- **Determinism:** three completed 1-thread searches repeat counters.

## Gates (pre-registered)

1. **Correctness.** `make test-full` green: lint, licence, fast and slow,
   `unsafe-feature`, veto (9/9 accepted, control rejected), differential 0/0,
   model parity bit-exact. Every row claim accepted by `470MI check` and
   `provari check`.
2. **Tree invariance.** Counters, mates and `.pvr` bytes identical to step 1 on
   the guard and model cells, three repeats. A moved byte stops the plan.
3. **Hot path.** `core` `instructions:u` **`<= -2.0%`** with identical counters,
   and child generation + legality share **`<= -5%`** relative (or the named
   functions' self cost `<= -20%`). Below the bar: no adoption, no row; report
   the probe and the ceiling.
4. **Guard (`PD14`).** `--guide hand` geomean `<= 1.05`; hand
   `instructions:u` within `+0.5%`.
5. **Row.** `matched-v1` `strong`: coverage stated (19/20 expected), every
   claim accepted, held-out coverage `>=` the reference's and geomean `<= strong
   + 0.15`, run after strong. Expectation scales with instructions (≈1.56 at
   −2%); **below 1.45 is a material cut**, above 1.65 is a finding, not a
   re-run. A `goal-v1` row is its own column.
6. **Measurement protocol.** Cap 10 s, 192 MB, `N = 1`, one host and session,
   three interleaved repeats; sets and digests driver-gated; no earlier row
   rewritten.
7. **Scope and provenance.** No tree, guide, model, data, training, default,
   flag, set, cap, thread, tablebase, table-geometry, checker or proof-format
   change, no dependency or re-pin. Nothing copied, so no `PROVENANCE.md` row;
   a `wishlistN.md` is recorded if the API blocks.

## Reframe (the option that changes the formulation)

The scan buys **node cost**; the remaining 1.59 may still be **tree shape**.
Option: trade node cost for tree shape by grading the **defender's replies**
with the network that already grades the attacker's plain group. L2 graded only
the plain group and lost; the network still carries ordering signal (≈0.79 of
hand, ideas §1), and defence ordering is where a longer proof is paid for.
Estimated gain: 10% shorter proof ≈ 20–30% fewer expansions on the large cells,
against extra inference per opened defence. Cheapest decisive experiment: a
scratch `--grade-defences` on `deep-win` and the three longest-proof `strong`
cells, one session, against ungraded model; continue only if coverage is not
worse and the common-cell geomean is `< 0.97`. Do not build it here; the scan's
row decides whether plan 6 is the tree lever.

## Effort, non-goals, risks

~4–5 h: baseline/probe 1.5, scan/tests 1.5, rows/report 2. Non-goals: further
L1/L2 work, a new guide or feature, training/data, a default switch, threads,
tablebases, a table split, a proof/checker/format change, a set or cap edit, a
re-pin, more than one mechanism. If the probe finds no one-pass route, stop and
report; that is the result.

| Risk | Mitigation |
| --- | --- |
| Refactor changes inlining, not wall | gate on `instructions:u` and the row |
| `EffectContext` is slower | probe first; local fusion fallback; stop on a miss |
| Fused scan drifts from the rules | differential against the old path; counter/`.pvr` pin |
| Row read as a search win | tree pinned; report states invariance and ceiling |
