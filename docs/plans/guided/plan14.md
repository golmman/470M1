# Plan 14 — G8: the L1 memo, a pure wall lever

**Item:** G8. **Session:** plan/execution. **Status:**
planned 2026-12-02, HEAD `3eec56a`; executed 2026-12-03
([report14](report14.md)). **Owner:** readback — one thread
**1.07x** provari's time, 19/20 proved, target below 1.0x; this plan should
move it 2–6%. Plan 13 chose L1; no owner question.

## Goal

Memoise the position-pure guide work per expanded position: the network's
value and its first-layer dot. Every number, child, proof byte and the tree
stay identical; the gain is per-node wall only. Adopt it if the four-cell
wall clears the keep rule, book a `goal-v1` row, report the headline.

**Why.** Report 12 sized the pure work at 0.4366 µs/node and re-expansions
at 1.30–1.51, reading 1.0664 → **1.021–1.000**. Plan 13 closed the scalar
road (the aligned unit carries 0–10% of the gap), and the model is ungraded.
The memo is the cheapest remaining wall lever; the tree lever is its own plan.

**Expected outcome: positive for the headline, not the milestone.** About
1.02–1.00; coverage stays 19/20, so `beat-provari` also needs the missing
cell. If no memory-neutral placement holds, stop after step 2, book nothing.

## Probes (read-only, 2026-12-02, HEAD `3eec56a`)

| Fact | Value |
| --- | --- |
| Host | x86_64 Ryzen 9 5950X (AVX2), plans 10–13's CPU; `PD19`: a new container is per-host |
| Headline | 1.066 (plan 11); plan 13's four cells read 1.0668. L1 does not move the node ratio |
| Census | plan 3: 1.30–1.51 expansions per distinct position; `distinct_keys == distinct_hashes`, so one remaining value per position |
| Placement | `Slot` 16 B in a 64 B 4-slot `Cluster` (`table.rs:42–62`): no free 12 B; a `Transformed` cache is 1.55 KB/position, past 192 MB |
| Split | 192 MB, 10 s: `proofs_needed` 15 MB, `split` table 128 / proofs 64. The proof share has **49 MB above the needed budget** (`memory.rs:171–191`) |
| Pure term | `network_value` (`model_guide.rs:76–100`): first layer, transform, stacks, i32 value; `predict` (`model.rs:150–180`) adds the feature sum and the arm's 1024 dot |
| Seam | `step` passes `&self.transformed` for that dot (`model_guide.rs:202–213`): skipping `network_value` alone leaves it stale |

## Decisions (Detail, recorded)

- **Cached.** `(hash, value, dot)`: i32 `network_value` and f32 first-layer
  dot for the arm this search uses (`pos.turn() == attacker` is fixed per
  position). Entry 16 B: packed full `u64` hash, i32, f32; exact-hash hit.
  The 15-feature dot stays out: it reads the children's numbers.
- **Placement.** Direct-mapped side table in `dfpn/memo.rs`, sized
  `min(32 MB, proof_mb − needed_mb)`: table geometry and the proof guarantee
  untouched. At 10 s that is 32 MB (2.1M entries), proofs 32 MB; at 60 s the
  surplus is 0. Explicit `--memo MB` (CLI/config, Detail) sizes it for the
  gate and clamps the proof share; total stays 192 MB.
- **Seam.** `ModelGuide` owns the memo; `network_value` looks up on
  `pos.hash()`, computes and stores on a miss. `Model::predict` takes the
  arm's dot as `Option<f32>`; `Model::layer_dot` computes it on a miss from
  the transform already written. `Hand`/`NoGuide` allocate nothing. The memo
  starts empty per search and never crosses one.
- **Purity.** Inherited accumulators are exact i16 sums, so value and dot do
  not depend on depth; a test asserts a hit equals a fresh `network_value`
  and `Network::evaluate` on the parity FENs, and gate 1's memo-on/off
  search covers inherited depths.
- **Cells.** Plan 12's four plus `easy-win`/`deep-win`. Hits come from the
  `--json` counters; the distinct count from a temporary census (reverted).

## Steps

1. **Setup (20 min).** `env.json`; `make oracle tablebases`; baseline and
   candidate from `git archive HEAD`, `--features bundled-data`, hashes
   checked; `N = 1`, seed 0.
