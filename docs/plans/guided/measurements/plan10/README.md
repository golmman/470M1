# `guided` plan10 evidence — `G8`, where the per-node time goes

**Diagnostic: no row, no product change.** One host, x86_64 AMD Ryzen 9
5950X (AVX2, no AVX-512), container `fbedf432f84e`, cgroup quota 4 CPUs,
one session on 2026-12-02. This is not plan 9's Apple aarch64 host. `N = 1`,
cap 10 s, 192 MB, seed 0. Reference: provari `v0.5.0` (`b87d179`), plain
sha256 `e2c7696d…f028`. Candidate: `--features bundled-data` from
`git archive HEAD` (`329c088`), plain sha256 `241e100d…3b33`. Line-table
builds, the x86-64-v3 build, data and tablebase digests (`a0c7a69b…`) are
in [`env.json`](env.json). The host adaptation was written before any run:
[`host-adaptation.json`](host-adaptation.json).

## Result

Per node, our guide carries **96.5%** of the gap to provari (geomean over
the four cells). Our dense stacks alone carry **71.7%**. The rest of the
search costs about the same on both sides. Cells: µs per node, ours / provari's,
and in brackets each category's share of the gap (`attribution.json`):

| Category | `1898` | `1afa` | `db6a` | `core` | Four-cell |
| --- | ---: | ---: | ---: | ---: | ---: |
| guide: first layer | 0.44 / 0.25 (+6%) | 0.42 / 0.23 (+7%) | 0.44 / 0.23 (+9%) | 0.41 / 0.23 (+8%) | +7.6% |
| guide: transform | 0.46 / 0.06 (+12%) | 0.37 / 0.05 (+12%) | 0.35 / 0.05 (+13%) | 0.33 / 0.04 (+13%) | +12.6% |
| guide: dense stacks | 2.49 / 0.14 (+73%) | 1.96 / 0.11 (+71%) | 1.77 / 0.10 (+73%) | 1.70 / 0.11 (+69%) | +71.7% |
| guide: model step | 0.23 / 0.08 (+5%) | 0.19 / 0.07 (+5%) | 0.18 / 0.07 (+5%) | 0.17 / 0.08 (+4%) | +4.5% |
| child generation | 0.56 / 0.56 (+0%) | 0.63 / 0.60 (+1%) | 0.66 / 0.64 (+1%) | 0.63 / 0.60 (+1%) | +0.5% |
| movegen legality | 0.30 / 0.31 (−0%) | 0.33 / 0.37 (−2%) | 0.34 / 0.43 (−4%) | 0.34 / 0.40 (−2%) | −2.1%* |
| numbers/iteration | 0.42 / 0.31 (+3%) | 0.44 / 0.33 (+4%) | 0.43 / 0.32 (+5%) | 0.42 / 0.28 (+6%) | +4.5% |
| table probe/store | 0.09 / 0.11 (−0%) | 0.08 / 0.11 (−1%) | 0.08 / 0.09 (−1%) | 0.09 / 0.08 (+0%) | −0.5%* |
| proof/walk | 0.04 / 0.07 (−1%) | 0.07 / 0.09 (−1%) | 0.08 / 0.13 (−2%) | 0.07 / 0.09 (−1%) | −1.1%* |
| allocator/libc | 0.11 / 0.07 (+1%) | 0.10 / 0.07 (+1%) | 0.10 / 0.10 (−0%) | 0.11 / 0.10 (+0%) | +0.6%* |
| load/startup, tablebases | 0.01 / 0.01 | 0.00 / 0.00 | 0.01 / 0.01 | 0.03 / 0.02 | +0.1% |
| unattributed | 0.04 / 0.01 (+1%) | 0.05 / 0.01 (+1%) | 0.04 / 0.02 (+1%) | 0.03 / 0.01 (+1%) | +1.0% |
| unsampled (kernel) | 0.07 / 0.08 (−0%) | 0.05 / 0.04 (+0%) | 0.15 / 0.16 (−1%) | 0.28 / 0.26 (+1%) | −0.0%* |
| **measured** | 5.26 / 2.05 | 4.68 / 2.07 | 4.63 / 2.35 | 4.60 / 2.31 | |

