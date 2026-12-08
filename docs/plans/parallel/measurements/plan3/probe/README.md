# `parallel` plan3 probe — the 8-core host

Plan session, 2026-12-08, read-only probes (no row, no claim). Binary:
`cargo build --release` of `2bdcb80` (the plan 2 tree), not a booked build.

| Fact | Value |
| --- | --- |
| Host | aarch64 Apple VM, 8 CPUs online, cgroup `cpu.max` 800000/100000 (quota 8), `nproc` 8 (4 under `taskset -c 0-3`), 15 GB RAM, no governor file |
| PMU | `perf stat -e instructions:u`: not supported |
| `/tmp` | tmpfs, 7.8 GB, RAM-backed; `/` overlay 46 GB free |
| Oracle, tablebases | absent (`/tmp/470M1-oracle` missing) |
| Memory split at 192 MB, 10 s | `split(192, 15·N)`: (128, 64) at `N <= 4`, **(72, 120) at `N = 8`**; the automatic memo is 1 MB at 4 threads, **0 at 8** (`--json` `memo_mb`) |
| `core`, `ms` x 3 | 1 thread 463–472; `--threads 4` 144–148; defaults (8) 83–103; mate 15 at one thread, 13 threaded |
| `18985b7b1ff9`, `ms` x 5 | `--threads 4`: 520, 546, 567, 3043, no win (10001); defaults (8): 304, 310, 314, 350, no win (10001) |

Unpinned, one process at a time, no reference side: indications only.
