# Report 10 — `G8`: where the per-node time goes

**Plan:** [`plan10.md`](plan10.md) (`G8`, diagnostic). **Session:**
plan→execution, 2026-12-02. **Elapsed time:** ~1.5 h, including the oracle,
tablebase and four binary builds. **Status:** executed on a different host
than planned, under an adaptation written before any run. No product code,
no row, no scoreboard change.

## Owner summary

1. **Did it work?** Yes. The extra time per node is almost all in the
   learned guide (96%), and three-quarters of it is one part of it, the
   dense layers.
2. **Where are we?** Unchanged: **1.58x** provari's time on one thread,
   19/20 proved (plan 9, the Apple host; target below 1.0x). This
   measurement ran on an x86 machine and books no score.
3. **Surprise.** On this machine we are about 2x provari per node, not
   1.6x. Our guide code is not vectorised for x86 by default and provari's
   is. Just compiling for newer x86 CPUs closes about two-thirds of the
   gap.
4. **Needed from you.** **Goal:** is this x86 machine the bench host from
   now on? Recommendation: say which host you will keep. The scores are
   per host, and this one would read worse than 1.58x today. Silence: the
   next plan measures on the host it runs on and re-reads the score there
   first.
5. **Next.** Port provari's fast guide kernels (x86 and Apple), dense
   layers first, checked bit for bit against the current guide.

## Goal and verdict

Goal: find where our extra per-node time goes against provari, so that the
next plan targets a measured gap. **Met on x86_64.** Pre-registered decision
rule, gate 5: the guide's four categories carry **96.5%** of the gap
(geomean over four cells; 97.0% without the capped cell), well above 60%.
That selects the guide arm: port provari's SIMD kernels behind the
bit-exact parity fixtures. The plan's expected outcome, "the guide carries
most of the gap", holds, more strongly than expected.

## Results

Evidence: [`measurements/plan10/`](measurements/plan10/README.md), all
figures from [`attribution.json`](measurements/plan10/attribution.json).

| Cell | Time per node, ours / provari's (µs) | Ratio (plan 9, aarch64) | Guide share of gap | Dense stacks share |
| --- | ---: | ---: | ---: | ---: |
| `18985b7b1ff9` | 5.26 / 2.05 | 2.56 (1.89) | 96.4% | 73% |
| `1afa6ba696a7` | 4.68 / 2.07 | 2.25 (1.72) | 94.9% | 71% |
| `db6a741c723f` | 4.63 / 2.35 | 1.97 (1.63) | 100.6% | 73% |
| `core` | 4.60 / 2.31 | 1.99 (1.65) | 94.1% | 69% |

- **Inside the guide**, as four-cell geomeans of the gap share: dense stacks
  71.7%, transform 12.6%, first layer 7.6%, model step 4.5%. On every cell
  our dense stacks take 15–18x provari's AVX2 `first_layer` + `later_layers`
  per node. Provari's dense layers are 0.10–0.14 µs/node; ours are
  1.70–2.49.
- **Outside the guide** the two programs are within a few percent per node.
  Numbers/iteration is +4.5%; legality, table and proof walk are slightly
  faster on our side. This confirms report 5 on a second host and with a
  second instrument.
- **Counters**, which this host has: we run 2.13–2.82x provari's
  instructions per node at a higher IPC (2.86–2.92 against 2.69–2.72). The
  gap is extra work, not memory stalls. Plan 5's aarch64 callgrind
  (1.02–1.22x) does not carry over to x86.
- **x86-64-v3 diagnostic** (outside the plan, 3 cells, 3 interleaved
  repeats): the same source built with `-C target-cpu=x86-64-v3`
  keeps nodes and mates. The wall factor goes from 2.22 to **1.41**
  (geomean), closing 62–72% of the gap on each cell.
- **If the guide reached provari's per-node cost**, the implied factor on
  these four cells is **1.04** (arithmetic, not a row).

## Gates