\* A cell's share is ≤ 0, so this is the arithmetic mean, not the geomean.
Time per node ours / provari's: **2.56 / 2.25 / 1.97 / 1.99** (plan 9 on
aarch64: 1.89 / 1.72 / 1.63 / 1.65).

**Counters** (`stat.json`, one plain run per side): we execute
**2.13–2.82x** provari's instructions per node, at a *higher* IPC (2.86–2.92
against 2.69–2.72). On this host the gap is extra work, not memory stalls.

**Diagnostic outside the plan** (`time-x86-64-v3.json`, 3 interleaved
repeats, 3 cells). The same source built with
`RUSTFLAGS='-C target-cpu=x86-64-v3'` gives identical nodes and mates and
closes **62–72%** of the gap. The three-cell wall factor goes from 2.22 to
**1.41**. That build does not run on CPUs without AVX2, so it is evidence,
not a product option.

## Gates (detail in `attribution.json` → `gates`)

| Gate | Reading |
| --- | --- |
| 1 nodes and mate | provari matches plan 9 on 4/4 cells. Ours matches on 3/4. On `1afa6ba696a7` it reaches the 10 s cap on this host. A 30 s run gives plan 9's 2,395,622 nodes and mate 37 ([`tree-check.json`](tree-check.json)) |
| 2 instrument | the line-table builds give the same nodes and mates, with walls −0.5% to +2.9%. Profiled walls are +0.4% to +3.9%, except the `core` reference at **+6.2%**: perf adds about 45 ms of start and stop, and provari's own `ms` is +1.2%. Samples ≥ 8,485; unattributed ≤ 1.0% |
| 3 gap reproduced | **not within ±0.15 of plan 9**: +0.34 to +0.67, because the host changed. The gap is present (≥ 1.15) on all four cells, so the decision applies to x86_64 only |
| 4 closure | unsampled ≤ 5% on 5 of 8 side-cells. It is above 5% on the `core` reference (11.4%), the `db6a` reference (7.0%) and `core` ours (6.0%). That is kernel time, 0.07–0.09 s per run on both sides (rusage `sys_s`), and it carries −1% to +1% of the gap |
| 5 decision | guide **96.5%** (97.0% without the capped cell) ≥ 60%: the guide arm |

If the guide matched provari's per-node cost, the implied factor on these
four cells would be **1.04** (`if_guide_parity_geomean`). That is
arithmetic, not a row.

## Mapping

`perf_census.py` matches symbols after stripping generic arguments, first
match wins. It uses plan 4's categories for ours and plan 5's `RULES` for
provari, each preceded by `load/startup` and `tablebases`. Recorded Detail
choices:
- provari's `first_layer`/`later_layers`/`output_for` are dense stacks, and
  `products` and `legacy::avx2::list` are the transform;
- provari's `Dfpn::features` is the model step;
- `Dfpn::store` is table on both sides (plan 5's translation had it in
  numbers);
- `roundf` is numbers;
- `provari::format::` (its end-of-run proof walk) is proof/walk;
- `>::parse` and `from_text` are load.

`profiles/` holds the per-symbol tables, summed over 3 repeats.

## Reproduce

```
python3 runs.py time && python3 runs.py debug && python3 runs.py profile \
  && python3 runs.py stat && python3 perf_census.py
python3 runs.py time --cand-bin /tmp/470M1-plan10/v3/470MI --tag x86-64-v3 \
  --cells core,db6a741c723f,18985b7b1ff9
```

Raw `perf.data` stays in `/tmp/470M1-plan10/perf/` and is not committed.

## Blind spots

- Self time by symbol under fat LTO, with no inline unwinding.
- The counters are per run, not per category, so the per-category IPC is
  unknown.
- One host: the aarch64 split, where the headline is measured, is not
  measured here.
- Different trees: the node ratios are 0.91–1.11 (`1afa` on its full tree).
- At 4 kHz, categories below 1% are not read.
