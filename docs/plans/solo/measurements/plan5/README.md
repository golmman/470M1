# `solo` plan5 evidence — closure readings

One session, 2026-12-09 (UTC), 15:36–16:00, host `0a94a44e9403` (plans
1–4's 8-core aarch64 VM; 4 KB pages, THP `madvise`, 15 GB;
[`env.json`](env.json)). Cap 10 s, 192 MB, seed 0; one process at a time.
One-thread rows run the driver and both sides under `taskset -c 1` with
`--candidate-threads 1`; default rows run unpinned (8 threads). Every
command is in [`readings.sh`](readings.sh) (`build-close env identity rows
best equal8 stress tail18985 gates`). `make test-full` was green before the
readings (45 s; veto: fixtures accepted, the control rejected).

Binary: `close` = `scripts/build_bin.sh close HEAD` at `c6bb790`, sha256
`a7844942…591c447e`, **plan 4's `final`** ([`builds/close.json`](builds/close.json)).

## Result

| Reading | Value | File |
| --- | --- | --- |
| Tree (done item 4) | `tree-v1` **48/48**; `--repeat` on the 3 guard cells identical counters and `.pvr` bytes | [`identity/`](identity/) |
| `goal-v1` strong vs `m1t`, 3 repeats (done item 1) | **0.9860**, 20/20 vs 20/20; short 0.7881 (7), mid 0.8886 (2), long **1.1588** (11): node ratio **1.0804**, time per node **1.0752**; our mates, nodes and `child_evals` equal plan 4's on all 20 | [`goal-strong/`](goal-strong/README.md), [`decompose.json`](decompose.json) |
| `goal-v1` held-out (done item 2) | **0.9407**, 5/5 vs 5/5 | [`goal-held-out/`](goal-held-out/README.md) |
| Guard, `--guide hand` (done item 3) | **0.9439**, 3/3 (`core` 1.018, `1eb8` 1.0026, `db6a` 0.8239) | [`guard/`](guard/README.md) |
| `best-v1` strong vs `m1t`, defaults, 5 repeats (done item 5) | **0.2448**, 24/24 claimed (both sides 24/24 in 5 of 5 runs), no unstable cell; short 0.330, long 0.2173 | [`best-strong/`](best-strong/README.md) |
| `best-v1` held-out | **0.2420**, 5/5, delta −0.0028 | [`best-held-out/`](best-held-out/README.md) |
| Equal threads, `m8t` vs `d8`, CPUs 0-7, 5 repeats | **0.7186** over the 18 cells where `m8t` is stable and both found 5/5; 0.7525 over all 24 | [`equal-threads-8.json`](equal-threads-8.json) |
| Stress, defaults, `best-v1` 29 cells × 3 | 87/87 found and accepted by both checkers; no stall, veto, overrun, panic or non-zero exit; max wall 2.96 s | [`stress-best.json`](stress-best.json) |
| `18985` tail, defaults, 15 + 15 runs per binary, alternating (diagnostic) | `close`: 30/30 found, median 0.414 s, 4 over 1 s, max 4.09 s; `base` (`64012768…`): 29/30, median 0.396 s, 3 over 1 s, **1 stall** | [`tail18985/`](tail18985/) |
| Gates 1–5 | all pass | [`gates.json`](gates.json) |

Claims: 57 ours and 57 provari's over the five rows, each accepted by both
checkers (ours by `470MI check` and `provari check`). Effective
`config.threads`: 1 in every one-thread run, 8 in every default, `d8` and
stress run.

## Notes

- **The goal score's 0.2448 is one cell.** `18985` ran 0.30, 2.46, 2.76,
  2.18 and 0.34 s (factor 1.225, parallel plan 3 0.1836). Without it the 23
  cells read 0.2282 (plan 3's 23: 0.2479). The diagnostic puts the tail
  on both programs at about the same rate, so the table copy did not cause
  it. This is the search's own `18985` tail (`PD24`), outside `solo`.
- **Short cells under defaults moved as start-up predicts.** `e026` 9.8 →
  4.7 ms, `ae87` 10.7 → 5.5 ms against parallel plan 3's row; hence the
  equal-threads reading, 0.8667 → 0.7186.
- Against plan 4 on the same 12 cells of 0.5 s or more, both programs ran
  ~1.8% slower this session; the ratio held (1.1369 → 1.1375).
- `9c65`'s reference runs end at 9.95–10.36 s, found. Every run stayed
  within cap + 1 s.
- One host, warm page cache; no x86, no `hugetlb = 0` host.
