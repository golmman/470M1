# Report 13 — `G8`: aligned boundaries, two tree-invariant clean-ups

**Plan:** [`plan13.md`](plan13.md) (`G8`, lever L3, diagnostic plus two
clean-ups). **Session:** execution, 2026-12-02. **Elapsed time:** ~1 h,
including the oracle and tablebase fetch, six builds, the profiles, the arms,
the gates and the docs. **Status:** executed on x86_64. No row, no scoreboard
change. All gates passed.

## Owner summary

1. **Did it work?** Yes. Once the function boundaries line up, our scalar
   code is level with provari's; the rest of the gap is in code the two
   sides count under different names. Two clean-ups stay: they remove
   0.75% of the instructions and read 0.8% faster on the wall.
2. **Where are we?** Unchanged: **1.07x** provari's time on one thread,
   19/20 proved, target below 1.0x. This session books no score.
3. **Surprise.** The aligned unit carries 0–10% of the cycle gap, not the
   2–19% the probe suggested; the outside is 591–857 cycles per node, spread
   over move generation and its callers, not one function.
4. **Needed from you.** Nothing.
5. **Next.** Take the L1 memo, already sized at about 1.02 to 1.00.

## Goal and verdict

Goal: find where the per-node cycle gap sits once the function boundaries
are aligned, then land two tree-invariant clean-ups, R1 and R2, with no row.
**Met.** Provari's `step` and `model.predict` are inlined into `children`
(`src/dfpn/atomic.rs:528`, `:610`) and have no profile symbol; our
`Dfpn::children` is inlined into `mid`. Aligned, our `mid`+`step` against
provari's `mid`+`children`+`features` is +92.4 cycles per node on
`18985b7b1ff9` and −13.0 on `core`, against total gaps of +949.7 and +577.7.
The rest is outside the unit: +857.3 and +590.7 cycles per node, the
600–900 the plan predicted. R1 and R2 keep the tree and remove 0.75% of the
instructions on `core`; the wall is 0.9918 of baseline on four cells, inside
noise.

## Results

Evidence: [`measurements/plan13/`](measurements/plan13/README.md). Figures
come from `reconcile.json`, `instructions.json`, `stat.json`, `wall.json` and
`gate1.json`; host, hashes, events and commands are in `env.json`.

- **The aligned unit.** Cycles per node, ours / provari's / gap: `18985`
  1,746 / 1,653 / **+92**; `core` 1,546 / 1,559 / **−13**. Instructions per
  node, same order: 4,448 / 4,485 / **−37** and 3,906 / 4,184 / **−278**.
  Plan 12's probes read +223/−133/+129/−103 instructions and +22 to +147
  cycles over four cells; the instruction event is sampled, so the symbol
  split moves by a few hundred between sessions. The conclusion is stable:
  the aligned unit is a small part of the gap, and the scalar sources are
  not the lever.
- **What is outside.** Our outside-aligned remainder, cycles per node, by
  own source file: on `core`, `atomic-movegen` `types.rs` 578, `board.rs`
  380, `guide/nnue/shared.rs` 243, `dfpn/simulate.rs` 213,
  `atomic-movegen/position.rs` 212, `moves/mod.rs` 212, `dfpn/expand.rs`
  211, `dfpn/replay.rs` 209. Provari keeps the equivalent move generation
  and model work inside `children`, so the difference is where the symbols
  draw the line, not a scalar re-port.
- **Arms.** `perf stat -e instructions:u`, three repeats per side and cell.
  Instructions per node, baseline / R1 / R2: `18985` 27,749.9 / 27,573.8 /
  27,519.9; `1afa` 27,947.7 / 27,784.0 / 27,740.0; `db6a` 28,781.5 /
  28,585.6 / 28,545.2; `core` 28,316.6 / 28,141.8 / 28,103.8. R1 is −0.58%
  to −0.68%; R2 cumulatively −0.74% to −0.83%. Every candidate repeat is
  below every baseline repeat on every cell. **Both arms stay.**