1. **No product change. Partly passed.** `git status` shows only `docs/`;
   no row, scoreboard unchanged. Provari's nodes and mates equal plan 9's
   on 4/4 cells. Ours equal plan 9's on 3/4. On `1afa6ba696a7` our run
   reaches the 10 s cap on this slower-per-node host (about 2.15M nodes).
   The deadline only stops the search, and a 30 s run gives plan 9's
   2,395,622 nodes and mate 37
   ([`tree-check.json`](measurements/plan10/tree-check.json)). The literal
   rule says stop; I did not stop, because the evidence shows the same tree.
   The cell keeps its capped per-node reading, and the decision is also
   given without it.
2. **Instrument. Passed, with one miss of 1.2 points.** The line-table
   builds give the same nodes and mates, with walls −0.5% to +2.9%.
   Profiled walls are within +3.9%, except the `core` reference at +6.2%:
   that is perf's fixed start and stop (about 45 ms), and provari's own
   clock moved +1.2%. Samples ≥ 8,485 per side and cell; unattributed
   ≤ 1.0%.
3. **Gap reproduced. Failed as written; adapted reading passed.** The
   ratios are +0.34 to +0.67 above plan 9's. The host changed, which is
   what the gate detects. The pre-written adaptation applies the rule if
   the gap is present (≥ 1.15) on every cell: 1.97–2.56. Every conclusion
   here is x86_64-only.
4. **Closure. Partly passed.** Unsampled time is ≤ 5% on 5 of 8 side-cells
   and 6.0–11.4% on the three short runs. It is kernel time (0.07–0.09 s
   per run, about equal on both sides), so it is its own row and carries
   −1% to +1% of the gap. As written, the gate summed sample shares to 1;
   the adaptation made it a real check.
5. **Decision rule. Applied:** guide arm, 96.5%.
6. **Docs. Passed.** Figures trace to `attribution.json`, `tree-check.json`
   and `env.json`. This report is under 12 KB.

## Scope changes and problems

- **Host.** The owner ran the plan on x86_64, not the probed aarch64 VM.
  [`host-adaptation.json`](measurements/plan10/host-adaptation.json) was
  written before any run. Provari dispatches AVX2 kernels here
  (`sfnnv20.rs:1434–1720`), so the plan's NEON basis has an x86
  counterpart. Hardware counters work, which partly closes blind spot 1.
- **Added, not gated:** a `perf stat` run per side and cell, and the
  x86-64-v3 build. The v3 build changes no source and books nothing.
- **Mapping choices** (Detail), listed in the measurement README. The one
  that moves a census number is `Dfpn::store`, now table on both sides;
  plan 5's translation had it in numbers.
- **The x86 picture is worse than the headline.** This host would read
  about 2.2x on these cells against the 1.58x headline. That is a
  per-host fact, not a regression: same source, same trees.

## Blind spots

- Self time by symbol under fat LTO, with no inline unwinding.
- The counters are per run, not per category.
- One host: the aarch64 split, where the headline lives, is unmeasured.
  There, NEON is baseline and the gap is 1.6–1.9x, so the gain there will
  be smaller.
- Node ratios are 0.91–1.11; categories below 1% are not read.

## Missing tests

None needed: no product code changed. The scripts are evidence helpers, as
in plans 4 and 5.

## Open parts and next steps

- **Option 1 (the rule's arm):** port provari's dense-layer kernels first
  (AVX2 and aarch64 `dotprod`, 72% of the gap), then the transform
  (`products`, `list`) and `change_rows`. They go behind run-time feature
  detection, the bit-exact parity fixtures and the `unsafe-feature` gate,
  with a `PROVENANCE.md` row per copied fragment. Estimated gain: on x86
  down to about 1.0–1.1x on these cells; on aarch64 the plan's 1.1–1.3x
  stands, unmeasured. Cheapest decisive check: dense stacks alone on `core`
  on both hosts.
- **Option 2 (changes the formulation):** no hand kernels. Compile the
  existing portable guide functions twice, with `#[target_feature]`
  multiversioning (x86-64-v3 / aarch64 `dotprod`) and run-time dispatch.
  Measured here: 62–72% of the gap for no copied code. Cheapest decisive
  check: multiversion only `output_for` and time `core`.
- **Option 3:** answer the Goal question on the bench host first. It
  decides which architecture the next headline row is measured on.
