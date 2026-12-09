# `solo` plan3 evidence — the guide's tables read in place, copied after 100 ms

One session, 2026-12-09 (UTC), 13:06–13:48, host `0a94a44e9403` (plans
1–2's 8-core aarch64 VM; 4 KB pages, THP `madvise`, glibc 2.43 with
`glibc.malloc.hugetlb = 1`; [`env.json`](env.json)). Cap 10 s, 192 MB,
seed 0; timed processes under `taskset -c 1` (the defaults start-up arm
on CPUs 0–7), one process at a time. Every command is in
[`readings.sh`](readings.sh) (`env build-base build-mixed startup
hugepages ab3 tree aa ab`; `rows` not run: not adopted).

## Binaries

| Name | sha256 | What |
| --- | --- | --- |
| `base` | `64012768…7c5189` | `build_bin.sh base HEAD` (`0b00fb0`): equal to plan 2's `base` ([`builds/base.json`](builds/base.json)) |
| `borrow` | `cdede11d…fdd6f1` | plan 2's binary, reused (3(c) only) |
| `mixed` | `a7844942…591c447e` | the worktree with the change ([`builds/mixed.json`](builds/mixed.json)); `build_bin.sh mixed-patch HEAD mixed.patch` gives the same digest ([`builds/mixed-patch.json`](builds/mixed-patch.json)) |

[`mixed.patch`](mixed.patch) is the product change (plan 2's
`borrow.patch` plus `Weights`, `Guide::wall_tick`, the `features.rs`
split and the tests). Not adopted; the worktree was restored to HEAD.

## Results

| Reading | Value | File |
| --- | --- | --- |
| Start-up, `--threads 1 --memory 192`, 20 interleaved, `e026` (gate 4a) | median wall `base` 11.82 ms, `base2` 12.36, `mixed` **4.61** (−7.21 ms); A/A **+0.53 ms** (bar 0.3); faults 2755 / 3197 / 711; `base`'s spread 1.16 (one slow run) | [`startup/threads1.json`](startup/threads1.json) |
| Same, `4445` (60 ms) | 59.13 / 59.52 / **54.26** ms (−4.87); `ms` 48 / 48 / 50 | same |
| Start-up, defaults (8 threads), diagnostic | `e026` 10.51 / 10.62 / 5.00 ms; `4445` 23.68 / 25.50 / 18.62 | [`startup/defaults.json`](startup/defaults.json) |
| Huge pages at 1 s on `dfc0`, 3 runs a side (gate 4b) | `AnonHugePages` median `base` 264,192 kB, `mixed` 264,192 kB (one `mixed` run 268,288); nodes equal | [`mechanism/hugepages.json`](mechanism/hugepages.json) |
| Copy mid-search, 10 interleaved (gate 4c) | `mixed`/`base`: `4610` 1.0013, `3f93` 1.0190, **`dfc0` 0.9955**; `mixed`/`borrow` on `dfc0` **0.9895**; `borrow`/`base` `dfc0` 1.0061 | [`mechanism/ab3.json`](mechanism/ab3.json) |
| Tree (gate 3) | `tree-v1` 48/48 on `mixed`; `--repeat` on the 3 guard cells identical on both binaries and equal between them | [`identity/`](identity/) |
| Wall A/A, `base` vs `base`, strong 20, 10 repeats (gate 5) | **1.0000** on 19 claimed, `e026` unstable (`base` spread 0.41); short **1.0028** (6), mid 1.0001 (2), long **0.9982** (11); over all 20 medians 0.9933 | [`aa/`](aa/README.md) |
| Wall A/B, `base` vs `mixed`, same shape (gate 6) | **0.9666** on 18 claimed; `ae87` and `e026` unstable (`base` spread 0.20, 0.25); short 0.8692 (5), mid 1.0135 (2), long **1.0057** (11); counters equal on all 20; over all 20 medians **0.9028**, the 7 cells under 0.2 s 0.7373 | [`ab/`](ab/README.md) |
| `.pvr` bytes | 18/18 claimed in both equal; `ae87` and `e026` re-run once on each binary: equal (and `ae87` equal to the A/A claim) | [`pvr-unclaimed.json`](pvr-unclaimed.json) |
| Claims | A/A 19/19, A/B 18/18 accepted by `470MI check` and `provari check` | `aa/claims.json`, `ab/claims.json` |

Short-cell deltas in the A/B (median wall, `mixed` − `base`): `e026`
−6.8 ms, `ae87` −6.6, `9a85` −6.9, `1eb8` −5.9, `4445` −4.6, `c580` −2.7,
`4610` +3.3 (128 ms, past the copy). Long cells 0.9973–1.0172.

## Notes and blind spots

- [`pvr-bytes.json`](pvr-bytes.json) lists `ae87` as differing: it only
  means `mixed` wrote no claim proof there (unstable in the A/B); the
  re-run in `pvr-unclaimed.json` settles it.
- The row READMEs name provari as the reference: a driver header; with
  `--baseline-bin` the reference side is `base`.
- An unstable cell is decided on the reference side's spread (≥ 0.20,
  `run_bench.py`); with 10 repeats the 12–14 ms cells reach it on `base`
  alone (A/A: 1 cell, A/B: 2).
- `hugepages` is a one-off (no tool reads a live process's mappings).
- One host, warm page cache; no x86, no `hugetlb = 0` host, no
  multi-thread wall reading beyond the start-up arm.
