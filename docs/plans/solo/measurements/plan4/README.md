# `solo` plan4 evidence — the mixed version re-read, repeats per band

One session, 2026-12-09 (UTC), 14:08–15:18, host `0a94a44e9403` (plans
1–3's 8-core aarch64 VM; 4 KB pages, THP `madvise`; [`env.json`](env.json)).
Cap 10 s, 192 MB, seed 0; timed processes under `taskset -c 1` except the
stress run (defaults, unpinned), one process at a time. Every command is in
[`readings.sh`](readings.sh) (`env build-base build-mixed aa ab
pvr-unclaimed gates build-final stress rows`). Repeats (design 2): 5 on
`1eb8 4445 4610 9a85 ae87 c580 e026`, 20 on the other 13, through the new
`run_bench.py --cell-repeats`.

## Binaries

| Name | sha256 | What |
| --- | --- | --- |
| `base` | `64012768…7c5189` | `build_bin.sh base HEAD` (`bc17c48`), as booked ([`builds/base.json`](builds/base.json)) |
| `mixed` | `a7844942…591c447e` | `build_bin.sh mixed-patch HEAD plan3/mixed.patch`, as booked ([`builds/mixed-patch.json`](builds/mixed-patch.json)) |
| `final` | `a7844942…591c447e` | the worktree with `mixed.patch` applied, equal to `mixed` ([`builds/final.json`](builds/final.json)) |

## Results

| Reading | Value | File |
| --- | --- | --- |
| Wall A/A, `base` vs `base`, strong 20 (gate 5) | **0.9951** on 19 claimed, `e026` unstable (`base` spread 0.35 at 5 runs); short **0.9864** (6), mid 1.0007 (2), long **0.9989** (11); all 20 medians 0.9852 | [`aa/`](aa/README.md) |
| Wall A/B, `base` vs `mixed`, same shape (gate 6) | **0.9297** on 18 claimed; `69b3` and `e026` unstable (`base` spread 0.56: one run 0.70 s against a 0.45 s median; 0.23); short 0.7994 (6), mid 1.0174 (1), long **1.0013** (11, cells 0.9912–1.0055); counters and mate equal on 20/20; all 20 medians **0.8975**, the 7 short 0.7296 | [`ab/`](ab/README.md) |
| Gates read from both rows | gate 5 pass; gate 6 fail on 18/20 and the unstable clause only | [`gates.json`](gates.json) |
| `.pvr` bytes | 18/18 claimed in both equal; `69b3` and `e026` re-run once on each binary: equal (and `69b3` equal to its A/A claim), all 4 accepted by both checkers | [`pvr-bytes.json`](pvr-bytes.json), [`pvr-unclaimed.json`](pvr-unclaimed.json) |
| Threaded claims, `final`, defaults (8 threads), `4610 3f93 dfc0` × 5 | 15/15 found and accepted by both checkers; no stall, tail, overrun or panic; max wall 0.58 s (`dfc0`, past the 100 ms copy) | [`stress.json`](stress.json) |
| `goal-v1` strong, `final` vs provari `m1t`, 3 repeats | **0.9791**, 20/20 vs 20/20; short 0.7771 (7), mid 0.8671 (2), long 1.1594 (11); our side's mates, nodes and `child_evals` equal parallel plan 3's on every cell | [`goal-strong/`](goal-strong/README.md), [`decompose.json`](decompose.json) |
| `goal-v1` held-out | **0.9424**, 5/5 vs 5/5 | [`goal-held-out/`](goal-held-out/README.md) |
| Guard, `--guide hand` | **0.9417**, 3/3 (`core` 1.0057, `1eb8` 1.0039, `db6a` 0.8272) | [`guard/`](guard/README.md) |
| Claims | A/A 19/19, A/B 18/18, rows 28/28 ours and 28/28 provari's, by both checkers (provari's by `provari check`) | `*/claims.json` |

A/B short-cell deltas (median wall, `mixed` − `base`): `e026` −7.4 ms,
`ae87` −7.2, `1eb8` −6.0, `9a85` −6.0, `4445` −4.4, `c580` −3.1, `4610`
+3.0; past the copy `3f93` +4.1, `69b3` +5.4.

## Notes and blind spots

- `pvr-bytes.json` lists `69b3` as differing: `mixed` wrote no A/B claim
  proof there (unstable); `pvr-unclaimed.json` settles it.
- Against parallel plan 3's row, on the same 12 cells of 0.5 s or more,
  both programs ran ~4.5% faster this session (provari 0.955, ours 0.953):
  host drift, which a same-session ratio cancels (1.1396 → 1.1369).
- The unstable flag is the reference side's (max − min) / median; one slow
  run trips it, so more repeats raise the odds on any cell.
- One host, warm page cache; no x86, no `hugetlb = 0` host; the
  multi-thread score was not re-read (closure, done item 5).
