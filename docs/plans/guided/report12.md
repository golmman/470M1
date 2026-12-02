# Report 12 — `G8`: where the last 5% per node goes

**Plan:** [`plan12.md`](plan12.md) (`G8`, lever L3, diagnostic). **Session:**
plan→execution, 2026-12-02. **Elapsed time:** ~2 h, including the oracle and
tablebase fetch, four builds, the timing, the profiles and the docs.
**Status:** executed on x86_64. No product code, no row, no scoreboard
change. Gates 1, 3, 4, 5 and 7 passed; 2 passed partly (below); 6 applied
its pre-registered rule.

## Owner summary

1. **Did it work?** Yes. The copied guide kernels now cost the same as
   provari's. The remaining 5% per node is two small scalar steps: the
   learned model and the number handling.
2. **Where are we?** Unchanged: **1.07x** provari's time on one thread,
   19/20 proved, target below 1.0x. This session books no score.
3. **Surprise.** The kernels are at parity on every cell, to within
   0.014 µs per node. The model step is still 0.124 µs per node above
   provari's, about 2.6 times its cost. One check position came out at
   parity rather than 3.5% slower; that is inside this plan's noise band.
4. **Needed from you.** Nothing.
5. **Next.** Port the model step bit for bit after a line-level comparison;
   numbers is second. That alone reads about 1.01, and both about 0.97.
   Even full per-node parity leaves 1.0147 from the node ratio, so the
   report also sizes the other levers.

## Goal and verdict

Goal: split the remaining extra time per node against provari by category,
then size the levers that could reach below 1.0x. **Met.** The pre-registered
decision rule reads the model step as the largest positive lever, +0.1242
µs/node, and numbers second at +0.0945. The expected outcome holds: the
three guide kernel categories are at parity (each within ±0.02 µs/node), and
the gap sits in the model step and numbers, partly offset by our faster
legality and allocator.

## Results

Evidence: [`measurements/plan12/`](measurements/plan12/README.md), all
figures from `attribution.json` and `sizing.json`; lines, hashes and host in
`env.json`.

| Cell | Time per node, ours / provari's (µs) | Ratio | Plan 11 |
| --- | ---: | ---: | ---: |
| `18985b7b1ff9` | 2.2769 / 2.1185 | 1.0748 | 1.1003 |
| `1afa6ba696a7` | 2.2620 / 2.0950 | 1.0797 | 1.0964 |
| `db6a741c723f` | 2.4110 / 2.4302 | 0.9921 | 1.0351 |
| `core` | 2.5058 / 2.3588 | 1.0623 | 1.0480 |
| Four-cell geomean | | **1.0518** | 1.0696 |

- **The 5% split.** Four-cell mean, ours / provari's / Δ, in µs/node:
  model step **0.2004 / 0.0762 / +0.1242**; numbers/iteration **0.4462 /
  0.3517 / +0.0945**; legality −0.0586 and allocator −0.0283 (ours faster);
  child generation +0.0061; table probe/store −0.0187 and proof walk
  −0.0340 (both under the noise floor); load, tablebases and unsampled
  together within 0.004. The three kernels are 0.2610 / 0.2626,
  0.0540 / 0.0525 and 0.1216 / 0.1202. The full table is in the measurement
  README.
- **Noise floor.** Five categories are read: model step, numbers, legality,
  allocator and unattributed. The first four are levers; unattributed is
  diagnostic. The model step and numbers differ by 0.0297, above the rule's
  0.01 tie, so only the model step is targeted.
- **Work, not instructions.** Instructions per node are 28,180 ours against
  27,274 provari's (1.033); cycles per node are 11,309 against 10,582
  (1.069); IPC is 2.49 against 2.58. The gap is now less work per cycle, not
  more work. Per-category IPC is in `attribution.json`; the kernels read
  2.83 / 2.83, 2.98 / 2.87 and 2.46 / 2.72.
- **If the model step alone reached provari's cost**, our four-cell time
  per node would be 0.996, and the factor about **1.011**; with numbers too
  it would be 0.954, and about **0.968**, because our legality and allocator
  stay faster. Per-node *parity* (every category equal) is a different
  what-if: it leaves the 19-cell node ratio 1.0147. That is why the plan
  sizes the other levers as well.

**Sizing** (`sizing.json`; arithmetic, not a row):

- **(a) Per-node parity** gives the 19-cell node ratio, **1.0147**. It is
  above 1.0, so per-node work alone cannot beat provari on this ruler.
- **(b) L1 memo.** The position-pure guide work (first layer, transform,
  dense stacks) is 0.4366 µs/node, 18.5% of our time. At r = 1.30–1.51
  expansions per distinct position, caching it saves **0.1007–0.1475**
  µs/node gross of the lookup, which is **0.045–0.067** of the headline:
  1.0664 → **1.021 to 1.000**. The model's two 1024-weight dots are not
  separable from feature extraction in the self-time profile, so they stay
  out. Placement: a hash and a value per distinct position is 1.4–1.6 MB on
  `core` (1.6 MB) up to 12.3–14.3 MB on `1afa`; keeping the whole
  `Transformed` (~1.55 KB per position) is 182–219 MB on `core`, past the
  192 MB search budget.
- **(c) Nodes.** The six cells above 1.2 carry more than the whole net node
  ratio: the other 13 are net negative. Removing their excess alone takes
  the 19-cell node ratio to **0.9538**, and the headline to **1.0024**.

