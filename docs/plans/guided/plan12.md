# Plan 12 — G8: where the last 5% per node goes

**Item:** G8 (lever L3, diagnostic). **Session:** plan; execution next.
**Status:** planned 2026-12-02, executed the same day
([report12](report12.md)). **Owner:** readback confirmed (split the
remaining per-node gap, and size the levers that could reach below 1.0x).

## Goal

Split our remaining extra time per node against provari into categories, on
this host, so that the next plan aims at a measured part. Then size the
levers that could take the single-thread score below 1.0x. No product code,
no row, no scoreboard change.

**Why.** Report 11: the headline is **1.0664** (19/20, x86_64). That is
1.0509 time per node × 1.0147 node ratio. Plan 10's split predates the
kernels, so it no longer says where the 5% is.

**Expected outcome.** The guide kernels are at parity (each within ±0.02
µs/node). The gap sits in the model step and numbers/iteration, partly
offset by our faster legality, table and proof walk. Basis: plan 10 put the
model step at +0.09–0.15 and numbers at +0.11–0.14 µs/node, and the
non-guide rest at −0.08. **Gain of this plan: none.** The lever it picks is
worth at most the per-node gap, which gives about **1.015x**. Per-node parity
alone does not reach below 1.0x, and that is why step 5 sizes the other
levers.

## Probes (read-only, 2026-12-02, HEAD `aff2826`)

| Fact | Value |
| --- | --- |
| Host | x86_64 AMD Ryzen 9 5950X, AVX2, no AVX-512; container `fbedf432f84e`; cgroup 4 CPUs; governor powersave. The same host as plans 10–11, so no re-baseline |
| Counters | `perf stat` and `perf record -e cycles:u` work (`perf_event_paranoid` 2); no valgrind |
| Binaries | plan 11 candidate `5ce0d396…6c9b`: its source equals HEAD's (`diff -r`). provari `e2c7696d…f028`. Plan 10's provari line-table build `5fb1b844…f1f4` is present |
| Data | `data/` holds network and model; oracle and 3-4-5 tablebases are present |
| Census rules | plan 10's `OURS` rules miss the new kernels: `avx2::dense::{first_layer,later_layers}` and `avx2::layer::{products,list}` would fall to unattributed |
| L1 census | plan 3: expansions / distinct positions are 1.30–1.51, and the tree has not moved since. No free 12 B in the 64 B cluster |

## Cells and commands

Plan 10's four cells, fixed: `18985b7b1ff9`, `1afa6ba696a7`, `db6a741c723f`
(`goal-v1`) and `core` (`best-v1`). Plan 11's time per node, ours / provari's:
1.100 / 1.096 / 1.035 / 1.048. The commands are plan 10's: provari `m1t`
(`--guide model --seed 0 --tablebases <3-4-5>`), and `470MI` with defaults.
Both run `--seconds 10 --memory 192 --json`, with no `--proofs`.

## Decisions (Detail, recorded)