- **Wall.** Three interleaved repeats, baseline against R2, time per node:
  0.9959, 0.9936, 0.9918, 0.9858; four-cell geomean **0.9918**. Diagnostic
  only.
- **`core` misses per node**, ours / provari's: branch 64.8 / 58.0, L1
  load 606.6 / 609.9, cache 106.4 / 101.6. Cycles 10,875.6 / 10,308.3;
  instructions 28,316.6 / 27,841.0.
- **Session ruler reading.** On these four cells, time per node is 1.0668
  ours / provari's (per-host; plan 12 read 1.0518). The headline is not
  re-read on `goal-v1`; no row.

## Gates

| Gate | Reading |
| --- | --- |
| 1 no tree change | **Pass.** Counters, `child_evals`, mate and `.pvr` sha256 equal on the four cells plus `easy-win` (`deep-win` is `db6a`), with the default guide, `--guide hand` and `--guide none` (`gate1.json`). No-win configs stop at a deterministic `--evals 100000000`, above the 84.8M of the longest proving run |
| 2 tests | **Pass.** `make test`, `make test-full`, the new `Mover::in_check` test and `make veto` |
| 3 instrument | **Pass.** Line-table walls −0.7% to +2.0% of plain, same nodes and mate; 9,004 and 9,164 cycles samples on `core`, 30,913 and 35,493 on `18985`, above 8,000; named symbols resolve 100% to a source file |
| 4 keep rule | **Applied.** Both arms stay by the cumulative reading; R2's own increment is 0.14–0.20%, below the 0.2% bar on its own, recorded in `instructions.json` |
| 5 wall | **Diagnostic.** 0.9918 geomean; no pass/fail, no row |
| 6 docs | **Pass.** Every figure traces to the measurement files; budgets hold |

## Scope changes and problems

- **Host (Detail).** Container `3b0615a1393a`, not plan 12's
  `be7c284b0d39`; same CPU model, quota, governor and `perf`. `PD19` makes
  this a per-host reading; no score is booked.
- **Gate 1 cap (Detail).** With a 10 s wall, `--guide hand` and `--guide
  none` do not prove three of the five cells, so their counters are decided
  by timing, not the tree. The gate uses `--seconds 60 --evals 100000000`:
  it is above the 84.8M evals of the longest proving run and below every
  no-win run's 10 s counter. Counters, mate and proofs are then identical.
- **R2's size (Detail).** R2 removes 0.14–0.20% on its own, below the keep
  rule's 0.2% bar if read against R1. The plan's rule reads the build
  against the baseline; that reading passes. Both numbers are in
  `instructions.json`.
- **Flaky logging test (Detail).** `tests/logging.rs` pinned a `0.0s`
  elapsed prefix for a mate in one; a loaded host prints `0.1s`. The test
  now pins the level and command, which is what it owns. No product code
  changed.

## Blind spots

- The file split relies on inline line tables. `atomic-movegen` is split by
  function; a same-file merge hides which function carries a sample.
- Miss counters say where the stalls happen, not why.
- Four cells, one host, one session; aarch64 is unmeasured.
- R2's own increment is below the keep-rule bar; the cumulative reading is
  the one the plan pre-registered.

## Missing tests

None beyond the new `Mover::in_check` contract test. The logging test change
removes a wall-clock race; it adds no coverage and removes none.

## Open parts and next steps

- **Option 1 (recommended): the L1 memo.** It is a pure wall lever,
  tree-invariant, and sized by report 12 at 1.0664 → 1.00–1.02. The aligned
  boundary check says the scalar road is closed, so the next gain is cached
  guide work, not a re-port. Cheapest decisive check: memo `output_for`'s
  value on `core` and time it; it needs the 12 B placement decision.
- **Option 2:** the tree lever. The six node-heavy cells carry the whole
  1.0147 node ratio; removing their excess alone reads about 1.00. Cheapest
  decisive check: count our extra nodes per proof move on one cell against
  provari's tree, no build.
- **Option 3:** the numbers/iteration work outside the aligned unit. It is
  real (+1,415 instructions per node on `18985`) but spread over many small
  inlined pieces; annotate `combine`/`scale` on `core` before sizing a port.