## Gates

| Gate | Reading |
| --- | --- |
| 1 no product change | **Pass.** `git status` shows only `docs/`. Every plain run gives plan 11's nodes and mate on both sides, 4/4 cells. Provari's binary hash is unchanged; our plain build reproduces `5ce0d396…` |
| 2 instrument | **Partly.** Line-table builds give the same nodes and mate and walls −2.9% to +7.1% of plain; seven of eight are within ±5%, `1afa` ours at +7.1%. Profiled walls are +5.1% to +13.0% of plain, over the ±5% bar on all eight side-cells: that is `perf`'s fixed start and stop plus the larger two-event data file, not a different tree. Cycles samples are 9,849–70,310 per side and cell, above 8,000. Unattributed is 2.05–3.13%; the `core` candidate is 0.13 points over the 3% bar, so the report lists its top symbols and the decision uses the attributed part |
| 3 gap reproduced | **Pass on the pre-registered reading, with one caveat.** Deltas from plan 11 are −0.0255, −0.0167, −0.0430 and +0.0143, all inside ±0.05. The ratio is ≥ 1.02 on three cells; `db6a` is 0.992. Its model-step delta is still +0.117, so the null on that cell does not drive the decision |
| 4 closure | **Pass.** The unsampled wall differs between the sides by −0.0105 to +0.0029 µs/node, inside the 0.02 bar |
| 5 noise floor | **Pass.** Model step, numbers, legality and allocator each have the same sign on all four cells, a mean |Δ| ≥ 0.02, and a mean above the larger per-repeat range |
| 6 decision | **Applied.** Largest positive lever: **model step**, +0.1242 µs/node. Arm: line-level comparison with provari's `features` and `model::`, then a bit-exact port against the `G5` fixtures |
| 7 docs | **Pass.** Figures trace to `attribution.json` and `sizing.json`; budgets hold |

**Unattributed** on the `core` candidate (3.13%): 1.55%
`TakeWhile::try_fold::check` (table bucket walking), 1.48% `[unknown]`,
0.05% `__memcmp_avx2_movbe`. The other side-cells are below 3%. The mapping
was fixed before any difference was computed; I did not add a needle for
this symbol after seeing it.

## Scope changes and problems

- **Host (Detail).** The container is `be7c284b0d39`, not plan 10/11's
  `fbedf432f84e`; the CPU, quota, governor and `perf` are the same. `PD19`
  makes this a per-host reading, not a re-baseline: no score is booked.
- **Profiled walls (Detail).** The pair `cycles:u,instructions:u` works on
  this AMD host, so the plan's two-pass fallback was not used. Its overhead
  is larger than plan 10's `cpu-clock` single event, especially on short
  runs. The attribution uses the sampled cycles and normalises to the plain
  wall; gate 4 shows the residue is symmetric.
- **Parser bug (Detail).** The first profile pass wrote empty tables because
  the parser appended a colon to the event name. `runs.py parse` re-read the
  same `perf.data` files; no new run and no product code changed.
- **`db6a` at parity.** 0.992 against plan 11's 1.035, inside the gate's
  ±0.05. Three repeats are stable on each side; the cell is short (1.3 s) and
  the difference is 0.04 of a ratio. The decision is unchanged if it is
  dropped: model step +0.127, numbers +0.099 over the other three.
- **A census share is not a lever.** Unattributed is read positive but is
  not ranked, and numbers is second rather than tied; both are recorded in
  `attribution.json` → `decision`.

## Blind spots

- Self time by symbol under fat LTO, with no inline unwinding. Our
  `ModelGuide::step` holds feature extraction and the model's two dots;
  part of provari's model may sit in `Dfpn::mid` or `features`. The
  model-step and numbers deltas must be reconciled line by line before the
  port is sized.
- Four cells chosen by plan 10 for the old gap. The six node-heavy cells
  appear only in the sizing.
- One host: aarch64 is unmeasured and still has no kernels.
- `perf`'s fixed per-run cost is largest on the short cells; the shares are
  normalised and gate 4 bounds the residue.

## Missing tests

None. No product code changed; `runs.py`, `perf_census.py` and `sizing.py`
are evidence helpers, as in plans 4, 5 and 10.

## Open parts and next steps

- **Option 1 (the rule's arm, recommended):** line-level compare our
  `ModelGuide::step` with provari's `features` and `model::`, split the
  feature extraction from the two dots, then port what differs behind the
  bit-exact `G5` fixtures. Numbers (+0.0945) is the follow-up. Estimated
  gain: up to 0.22 µs/node on these cells, about 10% of our per-node time;
  the model step alone reads about 1.011, and with numbers about 0.968.
  Cheapest decisive
  check: `perf annotate` of `step` and `features` on `core` before any code.
- **Option 2 (changes the formulation):** take the L1 memo instead. It is a
  pure wall lever, tree-invariant, and sized at 1.0664 → 1.00–1.02. Cheapest
  decisive check: memo `output_for`'s value on `core` and time it. It needs
  the 12 B placement decision in the table entry.
- **Option 3:** the tree lever. The six node-heavy cells carry the whole
  1.0147; removing their excess reaches about 1.00 by itself. Cheapest
  decisive check: count our extra nodes per proof move on one cell against
  provari's tree, no build.
