# Plan 13 — G8: align the expansion boundary, two tree-invariant clean-ups

**Item:** G8 (lever L3). **Session:** plan; execution next. **Status:**
drafted 2026-12-02, corrected the same day after validation. **Owner:**
readback given — one thread 1.07x, target below 1.0x; Direction: cut the
scalar arm to a short check plus two clean-ups, no row; the L1 memo is next.

## Goal

Find where the per-node cycle gap against provari sits once the function
boundaries are aligned. Then land two tree-invariant clean-ups, R1 and R2,
that keep counters and proof bytes and remove instructions. No row.

**Why.** Report 12 read the model step (+0.1242 µs/node) and numbers
(+0.0945) as the levers. Those categories are crossed. Provari calls `step`
from `children()` (`atomic.rs:528`) and has no `step` or `predict` symbol, so
its model work sits in `children`, counted as child generation. Our
`Dfpn::children` has no symbol: it is inlined into `mid`, counted as numbers.
Aligned, our `mid`+`step` against provari's `mid`+`children`+`features` is
within ±223 instructions per node and +22 to +147 cycles on the four cells.
That is 2–19% of each cell's cycle gap. The rest sits in code that provari
inlines into `children` and we keep in separate child-generation and
legality symbols. So there is no scalar re-port to make. R1 and R2 cut work
that both sides do, so they are clean-ups, not a reconciled lever.

**Expected outcome: likely negative for the score.** No row; the headline
stays 1.07x. R1 and R2 together remove an estimated 0.5–1.5% of
instructions per node on `core`, with the wall within noise. The check
should confirm that provari's `predict` is in `children`, and say which source
files carry the 600–900 cycles per node left outside the aligned unit. The
report then recommends the L1 memo (report 12: 1.021–1.000) with that split.

## Probes (read-only, 2026-12-02, HEAD `3e57638`)

Per node per run, from `measurements/plan12/profiles/` (a profile file sums
three runs).

| Fact | Value |
| --- | --- |
| Host | x86_64 AMD Ryzen 9 5950X, AVX2, no AVX-512; plans 10–12's CPU. A new host is a per-host reading (`PD19`) |
| Binaries | plan 11 candidate `5ce0d396…6c9b` equals HEAD's source; provari `e2c7696d…f028`. `/tmp/470M1-oracle` was absent at validation: step 1 builds it |
| Data | `network.nnue` `3d76258c…5c40b1`, `model.json` `51be8f47…31882b` |
| Instructions, `core` | 28,272 ours / 27,792 provari (+480, +1.7%). By category: model step +1,286, numbers +1,380, child generation −478, legality −936, table −442, proof −289, allocator −202 |
| Aligned unit | ours `mid`+`step`, provari `mid`+`children`+`features`. Δ instructions +223 / −133 / +129 / −103; Δ cycles +105 / +22 / +67 / +147 (`18985`, `1afa`, `db6a`, `core`). Total Δ cycles +830 / +924 / +398 / +756 |
| Source | `guide/model.rs`, `features`: provari's `model.rs`, `atomic.rs:666` but for typed errors |
| Shared code | provari's `eval::material` is the same per-square `role_at` scan (`src/eval.rs:60`); `in_check` is called at the same three sites (`atomic.rs:243, 251, 721`). Provari's is a bool (`checked_after`); ours builds the checkers bitboard (`PositionView::checkers`, 0.94% of our `core` cycles, every caller) |
| Seams | `Guide::step` already receives `&Mover`; `Mover::new` computes `state.checkers` (`moves/mod.rs:82–88`) |
| Sizes | non-test code: `eval.rs` 5,081 B, `model_guide.rs` 8,864 B |

## Decisions (Detail, recorded)

- **R1.** `eval::material` sums `by_color_role(color, role).count() ×
  VALUES` over `ROLES` (no commoner), as `eval::terms` does: the same
  integer. The `eval.rs` header's "verbatim" and its `PROVENANCE.md` note
  are corrected; no re-copy.
- **R2.** One checkers computation per expansion. `Mover` keeps `in_check`
  from `state.checkers`; `features` reads it from the mover; `children` hands
  it back to `mid` for `mid.rs:49` and `:56`. No `Guide` signature change.
  A unit test asserts `Mover::new(pos).in_check() == pos.in_check()` on the
  `moves` test positions.
