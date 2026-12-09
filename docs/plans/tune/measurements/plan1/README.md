# `tune` plan 1 evidence — the sensitivity probe

2026-12-09 (UTC), 21:00–22:40, on host `930c8996c999` ([`env.json`](env.json)):
8 CPUs, cgroup 8 GiB. Counters only: no wall is read, no row, no claim.
Every run: `--seconds 40 --memory 192 --json --threads 1 --seed S --evals B`,
one process per CPU under `taskset`, base at B = 280M, an arm at
B = min(3 × base `child_evals`, 280M). [`bench/sweep.py`](../../../../../bench/sweep.py)
ran six workers on CPUs 1–7 (memory sizing: 8 GiB − 2.1 GB tmpfs − 1 GiB
reserve over 768 MB per run).

Binaries: `close` `a7844942…` (the reference, pool scan only); `tune` =
`build_bin.sh tune HEAD tune.patch` (`ff4447c` + [`tune.patch`](tune.patch)),
plain, `d935450e…` ([`builds/tune.json`](builds/tune.json)). The patch reads
each constant once per process from `TUNE_<NAME>`; it is never merged.

| Path | What |
| --- | --- |
| [`pool/`](pool/) | one-off `scan.py`: `close` at seed 0, 200M evals, on the 164 cells outside every set and on the 56 unique `atomic_solver` `Win` fixtures; 5 + 53 prove, 3 FENs illegal |
| [`cells/`](cells/) | `S.json` (20 tunable strong cells), `U.json` (5 pool + 53 `as-*`) |
| [`gates/`](gates/) | gate 2 (`identity.json`, `gate2.json`), gate 3 (`split40/`, `split10/`, `gate3.json`), gate 5 (`alone/`, `gate5.json`, [`gate5.sh`](gate5.sh)) |
| [`selection/`](selection/) | seeds 1–3, base + 20 arms, 4870 runs ([`selection.sh`](selection.sh)); `ratios.md` per arm |
| [`confirmation/`](confirmation/) | seeds 4–6, base + `EF_B_hi`, 470 runs ([`confirmation.sh`](confirmation.sh)) |
| [`decide.py`](decide.py) | the plan's statistic, written before any arm ran; [`verdict-selection.json`](verdict-selection.json), [`verdict.json`](verdict.json) |

## Result: GO, `EF_B` 5 → 8

Long cells (base median over seeds 1–3 ≥ 4M evals): 12 in S, 6 in U.
Score = geomean of arm nodes / base nodes over the long (cell, seed) pairs;
a lost run counts 3. Better / worse: pairs at ≤ 0.95 / ≥ 1.05.

| Arm | Value | Score | S | U | Short | Lost cells | Better / worse |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| `THREAT` | 2 / 6 | 1.085 / 1.042 | 1.096 / 1.064 | 1.060 / 0.994 | 1.021 / 1.031 | 1 / 1 | 13/21, 14/25 |
| `QUIET` | 5 / 14 | 1.110 / 1.032 | 1.081 / 1.045 | 1.181 / 1.004 | 1.000 / 1.040 | 1 / 0 | 10/32, 18/18 |
| `HANGING` | 8 / 23 | 1.053 / 0.966 | 1.058 / 0.960 | 1.043 / 0.981 | 1.013 / 0.981 | 1 / 0 | 14/18, 23/13 |
| `WEAK_THREAT` | 4 / 12 | 1.032 / 0.979 | 1.027 / 0.971 | 1.045 / 0.997 | 1.048 / 0.990 | 1 / 0 | 14/20, 18/15 |
| `EVASIONS` | 4 / 12 | 1.034 / 0.988 | 1.046 / 0.993 | 1.006 / 0.978 | 1.008 / 0.999 | 1 / 0 | 11/16, 15/12 |
| `UNLIKELY` | 1 / 3 | 1.143 / 0.967 | 1.112 / 0.972 | 1.218 / 0.954 | 1.145 / 1.000 | 2 / 0 | 14/32, 21/11 |
| `EF_A` | 5 / 15 | 1.114 / 1.046 | 1.195 / 1.038 | 0.946 / 1.065 | 1.035 / 1.103 | 0 / 2 | 4/30, 17/18 |
| `EF_B` | 3 / **8** | 1.234 / **0.872** | 1.237 / 0.908 | 1.226 / 0.795 | 1.092 / 0.942 | 1 / 0 | 3/42, **35/7** |
| `MAGNITUDE` | 0.125 / 0.375 | 1.285 / 1.163 | 1.264 / 1.136 | 1.334 / 1.227 | 1.026 / 1.093 | 2 / 0 | 9/39, 9/35 |
| `EPSILON` | 4 / 12 | 1.009 / 1.039 | 0.988 / 1.055 | 1.061 / 1.001 | 0.990 / 1.023 | 0 / 1 | 23/21, 18/19 |

Selection (score ≤ 0.95, U ≤ 1.00, ≤ 1 lost cell): `EF_B_hi` alone passes.
Confirmation, seeds 4–6 (≤ 0.96, U ≤ 1.00, ≤ 1 lost cell): **0.811**
(S 0.813, U 0.807), 51 long pairs, 0 lost, 37/7; short 0.941. Pass, so the
rule says **GO**.

Gates: 1 `git status` only `docs/`, `bench/`, `PROVENANCE.md`; `make test`
green. 2 `tree-v1` 48/48 on `tune` with no `TUNE_*`; `TUNE_NOPE=1`,
`TUNE_QUIET=x` exit 2. 3 `--seconds` 40 vs 10: 6/6 pairs identical.
4 every arm moves the counters. 5 five base pairs rerun alone: 5/5
identical. 6 no counted wall stop; long pairs dropped 4/54 (selection:
`18985` seed 3 two wall stops, `468f` seeds 2–3 base unproved at 280M,
seed 1 an arm's two wall stops) and 3/54 (confirmation: `468f` seeds 4–6).

## Blind spots

One constant at a time (no interactions); `EF_B` 8 is the edge of the
probed range and the trend is monotone (3: 1.234, 5: 1.0, 8: 0.872), so
the best value may lie beyond 8. Nodes, not wall. U's long group is 6
cells, `468f` mostly dropped. Seed 0 and the held-out cells never ran.
The 280M budget sits at the 40 s wall on `468f`/`9da3` under load.
