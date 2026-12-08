# `solo` plan2 evidence — the guide's weight tables read in place

One session, 2026-12-08 (UTC), 20:54–21:12, host `0a94a44e9403` (plan 1's
8-core aarch64 VM; 4 KB pages, THP `madvise`, glibc 2.43 with
`glibc.malloc.hugetlb = 1`; [`env.json`](env.json)). Cap 10 s, 192 MB,
seed 0; timed processes under `taskset -c 1` (the defaults start-up arm
on CPUs 0–7), one process at a time. Every command is in
[`readings.sh`](readings.sh) (`env build-base build-borrow startup tree aa
ab`; `rows` not run).

## Binaries

| Name | sha256 | What |
| --- | --- | --- |
| `base` | `64012768…7c5189` | `build_bin.sh base HEAD` (`f196575`): equal to parallel plan 3's `final` ([`builds/base.json`](builds/base.json)) |
| `borrow` | `cdede11d…fdd6f1` | the worktree with the change ([`builds/borrow.json`](builds/borrow.json)); `build_bin.sh borrow-patch HEAD borrow.patch` gives the same digest ([`builds/borrow-patch.json`](builds/borrow-patch.json)) |

[`borrow.patch`](borrow.patch) is the product change (not adopted; the
worktree was restored to HEAD).

## Results

| Reading | Value | File |
| --- | --- | --- |
| Start-up, `--threads 1 --memory 192`, 20 interleaved, `e026` (gate 4) | median wall `base` 12.70 ms, `base2` 12.63, `borrow` **5.09** (−7.60 ms; A/A −0.07); faults 2753 / 2812 / 1153; user 3.10 / 2.97 / 1.78 ms, system 9.34 / 9.31 / 3.19 | [`startup/threads1.json`](startup/threads1.json) |
| Same, `4445` (60 ms) | 60.37 / 60.60 / **55.98** ms (−4.39); the binary's own `ms` 49 / 49 / 52: part of the cut returns inside the search as first touches | same |
| Start-up, defaults (8 threads), diagnostic | `e026` 10.14 / 10.46 / 5.08 ms; `4445` 23.36 / 24.37 / 19.07 | [`startup/defaults.json`](startup/defaults.json) |
| Tree (gate 3) | `tree-v1` 48/48 on `borrow`; `--repeat` on the 3 guard cells identical counters and bytes on both binaries, and equal between them (proof sha256 included) | [`identity/`](identity/) |
| Wall A/A, `base` vs `base`, strong 20, 5 repeats (gate 5) | **0.9942**, 20/20, 0 unstable; short 0.9862 (7), mid 1.0033 (2), long 0.9978 (11); `e026` 0.9091, `ae87` 0.9592, `9a85` 1.0362 | [`aa/`](aa/README.md) |
| Wall A/B, `base` vs `borrow`, same shape (diagnostic) | **0.9081**, 20/20, 0 unstable, counters equal on every cell; short **0.7358**, mid 1.0068, long **1.0188** (time per node 1.0215); every long cell 1.0107–1.0246 | [`ab/`](ab/README.md) |
| `.pvr` bytes, A/A claims (`base`) vs A/B claims (`borrow`) | 20/20 equal | [`pvr-bytes.json`](pvr-bytes.json) |
| Claims | A/A 20/20, A/B 20/20 accepted by `470MI check` and `provari check` | `aa/claims.json`, `ab/claims.json` |

Short-cell deltas in the A/B (median wall, `borrow` − `base`): `e026`
−7.0 ms, `ae87` −7.7, `9a85` −6.4, `1eb8` −5.7, `4445` −4.0, `c580` −3.9,
`4610` −2.5. Long-cell deltas: +23 to +174 ms.

## Notes and blind spots

- The driver's bands split on `base`'s walls here, not provari's: its long
  band has 11 cells (`69b38`, 0.47 s, falls in mid), plan 1's had 12.
- The A/B ran chained after the A/A, before the A/A was read; after gate 5
  failed it is a diagnostic, not a keep reading.
- `env.json` was re-run after `build-base` (its first run preceded the
  binary).
- One host, warm page cache; no x86, no `hugetlb = 0` host, no
  multi-thread reading.