- **Keep rule (`PD14`).** An arm stays if `instructions:u` on `core` falls by
  at least 0.2% (all three candidate runs below all three baseline runs) and
  rises on none of the other three cells; otherwise revert it. A kept arm
  stays whatever the wall reads.
- **No inlining or re-port arm:** the scalar sources match.
- **Cells.** Plan 12's four for tree identity and instructions; line tables
  on `core` and `18985b7b1ff9` (the largest aligned Δ instructions).
- **Attribution by source file**, not by line: inlined code keeps its
  origin file in the line tables, so a file split survives fat LTO.

## Steps

1. **Setup (20 min).** `env.json` (`PD19`); `make oracle tablebases` if
   absent. From `git archive HEAD` into `/tmp/470M1-plan13/`: plain and
   line-table builds of ours (`--features bundled-data`) and a line-table
   provari build; check the plain hashes against the probes.
2. **Check (45 min).** On the two line-table cells, three repeats per side,
   one process at a time: `perf record -e cycles:u,instructions:u -F 4000`.
   Split the self samples of our `mid`, `step` and child-generation and
   legality symbols, and of provari's `mid`, `children` and `features`, by
   source file. On `core`, `perf stat` both plain binaries with
   `cycles:u,instructions:u,branch-misses:u,L1-dcache-load-misses:u,
   cache-misses:u` (those the host exposes; the list goes in `env.json`).
   Write `reconcile.json`: per side, symbol and file, cycles and
   instructions per node; the aligned unit; the cycle gap left outside it;
   misses per node.
3. **Arms (45 min).** R1, then R2. After each, `perf stat -e instructions:u`
   ×3 on the four cells against the baseline; apply the keep rule.
4. **Verify (25 min).** Gate 1 cells and guides; then `make test`,
   `make test-full`, `make veto`.
5. **Wall diagnostic (15 min).** The four cells, baseline and candidate,
   three interleaved repeats: time per node ratio. No `goal-v1` run.
6. **Report (25 min).** `report13.md`, `measurements/plan13/` (README,
   `env.json`, `reconcile.json`, `instructions.json`, the helpers), the
   dashboard status line and the initiative History. No ledger or
   scoreboard change.

## Gates (pre-registered, in this order)

1. **No tree change.** Counters, `child_evals`, mate and `.pvr` sha256 equal
   for baseline and candidate on the four cells plus `easy-win` and
   `deep-win`, with the default guide, `--guide hand` and `--guide none`. A
   mismatch is a veto: revert the arm.
2. **Tests.** `make test` and `make test-full` green, the new `Mover` test
   included; licence gate unchanged; `make veto` passes.
3. **Instrument.** Line-table walls within ±5% of plain, same nodes and
   mate; at least 8,000 cycles samples per side and cell; at least 95% of
   the named symbols' samples resolve to a source file. Walls under `perf`
   are recorded, not gated (plan 12 read +5–13%, `perf`'s fixed cost). Below
   95%, the report names the unresolved part and the split is not used.
4. **Keep rule.** As in the decisions, per arm.
5. **Wall.** Diagnostic (`PD14`): reported, no pass/fail, no row.
6. **Docs.** Every figure traces to `reconcile.json`, `instructions.json` or
   plan 12's evidence; the budgets hold.

## Blind spots (the report restates them)

- The file split relies on inline line tables; `atomic.rs`, which holds
  movegen and model code, is split by function.
- Miss counters say where the stalls happen, not why.
- Four cells; one host; aarch64 is unmeasured and has no kernels.

## Non-goals and risks

No row, no L1 memo or table change (its own plan), no search, tree, default,
set, cap, memory, thread or tablebase change, no model, network, kernel,
checker, proof-format or re-pin change. Effort: ~3 h.

| Risk | Mitigation |
| --- | --- |
| `state.checkers` differs from `in_check` in a corner case | the `Mover` test and gate 1; a difference reverts R2 |
| R1 changes the material integer | gate 1 counters and `.pvr`; `eval` unit tests |
| Line tables cannot split `children` | gate 3; the symbol-level unit stands |
| Host differs from plan 12 | `env.json`; per-host reading |