2. **Sizing (25 min).** Recompute `split` at 10/30/60 s and with no `--seconds`;
   record MB, entries, hash ceiling in `sizing.json`. Run the instrumented
   census at 10 s on the four cells for the x86 ratio and distinct counts. If
   32 MB cannot fit or the ratio is below 1.2, stop and report.
3. **Implement (70 min).** `dfpn/memo.rs`; `ModelGuide::with_memo`;
   `network_value`/`layer_dot`/`predict`; `prove.rs` sizing and `--memo`;
   config, CLI, `--json` fields `memo_mb`/`memo_hits`/`memo_lookups` (output
   only). Tests for purity, exact hits, sentinel, split invariant.
4. **Verify (40 min).** Gate 1 with `--memo 0` vs `--memo 32` at a
   deterministic `--evals 200000 --seconds 60`, then the bench cells at 10 s
   against baseline, with `--guide hand`, `--guide none`, `--guide model
   --grade`; then `make test`, `make test-full`, `make veto`.
5. **Wall (30 min).** Four cells, memo off vs auto, three interleaved
   repeats, time per node; `instructions:u` on `18985` and `core`; apply the
   keep rule.
6. **Row (50 min).** If adopted: `goal-v1` strong 20, defaults, 3
   interleaved repeats against the session's reference; coverage, geomean,
   proof lengths; held-out 5 after it; guard 3 cells. Ledger row, scoreboard,
   dashboard. No milestone closure without 20/20 coverage.
7. **Report (25 min).** `report14.md`, `measurements/plan14/` (README,
   `env.json`, `sizing.json`, hits, instructions, wall, row, guard,
   held-out), initiative History, decisions if the placement moves one.

## Gates (pre-registered, in this order)

1. **Tree and values.** A hit equals a fresh `network_value` and
   `Network::evaluate` bit-exact on the parity FENs, castling, en passant,
   explosion-adjacent and both sides, at depth 0. Same binary,
   `--memo 0` vs `--memo 32`, `--evals 200000 --seconds 60`: equal counters,
   `child_evals`, mate and `.pvr` sha256 on `core`, `deep-win`, `18985`. At
   10 s the candidate equals baseline on the four cells plus `easy-win`/
   `deep-win` with defaults, `--guide hand`, `--guide none`, and
   `--guide model --grade` on `core`. A mismatch is a veto: revert.
2. **Tests.** `make test`, `make test-full`, `make veto` green; licence gate
   unchanged; no new dependency, no `unsafe`.
3. **Instrument.** `--json` hit ratio; instructions per node fall on every
   cell; the split test proves `table + proofs + memo <= --memory` and
   `proofs >= needed` on the auto path at 10/30/60 s.
4. **Keep rule.** Adopt if memo-off vs memo geomean is `<= 0.99`, the
   `instructions:u` median falls on all four cells, and coverage is
   unchanged; otherwise revert and book no row.
5. **Row.** Only after gate 4: coverage `>= 19/20`, every claim accepted by
   both checkers, proof length beside the same-session reference's mate.
   Held-out coverage `>=` the reference's; geomean no more than 0.15 above
   strong.
6. **Guard and determinism.** `--guide hand` 3 cells: geomean `<= 1.05`,
   counters and `.pvr` identical to baseline. Three repeats of a completed
   search give identical counters.
7. **Docs.** Every figure traces to a measurement file; budgets hold; the
   dashboard headline comes only from this session's row.

## Blind spots

- The census is aarch64 (plan 3); x86 re-expansion is measured in step 2.
- A direct-mapped hit rate is below the census ratio; eviction and lookup
  cost are not in the sizing.
- `proofs_needed` is an estimate; a search that outgrows the reduced share
  would change the tree. Gate 1 watches the bench cells.
- Gate 1's eval cap is not the bench tree; it pins value purity, not hits.
- Four cells, one host; aarch64 is unmeasured.

## Non-goals and risks

No tree, search, default, set, cap, memory, thread or tablebase change; no
re-pin, no data change, no `Transformed` cache. Effort ~4 h.

| Risk | Mitigation |
| --- | --- |
| Stale `transformed` changes the dot | cache the arm's dot; purity test; gate 1 |
| Hash collision returns a wrong value | full 64-bit hash, exact match |
| Memo cuts the proof share and moves the tree | auto uses only the surplus; explicit `--memo` gated; split test |
| Allocation fails at 32 MB | fall back to no memo, same tree, report it |
| The 1% bar sits above the 1.021 low end | instructions on all cells plus the wall; report both |
| `--memo` enlarges the CLI | Detail flag, default auto, documented |
