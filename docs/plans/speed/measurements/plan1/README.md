# `speed` plan1 evidence — the profile-guided build

2026-12-09 (UTC). Build, tool and identity readings until 19:03 on host
`0a94a44e9403` ([`env-0a94a44e9403.json`](env-0a94a44e9403.json)).
After a container reset, all timed readings ran 19:14–21:12 on
`930c8996c999` ([`env.json`](env.json)): same kernel, 8 CPUs, cgroup
quota 8, 4 KB pages, THP `madvise`. Cap 10 s, 192 MB, seed 0, one process
at a time. One-thread rows pin the driver and both sides with
`taskset -c 1` and pass `--candidate-threads 1`; default rows run unpinned
(8 threads). Every command is in [`readings.sh`](readings.sh) (`env close
pgo tool identity aa ab pvr-bytes pvr-unclaimed guard threaded gates
release rows gates6`); run logs are in `logs/`, kept locally only because
`*.log` is git-ignored. `make test-full` was green in the new container.

Binaries ([`builds/`](builds/)): `close` = `build_bin.sh close c6bb790`,
`a7844942…591c447e` (`solo`'s shipped program); `pgo` = the worktree with
`PGO_USE=pgo/aarch64.profdata`, `657ec343…5085027fa020`, 0 mismatch
warnings. Profile `fe2816bd…`, 1,198,312 bytes, from 10 training runs
([`builds/train.json`](builds/train.json)). After the reset both rebuilt
byte-identical ([`builds/pgo-rebuild.json`](builds/pgo-rebuild.json)).

## Result

| Reading | Value | File |
| --- | --- | --- |
| Tool (gate 3) | exit 2 on `/usr/bin` `llvm-profdata` 22.1.8, a missing tool, both variables; 10 runs, 10 `.profraw`; stale build 6 mismatch warnings | [`tool/`](tool/) |
| Tree (gate 2) | `tree-v1` **48/48** on `pgo`; guard cells, hand and default guide: counters and `.pvr` bytes equal on `close` and `pgo` | [`identity/`](identity/) |
| A/A `close` vs `close`, short cells 5 repeats | long 1.0005, short **0.9725** (gate 4 miss), 1 unstable | [`aa-r5/`](aa-r5/) |
| A/A, all cells 20 repeats (gate 4) | long **1.0001**, short **1.0016** (3 cells), 4 unstable (the cells under 30 ms) | [`aa/`](aa/) |
| A/B `close` vs `pgo`, same shape (gate 5) | **0.9112**, 17 claimed; long 0.9066 (11), short 0.925 (3); counters and mates equal on all 20 | [`ab/`](ab/) |
| `.pvr` bytes | 16/16 equal on cells claimed in both; the other 4 equal on one run of each program, both checkers accept | [`pvr-bytes.json`](pvr-bytes.json), [`pvr-unclaimed.json`](pvr-unclaimed.json) |
| Hand guard pair, 20 repeats | **0.8528** (`core` 0.8602, `1eb8` 0.8491, `db6a` 0.8492) | [`guard-pair/`](guard-pair/) |
| Threaded, defaults, `best-v1`, 5 repeats | **0.9652**, 15 claimed, 9 unstable; 0 unfound runs on either side | [`threaded/`](threaded/) |
| `make release` | binary identical to `pgo`, no plain-build notice, 0 warnings | [`tool/release.json`](tool/release.json) |
| `goal-v1` strong vs `m1t`, 3 repeats (headline) | **0.8866**, 20/20 vs 20/20; short 0.7027 (7), mid 0.8007 (2), long **1.0472** (11) = nodes 1.0804 × time per node **0.9722** | [`goal-strong/`](goal-strong/), [`decompose.json`](decompose.json) |
| `goal-v1` held-out | **0.8400**, 5/5 | [`goal-held-out/`](goal-held-out/) |
| Guard, `--guide hand` | **0.8024** (`core` 0.8616, `easy-win` 0.8545, `deep-win` 0.7018) | [`guard/`](guard/) |
| `best-v1` strong vs `m1t`, defaults, 5 repeats (goal score) | **0.2065**, 24/24, no unstable cell; without `18985` 0.2090 (its factor 0.1559) | [`best-strong/`](best-strong/) |
| Gates | 1–5 [`gates.json`](gates.json), 6 [`gates6.json`](gates6.json): all pass | |

## Notes

- provari's medians match `solo` plan 5's within 0.4% (`goal-v1`) and
  1.7% (`best-v1`) on the same cells, so the new container times like
  the old one. Our one-thread side is 0.902 of plan 5's.
- `18985` ran 0.24–0.32 s in all five default runs. Plan 5 caught its
  threaded tail in three of five. On the other 23 cells our default side
  is 0.932 of plan 5's.
- The first `pvr-bytes` reading (in `logs/step4.log`) listed `1eb8` as
  differing because it had no A/A claim file. The fixed reading is in
  `logs/regate.log`.
- One aarch64 host, warm page cache; no x86.
