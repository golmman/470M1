# Plan 2 measurements — interruptible runs and inspection

Execution session, 2026-12-17, host `311e67a64c50`: aarch64, 8 CPUs
(affinity `0-7`), 16 KiB pages, 8 GiB cgroup memory cap; rustc/cargo 1.100.1.
Release binary `bec60ba9…de76241` (`make release`, bundled data, PGO profile
`72a4722e…`, no profile warnings); baseline binary `065cf6d2…f9fb042` was
the pre-plan-2 release saved before rebuilding. Data `3d76258c…` /
`51be8f47…`; provari `v0.5.0` `19816d03…`; clean oracle. One process at a
time; no ledger row, score or milestone claim.

Two one-off drivers, because no existing tool sends signals, parses a live
progress series, or runs `db stats` while a search is running (PD22):

- [`driver.py`](driver.py) — runs the bounded `nf3-d6` cases at 192 MB,
  records the parsed progress series, an in-flight `db stats`, the final JSON,
  post-stop stats/verify and kill-recovery, then deletes every scratch
  database and proof. It books nothing and claims no win.
- [`regression.py`](regression.py) — compares the pre-plan-2 and plan-2
  release binaries on the three guard cells (`--guide hand --threads 1
  --seconds 10`) and the default model guide on `core`, checking counters
  and `.pvr` bytes.

[`env.json`](env.json) records the host, toolchain, digests and gate exits;
[`checks.json`](checks.json) aggregates the cases, regression, identity and
gates.

## Interruptible runs (`nf3-d6`, 192 MB, capped)

Both runs used `--progress-seconds` below 1 s so the series shows live
`evals`, `expansions` and database facts/entries/bytes; the final progress
line carries `stop interrupted`. No win was found, so no `.pvr` was written.
All scratch databases were removed after stats/verify.

| Run | Stop | Wall | Nodes | Child evals | Root at stop | Table / proofs | Final DB: facts / entries / bytes | Live stats before stop | Post verify |
| --- | --- | ---: | ---: | ---: | --- | --- | --- | --- | --- |
| SIGINT, defaults (8 threads) | interrupted, exit 0 | 2.209 s | 4,754,500 | 68,821,666 | 169,650 / 49,171 | 72% / 3% | 380,483 / 380,477 / 7,610,788 | 344,058 entries, 6,882,300 B, health ok | ok, ignored tail 0, entries/bytes match result |
| SIGTERM, `--threads 1` | interrupted, exit 0 | 1.580 s | 681,984 | 9,783,630 | 65,714 / 18,531 | 6% / 1% | 54,132 / 54,132 / 1,082,844 | 50,499 entries, 1,010,172 B, health ok | ok, ignored tail 0, entries/bytes match result |

Evidence: [`interrupt-sigint-defaults.json`](interrupt-sigint-defaults.json),
[`interrupt-sigterm-one-thread.json`](interrupt-sigterm-one-thread.json).
In both, `entries_added` is the writer's accepted records; `entries` is the
live fact count (a newer fact can dead-mark an older one).

## Kill recovery

A fresh-database `nf3-d6` run at `--threads 1` was killed with SIGKILL after
34,717 entries / 694,472 bytes were committed (exit signal 9). `db verify`
passed with all checks true and no ignored tail; the committed entries and
bytes were unchanged. A following 1 s run opened the same database, loaded
34,717 entries, added 5,811 facts (40,528 entries / 810,812 bytes) and
verified with ignored tail 0. No proof was written. Evidence:
[`kill-recovery.json`](kill-recovery.json).

## Regression and gates

- `regression.json`: baseline and candidate match on counters and `.pvr`
  bytes for all three guard cells and default model `core` (mates 14, 18, 21
  and 15).
- `identity-tree-v2.json`: 48/48 golden searches match at `--threads 1`,
  CPU 4; zero mismatches and zero censored.
- `make test`, `make test-full` (including slow, `unsafe-feature` and veto
  9 accepted / 1 control rejected), `make doc` and the licence gate pass;
  no raw transcripts or databases are committed.
