# `guided` plan6 evidence

One host (`237ca30af7ae`, container UTS name), one session 2026-11-30, cap
10 s, memory 192 MB, `N = 1` (`PD13`), seed 0. Baseline `git archive HEAD`
(`208b9c6`) at `/tmp/470M1-base-plan6`, built `--features bundled-data`,
binary sha256 `ea18febc…0882` — bit-identical to plan 4's final bundled
binary and plan 5's baseline. The experimental flag build is
`c4a4e42e…a273`; it is not in the repository (see the report).

| Directory / file | Reading |
| --- | --- |
| `baseline/guard-r{1,2,3}/` | `--guide hand` on `core`, `easy-win`, `deep-win`; counters, mates and `.pvr` match plan 4/5 exactly, three repeats |
| `baseline/model-r{1,2,3}/` | `--guide model` on plan 4's five cells; counters, mates and `.pvr` match plan 4 exactly, three repeats |
| `baseline/four-r{1,2,3}/` | the four gate cells, `--guide model`; proof lengths 20 / 37 / 37 / 34, three repeats |
| `guard/` | driver row, old vs new default-off `--guide hand`, three cells × 3 interleaved repeats: coverage 3/3, geomean **1.0087**, counters identical |
| `guard-new/`, `model-new/` | the default-off flag build on the guard and five model cells: counters, mates and `.pvr` sha256 identical to `baseline/*-r1` on all 8 cells |
| `experiment/` | the gate: `--guide model` against `--grade-defences` on the four cells, three interleaved repeats |
| `diagnostic/` | one diagnostic repeat each on `core` and `1051b3d28a27`, not in the gate |
| `four-set.json`, `diagnostic-set.json` | the two driver-gated cell sets (sha256 `805595…654f` / `8898c0…1f68`) |
| `instructions.json` | `core` callgrind, `--guide hand --evals 200000`: +0.0038% for the default-off seam |
| `probe.py` | counters/mates/`.pvr` helper copied from plan 4 |

## Gate 3 — failed

Both arms must prove all four cells and the common-cell geomean must be
`< 0.97`. Only `db6a741c723f` was proven by both; the other three candidate
runs were censored at 10 s, so the common-cell geomean is that one factor.

| Cell | Base median [s] | Cand median [s] | Factor / bound | Base mate | Cand mate |
| --- | ---: | ---: | ---: | ---: | ---: |
| `db6a741c723f` (`deep-win`) | 1.5446 | 7.0693 | **4.5768** | 20 | 20 |
| `c2bf494a61e0` | 7.7753 | 10.0147 | censored, bound 1.2861 | 37 | — |
| `1afa6ba696a7` | 5.8278 | 10.0374 | censored, bound 1.7159 | 37 | — |
| `dfc0cc9f9cf8` | 4.9699 | 10.0319 | censored, bound 2.0121 | 34 | — |

Coverage **1/4**, geomean **4.5768** on the common cell; the bar is `< 0.97`.
Spread: base 0.088 / 0.131 / 0.012 / 0.141, candidate ≤ 0.026.

The candidate did *less* search on the one cell it proved
(`db6a`: 557,394 nodes / 7,576,685 child evals against 610,730 / 8,025,821)
and was still 4.58× slower. This is per-defence inference cost, not a larger
tree.

## Diagnostic (not in the gate)

| Cell | Base [s] | Cand [s] | Factor | Base evals | Cand evals |
| --- | ---: | ---: | ---: | ---: | ---: |
| `core` | 0.7652 | 4.0197 | **5.2531** | 3,929,183 | 3,998,015 |
| `1051b3d28a27` | 10.0093 | 10.0245 | both censored | 54,205,233 | 10,195,251 |

`core` keeps mate 15 in both arms with nearly the same child count; `1051…`
is still unproven at 10 s on both sides.

## Default and guard (`PD14`)

- `--guide hand` counters and mates are identical on all three guard cells
  (`guard/summary.json` `counters_identical: true`), and `.pvr` sha256 is
  identical to `baseline/guard-r1` (`guard-new/`). Geomean **1.0087**
  (`<= 1.05`).
- `--guide model` without the flag has identical counters, mates and `.pvr`
  on plan 4's five cells (`model-new/` against `baseline/model-r1`).
- `core` hand instructions: **299,070,531 → 299,081,957**, **+0.0038%**
  (`<= +0.5%`).

No row was started: gate 3 failed before step 5.
