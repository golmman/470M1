# `guided` plan12 evidence — `G8`, the last 5% per node

**Diagnostic: no row, no product change.** One host, x86_64 AMD Ryzen 9
5950X (AVX2, no AVX-512), container `be7c284b0d39` (same CPU model as plans
10–11's host, different container; `PD19`), cgroup quota 4 CPUs, one session
on 2026-12-02. `N = 1`, cap 10 s, 192 MB, seed 0. Reference provari `v0.5.0`
(`b87d179`), sha256 `e2c7696d…f028`. Candidate `git archive HEAD`, sha256
`5ce0d396…6c9b` — byte-identical to plan 11's candidate. Line-table builds
and data/tablebase digests are in [`env.json`](env.json).

## Result

Time per node, ours / provari's, is within ±0.05 of plan 11 on all four
cells. The four-cell ratio is **1.0518** (geomean); plan 11 read 1.0696 on
the same four cells (1.0509 on the 19-cell headline). `db6a741c723f` comes out at 0.992 in this session (plan 11:
1.035); the other three are 1.05–1.08.

Per category, the mean of the four cells (µs/node, ours / provari's /
difference). The last two columns are the noise floor: the larger per-repeat
range of the two sides, and whether the difference is read.

| Category | Ours | Provari | Δ | Range | Read |
| --- | ---: | ---: | ---: | ---: | --- |
| guide: first layer | 0.2610 | 0.2626 | −0.0016 | 0.0333 | no |
| guide: transform | 0.0540 | 0.0525 | +0.0015 | 0.0193 | no |
| guide: dense stacks | 0.1216 | 0.1202 | +0.0014 | 0.0255 | no |
| **guide: model step** | **0.2004** | **0.0762** | **+0.1242** | 0.0327 | **yes** |
| child generation | 0.6208 | 0.6147 | +0.0061 | 0.0660 | no |
| movegen legality | 0.3299 | 0.3885 | −0.0586 | 0.0523 | yes (ours faster) |
| **numbers/iteration** | **0.4462** | **0.3517** | **+0.0945** | 0.0561 | **yes** |
| table probe/store | 0.0901 | 0.1088 | −0.0187 | 0.0225 | no |
| proof/walk | 0.0684 | 0.1024 | −0.0340 | 0.0349 | no |
| allocator/libc | 0.0587 | 0.0870 | −0.0283 | 0.0190 | yes (ours faster) |
| unattributed | 0.0585 | 0.0249 | +0.0336 | 0.0277 | yes (not a lever) |
| unsampled | 0.0265 | 0.0298 | −0.0032 | 0.1580 | no |
| **total** | **2.3639** | **2.2506** | **+0.1133** | | |

- **The kernels are at parity.** Each of the three guide kernel categories is
  within ±0.02 µs/node on every cell (first layer −0.012 to +0.009,
  transform −0.011 to +0.007, dense −0.003 to +0.014). The plan's expected
  outcome holds.
- **The gap is the two scalar steps.** The model step is +0.1242 and
  numbers/iteration +0.0945. The difference is 0.0297, above the 0.01 tie
  threshold, so the decision rule targets the model step alone.
- **Legality and the allocator are faster on our side**, together −0.087.
  Table and proof walk are also negative but below the noise floor.
- **Work split.** Instructions per node are 28,180 ours against 27,274
  provari's (1.033); cycles per node are 11,309 against 10,582 (1.069). IPC
  is 2.49 against 2.58. The remaining gap is mostly less work per cycle, not
  more instructions. Per-category IPC is in `attribution.json`; the kernels'
  IPC is 2.83/2.83 (first layer), 2.98/2.87 (transform), 2.46/2.72 (dense).
- **If the model step alone reached provari's**, the four-cell time per
  node would be 0.996 (factor about **1.011**); with numbers too it would be
  0.954 (factor about **0.968**), because our legality and allocator stay
  faster. Per-node *parity* (every category equal) is different: it leaves
  the 19-cell node ratio 1.0147 (`sizing.json`, `(a)`).

## Gates (detail in `attribution.json` → `cells.*.gates`)

| Gate | Reading |
| --- | --- |
| 1 no product change | `git status` shows only `docs/`. Every plain run gives plan 11's nodes and mate on both sides, 4/4 cells |
| 2 instrument | line-table builds give the same nodes and mate; walls −2.9% to +7.1% of plain (seven of eight within ±5%, `1afa` ours +7.1%). Profiled walls are +5.1% to +13.0%: `perf`'s fixed start/stop and the larger two-event data file, not a different tree. Cycles samples per side and cell are 9,849–70,310, above 8,000. Unattributed is 2.05–3.13% of sampled; the `core` candidate is 0.13 points over the 3% bar, so its top symbols are listed below and the decision uses the attributed part |
| 3 gap reproduced | deltas from plan 11 are −0.0255, −0.0167, −0.0430, +0.0143, inside ±0.05. The ratio is ≥ 1.02 on 3/4 cells; `db6a` is 0.992. The model-step delta is positive on `db6a` too (+0.117), so the null on that cell does not drive the decision |
| 4 closure | the unsampled wall differs between the sides by −0.0105 to +0.0029 µs/node, inside the 0.02 bar, so it carries no gap |
| 5 noise floor | read: model step, numbers, legality, allocator, unattributed. Only the first four are levers; the last is diagnostic |
| 6 decision | see below |
| 7 docs | every figure here traces to `attribution.json` or `sizing.json` |

**Decision.** The largest read positive lever is the **model step**, +0.1242
µs/node. The arm is a line-level comparison with provari's `features` and
`model::`, then a bit-exact port against the `G5` fixtures. Numbers is
second at +0.0945 and waits, because the rule's 0.01 tie does not join them.

**Unattributed** (`core` candidate, 3.13%): 1.55%
`TakeWhile::try_fold::check` (table bucket walking), 1.48% `[unknown]`,
0.05% `__memcmp_avx2_movbe`. The other cells are below 3%.

## Mapping choices (Detail, fixed before any difference)

`perf_census.py` matches after stripping generic arguments, first match
wins. It uses plan 4's categories for ours and plan 5's `RULES` for provari,
both preceded by `load/startup` and `tablebases`, plus plan 12's rule:
`avx2::dense::{first_layer,later_layers}` → dense stacks and
`avx2::layer::{products,list}` → transform. `change_rows` was already first
layer. Provari's `first_layer`/`later_layers`, `products`/`list`, and
`Dfpn::features` keep plan 10's translation.

## Reproduce

```
make oracle tablebases
mkdir -p /tmp/470M1-plan12/plain
git archive HEAD | tar -x -C /tmp/470M1-plan12/plain
cp data/{model.json,network.nnue} /tmp/470M1-plan12/plain/data/
cp -a /tmp/470M1-plan12/plain /tmp/470M1-plan12/debug   # debug must not exist yet
(cd /tmp/470M1-plan12/plain && cargo build --release --features bundled-data)
(cd /tmp/470M1-plan12/debug && CARGO_PROFILE_RELEASE_DEBUG=line-tables-only \
  cargo build --release --features bundled-data)
(cd /tmp/470M1-oracle/provari && CARGO_TARGET_DIR=/tmp/470M1-plan12/provari-target \
  CARGO_PROFILE_RELEASE_DEBUG=line-tables-only cargo build --release --features bundled)
sha256sum /tmp/470M1-oracle/provari/target/release/provari
python3 runs.py time && python3 runs.py debug && python3 runs.py profile \
  && python3 perf_census.py && python3 sizing.py
```

Raw `perf.data` stays in `/tmp/470M1-plan12/perf/` and is not committed.
`profiles/` holds one table per repeat and their sum.

## Blind spots

- Self time by symbol under fat LTO; no inline unwinding. The model step and
  numbers are charged to whichever caller they are inlined into: our
  `ModelGuide::step` contains feature extraction and the model's two dots,
  while part of provari's model may sit in `Dfpn::mid` or `features`. The
  next plan's line-level comparison must reconcile the two before it sizes
  the port.
- Four cells chosen by plan 10 for the old gap. The six node-heavy cells are
  only in `sizing.json`.
- One host. aarch64 is unmeasured and still has no kernels.
- `perf` adds a per-run fixed cost that short runs see most; the shares come
  from sampled cycles and are normalised to the plain wall, and gate 4 shows
  the residue is symmetric between the sides.
