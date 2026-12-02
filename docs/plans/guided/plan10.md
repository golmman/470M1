# Plan 10 — G8: where the per-node time goes

**Item:** G8 (lever L3, diagnostic). **Session:** plan→execution.
**Status:** executed 2026-12-02 on x86_64 (see report). **Report:** [`report10.md`](report10.md). **Owner decision
(2026-12-02, Direction):** stay on `guided` and profile before `parallel`.

## Goal

Find where our extra time per node goes, measured against provari, so the
next plan targets a measured gap. The plan changes no product code, books no
row and leaves the scoreboard unchanged.

**Why now.** Plan 9's single-thread row (1.5785, 19/20) splits into a tree
ratio of **1.01** (our nodes / provari's, geomean, 0.66–1.31) and a time per
node of **1.56x**. With `--guide hand` both run ≈1.0M nodes/s. Plan 5's
callgrind census (13,559 nodes) counted only 1.02–1.22x the instructions, so
instructions do not explain the time. Reports 4–5 read the gap as "the tree";
these numbers say it is per-node time.

**Expected outcome.** The guide categories carry most of the gap. Basis:
1. Provari `b87d179` on aarch64 uses NEON `change_rows` in tiles
   (`sfnnv20.rs:1111`), NEON `products_neon` (`:1216`), and dot-product
   kernels for both dense layers when `asimddp` is present. This host has it,
   and plan 5's callgrind ran `first_layer_dotprod`.
2. Our port is portable only (`guide/mod.rs` doc).
3. On `core`, our dense stacks take 66.2M instructions against provari's
   19.6M, and our first layer 51.9M against its 24.7M.

If that gap closed, the estimate is a single-thread score of about 1.1–1.3x,
but the range is wide. Getting below 1.0 needs more than kernel parity.

## Probes (read-only, 2026-12-02, HEAD `1f4764b`)

| Fact | Value |
| --- | --- |
| Host | Apple aarch64 VM, `nproc` 4, `asimddp`/`i8mm` present |
| Counters | `perf stat -e cycles:u …`: "No supported events"; `perf record -e cpu-clock` works (`perf_event_paranoid` 2, user space only) |
| Oracle | `/tmp/470M1-oracle` absent: `make oracle`, `make tablebases` |
| Our data path | `include_bytes!`, copied into heap `Vec<i8>` (`nnue/stacks.rs`); provari's bundled build does the same |
| Plan 5 census flaw | provari's `Reader::many` (network load, 23.5M Ir on `core`) matched `nnue` and was charged to the guide |

## Cells and commands

These are fixed and are not chosen from results. Plan 9's walls are shown as
reference wall / our wall in seconds, and the ratio is our time per node over
provari's:

| Cell | Set | Ref / ours wall | Nodes ref / ours | Time per node |
| --- | --- | --- | --- | ---: |
| `18985b7b1ff9` | goal-v1 | 1.92 / 3.80 | 1,232,246 / 1,295,847 | 1.886 |
| `1afa6ba696a7` | goal-v1 | 4.24 / 6.62 | 2,644,237 / 2,395,622 | 1.722 |
| `db6a741c723f` | goal-v1 | 0.88 / 1.59 | 550,440 / 610,730 | 1.630 |
| `core` | best-v1 | 0.55 / 0.84 | 325,545 / 304,690 | 1.649 |

The reference runs `m1t`, the headline ruler, as the driver builds it:
`provari prove <fen> --seconds 10 --memory 192 --guide model --seed 0
--json --tablebases <3-4-5>`. The candidate runs with defaults: `470MI
prove <fen> --seconds 10 --memory 192 --json`. Neither writes `--proofs`.

## Steps

1. **Setup (45 min).**
   - Run `make oracle` and `make tablebases`.
   - Build our bundled release from `git archive HEAD` into `/tmp/470M1-plan10`
     twice: plain, and with `CARGO_PROFILE_RELEASE_DEBUG=line-tables-only`.
   - Build provari at the pin in a second target dir under `/tmp` with the
     same profile override.
   - Record the sha256 of all four binaries, plus host, `perf` version and
     data digests, in `measurements/plan10/env.json`.
2. **Timing (20 min).** Plain binaries, 3 interleaved repeats per side per
   cell, one process at a time. Record wall, nodes, mate and time per node.
   The debug-symbol builds get one run each, for gate 2.
3. **Profile (40 min).** On the debug-symbol builds, 3 repeats per side per
   cell: `perf record -e cpu-clock -F 4000 -o <cell>-<side>-<k>.data`.
   Aggregate per side per cell with
   `perf report --stdio --no-children --sort dso,symbol`. Commit the parsed
   tables, not the `.data` files.
4. **Attribution (45 min).** Write `measurements/plan10/perf_census.py`,
   which classifies self time with plan 4's rules (ours) and plan 5's
   `RULES` (provari), each with two new categories matched first:
   - `load/startup`: `Reader`, `from_bytes`, `many`, `src/app/`, `main`.
   - `tablebases`: `syzygy`, `tablebase`. This is provari only.

   The guide keeps plan 4's split: first layer, transform, dense stacks,
   model step. For each cell and side, a category's µs/node is its share
   × the median wall ÷ nodes, the gap is ours − provari's, and each
   category's share of the gap goes beside it. The output is
   `attribution.json` and one table in the README.
5. **Decision and report (30 min).** Apply the rule below, then write the
   measurement README, `report10.md`, the initiative History line and the
   dashboard status line. The dashboard's "Waiting for you" row records the
   owner's answer.

## Gates (pre-registered)

1. **No product change.** `git status` shows only `docs/` changes; no ledger
   row is added and the scoreboard is unchanged. Every candidate run gives
   plan 9's nodes and mate on its cell; a mismatch stops the plan.
2. **Instrument.**
   - The debug-symbol builds give the same nodes and mate as the plain
     builds, and a wall within ±5% of them.
   - Profiled walls are within ±5% of plain.
   - Each side and cell has at least 2,000 samples aggregated.
   - Unattributed time is ≤ 10% per side and cell; above that, the report
     lists the top unattributed symbols and the decision uses only the
     attributed part.
3. **Gap reproduced.** The in-session time per node on each cell is within
   ±0.15 of plan 9's value above. If not, the host changed: report it and do
   not apply the decision rule.
4. **Closure.** Per side and cell, the categories' µs/node sum to the
   measured µs/node within 5%.
5. **Decision rule.** Use the geomean over the four cells of each category's
   share of the gap.
   - If the guide's four categories carry **≥ 60%**, the next plan ports
     provari's aarch64 kernels (and its x86 AVX2 ones) for `change_rows`,
     the transform and the dense layers, behind the bit-exact parity
     fixtures, with the gain estimated as the guide gap.
   - If the non-guide categories carry ≥ 60%, the next plan profiles that
     category's top functions against provari's before it proposes a lever
     ([gotchas](../../gotchas.md): a census share is not a lever).
   - Otherwise the report shows the split and asks the owner a Direction
     question.
6. **Docs.** All figures trace to `attribution.json`; budgets hold.

## Blind spots (the report restates them)

- **No hardware counters.** The profile shows time by function, but not
  cache misses or instructions per cycle, so "memory stalls" cannot be
  separated from "more work".
- **Inlining.** Fat LTO folds callees into callers, so attribution is
  self-time by symbol. The line tables are recorded, but there is no
  inline unwinding.
- **Different trees.** Per-node normalisation is fair only while the node
  ratios stay at 0.91–1.11, which holds for these cells.
- **One host.** These are aarch64 kernels; the x86 bench host needs the
  same split before any x86 claim.
- **Sampling at 4 kHz.** Categories below 1% are not read.

## Non-goals and risks

Non-goals:
- No search, guide, inference or default change; no throwaway kernel port.
- No set, cap, memory, thread or tablebase change; no re-pin.
- No row or scoreboard edit.

Estimated effort is about 3–3.5 h.

| Risk | Mitigation |
| --- | --- |
| `perf` cannot resolve symbols of one binary | line-tables builds; gate 2 stops on < 90% attribution |
| Profiling overhead differs by side | ±5% wall gate per side; the shares come from profiled runs, the walls from plain runs |
| The oracle build fails offline | stop and report; no substitute reference |
