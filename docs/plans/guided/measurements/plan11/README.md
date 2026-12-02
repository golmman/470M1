# `guided` plan11 evidence — `G8`, provari's AVX2 guide kernels

One host, x86_64 AMD Ryzen 9 5950X (AVX2, no AVX-512), container
`fbedf432f84e`, cgroup quota 4 CPUs, one session on 2026-12-02. This is
plan 10's host, not plan 9's Apple aarch64 host. `N = 1`, cap 10 s, 192 MB,
seed 0. Reference provari `v0.5.0` (`b87d179`) sha256 `e2c7696d…f028`.
Base is `git archive HEAD` (`3e20a70`), sha256 `241e100d…3b33`, the same
bytes as plan 10's build. Candidate is base plus the plan 11 source, sha256
`5ce0d396…6c9b`. Both are built with `--features bundled-data` and run
from `/tmp`. Data and tablebase digests are in [`env.json`](env.json).

| Directory / file | Reading |
| --- | --- |
| `base-strong/` | re-baseline, `goal-v1` strong, base binary: **16/20**, geomean **1.7068**; censored `1051b3d28a27` (1.0903), `1afa6ba696a7` (1.7768), `b9a7ed7eb368` (2.2318), `c2bf494a61e0` (1.5371) |
| `base-held-out/` | 5/5, geomean **1.6712** |
| `cand-strong/` | the row: **19/20**, geomean **1.0664**; censored `1051b3d28a27` (bound 1.0937); 19/19 claims accepted by both checkers |
| `cand-held-out/` | 5/5, geomean **0.9999**, delta −0.0665 vs strong; 5/5 accepted |
| `guard/` | `--guide hand`, candidate: 3/3, geomean **0.9491**; `.pvr` sha256 `32ffb30d…` / `71472321…` / `50f062de…` equal plan 9's |
| `core.json` | `core`, 3 interleaved plain repeats (provari `m1t`, base, candidate), then `perf stat` 3 runs per binary |
| `tree-check.json` | gate 2: base vs candidate, 5 cells × {default, `--guide hand`}, 120 s cap, with proofs |
| `analysis.json` | gates 2, 3, 5, 6, 7 computed from the files above |

The scripts are `tree_check.py`, `core_runs.py` and `analysis.py`. The rows
use `bench/run_bench.py --mode row --set bench/sets/goal-v1.json --guide
model --threads 1 --tablebases …/3-4-5 --repeats 3 --candidate-defaults
--candidate-bundled --claim`, run in this order: base strong, base held-out,
candidate strong, candidate held-out, guard, `core`. Provari proved 20/20
and 5/5 in both sessions.

## Result

- **Wall.** Candidate / re-baseline **0.6248** (0.6124 on the 16 cells both
  prove). The gate is ≤ 0.65.
- **Time per node**, ours / provari's: `18985b7b1ff9` **1.100**,
  `1afa6ba696a7` **1.096**, `db6a741c723f` **1.035**, `core` **1.048**.
  Plan 10 read 2.56 / 2.25 / 1.97 / 1.99. Over all 24 claimed cells the
  range is 0.95–1.14.
- **`core` instructions:u** (median of 3): 18.471e9 → **8.628e9** (0.467x).
  The `core` wall goes from 1.389 s to 0.740 s, against provari's 0.754 s.
- **Same tree.** The 21 cells proved by both binaries have equal nodes,
  `child_evals`, mate and `.pvr` bytes. The 10 tree-check pairs are equal
  and every candidate proof there is accepted by both checkers. The 3
  repeats of each cell are identical. The candidate's `child_evals` equal
  plan 9's aarch64 row cell for cell.

## Notes

- The driver's `counters_identical` puts the reference's counters in the
  same set as the candidate's, so it reads `false` whenever both sides prove
  (plan 9 shows the same). `analysis.py` checks the candidate's repeats on
  their own instead.
- The tree check runs at 120 s, so its trees differ from the 10 s rows
  (`1afa6ba696a7`: mate 33, not 37). Above about 43 s, `memory::split` gives
  the proofs more of the 192 MB and the table less. The cap is part of a
  row's configuration. Both binaries have the same tree at either cap.
