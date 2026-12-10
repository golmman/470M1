# `tune` plan 2 evidence — adopting `EF_B`

2026-12-09 22:50 – 2026-12-10 08:40 (UTC), host `930c8996c999`
([`env.json`](env.json)): 8 CPUs, cgroup 8 GiB, the `speed` plan 1
container. Sweeps are counters only (plan 1's shape). Timed readings run
one process at a time, cap 10 s, 192 MB, seed 0. One-thread rows run
under `taskset -c 1` with `--candidate-threads 1`; default rows run
unpinned (8 threads). Commands: [`pick.sh`](pick.sh) (value pick),
[`readings.sh`](readings.sh) (`env aa ab guard threaded rows stress`),
[`gates.py`](gates.py) (gates 1–7, written before the A/A), and
[`bench/sweep_score.py`](../../../../../bench/sweep_score.py).

Binaries: `pgo` `657ec343…` (base, today's product); `tune` `d935450e…`
(plan 1's scratch build, `TUNE_EF_B`); `ef` = the worktree with `EF_B`
8, `make pgo` profile `146acf88…`, `PGO_USE` build `225d68bc…` =
`make release` ([`builds/`](builds/)); `ef16` = the same with `EF_B` 16,
`7f30ec19…`, profile `3e01e9ac…` (`builds/*-16.json`).

| Path | What |
| --- | --- |
| `pick/`, `pick-score.json` | seeds 7–9, base + `EF_B` 8, 10, 12, 16 on plan 1's S + U; long set from plan 1's selection |
| `pick2/`, `pick2-score.json` | seeds 10–12, base + 8 + 16 (gate 2's second step) |
| `builds/` | `ef.json`, `train.json`, `release.json`, `diff.txt` (8); `*-16.json`, `diff-16.txt` |
| `identity/`, `identity-16/` | `tree-v1` mismatch + `tree-v2` write, `tree-v2` 48/48 on `ef` and on `tune` with `TUNE_EF_B`, guard repeats; `identity-16/tree-v2-16.json` is 16's golden |
| `aa/` | `pgo` vs `pgo`, `goal-v1` strong, long cells 5 repeats, short 20, claims |
| `ab/`, `ab-16/` | `pgo` vs `ef`, same shape |
| `guard-pair/`, `guard-pair-16/` | hand guide, `pgo` vs `ef`, 20 repeats |
| `threaded/`, `threaded-16/` | defaults, `best-v1` strong, 5 repeats |
| `goal-strong/`, `goal-held-out/`, `guard/`, `best-strong/`, `best-held-out/`, `decompose.json` | the rows on `ef` (8) |
| `stress-best.json` | `best-v1` all 29 cells × 3, defaults, both checkers |
| `gates.json`, `gates-16.json` | gate readings for 8 (gate 2 records the pick of 16) and for 16 |

## Result: `EF_B` 5 → 8 adopted

| Reading | 16 | 8 |
| --- | ---: | ---: |
| Pick score, seeds 7–9 (long nodes vs base) | 0.612 | 0.784 |
| Pick score, seeds 10–12 | 0.662 | 0.854 |
| A/B strong / long / short (wall vs `pgo`) | 0.7865 / 0.651 / **1.1407** | 0.8115 / 0.7988 / 0.7549 |
| Hand guard pair | 1.1253 | 1.1506 |
| Threaded (without `18985`) | 0.8083 | 0.9067 |
| Gate 6 | fail (short) | pass |

A/A: 1.0017, long 1.0024, short 1.0009, 4 unstable. Rows on 8: headline
**0.738** (20/20; long 0.8414 = nodes 0.8764 × time per node 0.9622),
held-out 0.8452 (5/5), guard 0.9205, goal score **0.1908** (24/24;
without `18985` 0.1936), its held-out 0.2218 (5/5). Stress 87/87
accepted by both checkers, no stall. `make test-full` green.

## Blind spots

One host and one aarch64 profile. Gate 2 read only the long pairs. Its
pooled short diagnostic (60 cells, mostly `as-*`) hid the bench's short
cells' rise at 16. The threaded pair claims 12 of 24. Logs are kept
locally only (`/tmp/470M1-tune2/`).
