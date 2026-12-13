# Plan 3 evidence — V4: the children layout

Execution session, 2026-12-12 (UTC), host `0aa5dec9aa8f`
([`env.json`](env.json)): aarch64, 8 CPUs (0–3 Icestorm, 4–7 Firestorm),
16 KB pages, rustc 1.100.1. Cap 10 s, 192 MB, seed 0, one process at a time;
single-thread runs pin **CPU 4**. Commands are in [`readings.sh`](readings.sh)
(`env preflight probe profile calls aa ab-v4 ab-cand ab-headpgo gates`).
[`gates.py`](gates.py) and [`proofs.py`](proofs.py) are one-offs that read this
plan's files; they book no row.

Binaries: baseline `target/release/470MI` = `f803b6aa…c2d8a2` from
`make release` with `pgo/aarch64.profdata` (`146acf88…`, 0 mismatch warnings,
[`builds/release.json`](builds/release.json)); V4 with the committed profile
`8871aaeb…` ([`builds/candidate-oldpgo.json`](builds/candidate-oldpgo.json));
V4 with a profile retrained on the V4 tree `052e4403…`
([`builds/candidate.json`](builds/candidate.json)); HEAD with a profile
retrained on HEAD `7e78f928…` ([`builds/head-newpgo.json`](builds/head-newpgo.json)).
Provari v0.5.0 `b87d179…`, sha256 `19816d03…`; tablebase manifest
`a0c7a69b…` ([`builds/oracle.json`](builds/oracle.json)).

## Probe

`bench/profile.py record` on `dfc0` and `1051`, both sides, 5 repeats, CPU 4
([`profile/record.json`](profile/record.json)). The release binary carries no
debug info, so `combine` is inlined into `mid` and cannot be separated; the
probe used a debug-info copy of the release binary, gated by counters and by
wall (`0.9994` of release, [`builds/probe-ab.json`](builds/probe-ab.json)).
The V4 probe then built a scratch counter
([`calls/calls.patch`](calls/calls.patch), `pgo_mismatch_warnings` 0,
counters equal, [`calls/`](calls/)).

| Cell | Side | `combine` self | `mid` self | node time | `combine` share | gap |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| `dfc0` | ref | — | 0.1769 | — | — | — |
| `dfc0` | cand | **0.1704** | 0.0203 | 2.3852 | **7.14%** | +0.0138 |
| `1051` | ref | — | 0.1793 | — | — | — |
| `1051` | cand | **0.1667** | 0.0217 | 2.3819 | **7.00%** | +0.0091 |

The gap is our `combine`+`mid` minus provari's `mid` (provari's `combine` is
inlined too, so this is an upper bound on the combine gap); its mean is
**+0.0115 us/node**. Gate 3 passes: the combine share is far above 2% and the
mean gap is above 0.01. Calls: **1.435 / 1.547 combine calls per node**,
**17.38 / 15.28 children per expansion**, **21.99 / 19.09 children per
combine** ([`calls/counts.json`](calls/counts.json)). The hot read is about
20 children at a 40-byte stride, ~13 cache lines; a dense 8-byte array is ~3.

## A/A (gate 5)

Baseline against itself, CPU 4. Long band: 12 cells, 20 repeats,
geomean **0.99974**, largest `|r − 1|` **0.00186**, largest spread 4.0%
([`aa/long.json`](aa/long.json)) — **pass**. Short band: 4 cells, 5 repeats,
geomean **0.9261**, largest `|r − 1|` 0.410, spreads 12–75%
([`aa/short.json`](aa/short.json)); resized once to 20 repeats, geomean
**0.9677**, largest `|r − 1|` 0.289, all four cells unstable
([`aa/short-resized.json`](aa/short-resized.json)). The short bar (`0.02`) is
below the instrument's resolution on this host; the short cells carry no
factor and the keep decision uses the long band.

## Keep A/B (gate 6)

20 repeats on the long band, 5 on the short, CPU 4; every cell's counters
identical.

| Comparison | Long band | Cells worse than 1.0 | What it is |
| --- | ---: | ---: | --- |
| V4 with the committed profile | **1.0050** | 12/12 | the layout alone |
| HEAD with a profile retrained on HEAD | **0.9075** | 0/12 | the stale-profile refresh alone |
| V4 with a profile retrained on V4 | **0.9093** | 0/12 | layout + refresh |

Evidence: [`ab/v4-long.json`](ab/v4-long.json), [`ab/v4-short.json`](ab/v4-short.json),
[`ab/headpgo-long.json`](ab/headpgo-long.json), [`ab/cand-long.json`](ab/cand-long.json).
The layout is **0.5% slower** on every long cell; the 9% is the profile
retrain, and HEAD alone reproduces it. V4 is **negative**.

## Correctness (gates 1–2, 4)

- `make test-full` green; `tree-v2` **48/48** for the baseline and **48/48**
  for the V4 binary at CPU 4 ([`identity/`](identity/)).
- `.pvr` bytes equal and accepted by `470MI check` and `provari check` on
  all 16 A/B cells and the three guard cells (19 checks; `db6a` both model
  and hand) ([`proofs.json`](proofs.json)).
- Every A/B cell's `found`, `mate`, `nodes`, `child_evals` and `expansions`
  are identical.
- All builds show 0 profile-mismatch warnings and name their profile digest
  ([`builds/`](builds/)).

## Guard diagnostic (gate 7)

`--guide hand`, 5 repeats, CPU 4: geomean **1.1068** (`core` 1.0683, `1eb8`
1.2438, `db6a` 1.0206) ([`guard-check.json`](guard-check.json)). Still above
the 1.05 target on this host; the hand-path `EF_B` remains the tune backlog
row.

## Verdict and blind spots

**V4 negative; no ledger row.** The plan's premise — a stale profile would
quietly lose the gain — was right, but the stale profile is the committed
one: it was trained at an older commit, and retraining it on the unchanged
HEAD tree is worth **9.25%** on the long band. That is a profile refresh, not
the children layout, and it needs its own plan and gates before it is booked.

Blind spots: one host and CPU family; `combine` is measured through debug
info, and provari's combine is not separable, so the gap is an upper bound;
no PMU (no cycles or cache misses); the short band is below the instrument's
resolution; the profile refresh is read on the long band only, not yet on the
headline, held-out, guard or goal score.