- **Instrument.** `perf record -e cycles:u,instructions:u -F 4000` replaces
  `cpu-clock`. Cycles give the time split and instructions give the work
  split, so each category gets an IPC (plan 10's blind spot 2). If AMD
  refuses the pair, run two passes, cycles first.
- **Mapping first.** Add the new kernel needles to `OURS` (`avx2::dense` →
  dense stacks; `avx2::layer::products` and `::list` → transform), classify,
  and check the unattributed share. All of this happens before any
  difference is computed, so the mapping cannot be fitted to the answer.
- **Differences, not share geomeans.** Some categories are negative, so the
  reading is Δ µs/node per category (ours − provari's), as a per-cell value
  and a four-cell mean.

## Steps

1. **Setup (20 min).** Write `env.json` (`PD19` fields). Build a
   line-tables-only candidate from `git archive HEAD` into
   `/tmp/470M1-plan12/`. Check the sha256 of the three reused binaries, and
   rebuild any that differ.
2. **Timing (15 min).** Plain binaries, 3 interleaved repeats per side and
   cell, one process at a time: wall, nodes, mate, µs/node. Line-table
   builds: one run each.
3. **Profile (30 min).** Line-table builds, 3 repeats per side and cell.
   Keep one symbol table per repeat (for the spread) and their sum. Commit
   the parsed tables, not `.data`.
4. **Attribution (40 min).** Copy plan 10's `runs.py` and `perf_census.py`
   to `measurements/plan12/` and adapt them as decided above. Output:
   `attribution.json` with per category and cell both sides' µs/node, Δ,
   the per-repeat range and the IPC.
5. **Sizing (15 min, arithmetic, no row).** `sizing.json`:
   - (a) per-node parity: the 19-cell factor if time per node were 1.0,
     which is the node ratio.
   - (b) L1 memo: the guide's position-pure share (first layer, transform,
     dense, and the model's two dots if separable) × (1 − 1/r), with r =
     1.30–1.51. The placement cost is stated beside it.
   - (c) nodes: the share of the 1.0147 node ratio carried by the six cells
     above 1.2.
   - Each with the cheapest decisive experiment.
6. **Report (30 min).** Write `report12.md`, the measurement README, the
   initiative History line and the dashboard status line.

## Gates (pre-registered, in this order)

1. **No product change.** `git status` shows only `docs/`. Nodes and mate
   on each cell equal plan 11's candidate and reference rows. A mismatch
   stops the plan.
2. **Instrument.**
   - The line-table builds give the same nodes and mate, and walls within
     ±5% of plain.
   - Profiled walls are within ±5% of plain.
   - Each side and cell has ≥ 8,000 cycles samples (summed).
   - Unattributed ≤ 3% of sampled. Above that, the report lists the top
     symbols, and the decision uses only the attributed part.
3. **Gap reproduced.** In-session time per node is within ±0.05 of plan
   11's per cell. Otherwise report it. The rule still applies if the ratio
   is ≥ 1.02 on all four cells.
4. **Closure.** The unsampled wall (kernel time, start and stop) differs
   between the sides by ≤ 0.02 µs/node per cell, so that it carries no gap.
5. **Noise floor.** A category is *read* only if its Δ has the same sign on
   all four cells, its four-cell mean |Δ| ≥ 0.02 µs/node, and that mean
   exceeds the larger per-repeat range of the two sides.
6. **Decision rule.** Rank the read positive categories by mean Δ. The next
   plan targets the largest, or the top two if they are within 0.01.
   - **Model step:** a line-level comparison with provari's `features` and
     `model::`, then a port that is bit-exact against the `G5` fixtures.
   - **Numbers/iteration:** `perf annotate` of our hottest `dfpn` functions
     against provari's before any lever (a census share is not a lever).
   - **A kernel category:** find which kernel is off parity, then fix it
     under the bit-exact `kernel_tests`.
   - **None read positive:** the per-node road ends, and the next plan takes
     the best-sized lever from step 5.
7. **Docs.** Every figure traces to `attribution.json` or `sizing.json`;
   budgets hold.

## Blind spots (the report restates them)

- Self time by symbol under fat LTO: the `target_feature` kernels stay
  separate, but the model step and numbers are charged to whichever caller
  they are inlined into.
- Four cells chosen by plan 10 for the old gap. The six node-heavy cells
  are only in step 5.
- One host. aarch64 is unmeasured and still has no kernels.

## Non-goals and risks

No product code, lever prototype, tree, default, set, cap, memory, thread
or tablebase change; no row, no re-pin, no scoreboard edit. Effort: ~2.5 h.

| Risk | Mitigation |
| --- | --- |
| A 0.1 µs gap is within the noise | gate 5's floor and range; "none read" is a valid result |
| The new symbols escape the rules | mapping first; gate 2's 3% bar |
| The reused provari line-table build is stale | check its sha256; rebuild at `b87d179` |
| Two-event sampling is refused | two passes, recorded |
