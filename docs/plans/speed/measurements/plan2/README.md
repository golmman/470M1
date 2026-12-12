# Plan 2 evidence — V2: the `change_rows` gap

Execution session, 2026-12-12 (UTC), host `0aa5dec9aa8f`
([`env.json`](env.json)): aarch64, 8 CPUs (0–3 Icestorm, 4–7 Firestorm),
16 KB pages, cgroup quota 8, 8 GiB, rustc 1.100.1. Cap 10 s, 192 MB, seed 0,
one process at a time. Single-thread rows pin **CPU 4**; the defaults rows
pin `0-7`; the driver records `cpu` on every run. Commands are in
[`readings.sh`](readings.sh) (`preflight rows guard-check profile calls gates`); run logs
are local only. [`gates.py`](gates.py) is a one-off that reads this plan's
files; no bench tool computes a plan's gates, and it books no row.

Binaries and data: `target/release/470MI` = `f803b6aa…c2d8a2` from
`make release` with `pgo/aarch64.profdata` (`146acf88…`), 0 mismatch
warnings ([`builds/release.json`](builds/release.json)); provari v0.5.0
`b87d179…`, sha256 `19816d03…`, tablebase manifest `a0c7a69b…`
([`builds/oracle.json`](builds/oracle.json)). `tree-v2` **48/48** at
`--cpu 4` ([`identity/`](identity/)).

## Re-baseline rows

All claims passed `470MI check` and `provari check`: 86 in total (43 each
side), every row's claims accepted ([`gates.json`](gates.json) gate 1).

| Reading | Geomean | Coverage | Cells | Evidence |
| --- | ---: | --- | --- | --- |
| `goal-v1` strong, `--threads 1` (headline) | **0.8263** | 17/20 claimed, 3 unstable | short 0.5536 (4), mid 0.9897 (1), long **0.9303** (12) = nodes 0.878 × per node 1.0695 | [`goal-strong/`](goal-strong/) |
| `goal-v1` held-out | 0.9822 | 4/5 (1 unstable) | long 1.0986 (3) | [`goal-held-out/`](goal-held-out/) |
| guard, `--guide hand` | **1.1021** | 3/3 | `core` 1.0575, `1eb8` 1.2406, `db6a` 1.0204 | [`guard/`](guard/), [`guard-check.json`](guard-check.json) |
| `best-v1` strong, defaults (goal score) | **0.2377** | 15/24 claimed, 5 unstable, 4 censored | long 0.2328 (12) | [`best-strong/`](best-strong/) |
| `best-v1` held-out | 0.2787 | 4/5 (1 unstable) | long 0.2403 (3) | [`best-held-out/`](best-held-out/) |

The three unstable headline cells are short (`1eb8`, `9a85`, `e026`): the
reference's own spread is 27–50%. A 5-repeat diagnostic after the guard row
reads 1.1466 (`1eb8` 1.379, `core` 1.071, `db6a` 1.020), so the 1.1021 row
is not a fluke of three repeats. The 4 censored goal-score cells are the
reference's: provari `m1t` hit the 10 s cap on `3004`, `9c65`, `ca6a`, `d5fc`
on this host, so the goal score is over 15 cells, not 24. Our side found
24/24 and 5/5; the goal score's coverage is stated with it.

## Step 2 — where the gap is

`bench/profile.py record` on `dfc0` and `1051`, both sides, 5 interleaved
repeats, CPU 4 ([`profile/record.json`](profile/record.json),
[`profile/report.json`](profile/report.json)); `e026` as the fixed cell
([`profile/fixed.json`](profile/fixed.json)). The release binaries carry no
line tables, so `profile.py` mapped every symbol to `other`; the self cost is
read by symbol only. The observation-only counter ([`calls.patch`](calls/calls.patch))
is a scratch build (`cb1cc723…`, 0 mismatch warnings); its counters equal the
release binary's on both cells ([`calls/`](calls/)).

| Cell | Side | us/node | `change_rows` self | `follow` self | `first_layer` self |
| --- | --- | ---: | ---: | ---: | ---: |
| `dfc0` | ref | 2.0842 | 0.1776 | 0.0513 | 0.1049 |
| `dfc0` | cand | 2.3650 | **0.1854** | 0.0494 | 0.0848 |
| `1051` | ref | 2.1775 | 0.2045 | 0.0588 | 0.1139 |
| `1051` | cand | 2.3618 | **0.2052** | 0.0543 | 0.0932 |

`change_rows` self is **+0.0078 us/node** on `dfc0` (0.33% of our node time)
and **+0.0007** on `1051` (0.03%). The call structure is
**2.785 / 3.033 calls per node** and **4.269 / 4.328 rows per call**. The
probe's 0.140 vs 0.093 us/node did not reproduce here: on this host our
`change_rows` self is at provari's, and its callers are not more frequent.

## Verdict

The plan's step-2 bar was a lever worth **>= 2%** of the long band. The
`change_rows` delta is 0.03–0.33%, well below it. **V2 is negative**:
no candidate was built, no A/A was run (gate 5 not applicable), and the
16-register kernel stays unadopted (the probe sized it at 0.3%). The next
levers are V4 (children layout) and V3 (the upstream ask), in that order.

## Gate notes

1. **Correctness:** `make test-full` green; 86 claims accepted; `tree-v2`
   48/48. The preflight fixed the bench stub's wall (`test_bench`): a 0.2 s
   sleep, test-only, so both cells are claimed.
2. **Same search:** `tree-v2` 48/48; each one-thread side's counters are
   identical across repeats.
3. **Host:** `env.json` names the CPU map and the CPU-4 pin; every row's runs
   record `cpu` 4 (or `0-7`) and threads 1 (or 8).
4. **Profile:** release and scratch builds both 0 mismatch warnings and name
   the profile digest.
5. **A/A:** not run, no candidate.
6. **Keep:** V2 negative.
7. **Rows:** the re-baseline is booked. The guard reads **1.1021**, above its
   1.05 target on this host; the held-out delta is +0.1559, just over the
   initiative's 0.15. Both are host readings, not search changes.

## Blind spots

One host and CPU family; two profiled cells; the profile has no line tables,
so no file/area split; no PMU (no cycles or cache misses); the calls counter
is ours only (provari was not instrumented); short cells are unstable and
carry no factor; the goal score is over 15 of 24 strong cells because the
reference capped.
