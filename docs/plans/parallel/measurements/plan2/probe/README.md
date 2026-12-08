# `parallel` plan2 probe — the `18985` tail is the search's, not the threads'

Plan session, 2026-12-08, read-only probes (no row, no claim). Same host
class as plan1: aarch64 Apple VM, cgroup quota 4, `nproc` 4, no PMU.
Binary: the working tree at `e74eb33`, `cargo build --release --features
bundled-data` into `/tmp/470M1-probe/target` (not `build_bin.sh`); sha256
`8b3e6158…aeca28`, the same digest as plan1's `final`. provari: `make
oracle` (`v0.5.0`, `b87d179`), `--guide model --threads 1`, **no
tablebases** (none fetched). Cap 10 s, 192 MB, one process at a time; one
thread under `taskset -c 1`, threads under `taskset -c 0-3`.

| File | What |
| --- | --- |
| [`18985-470mi.jsonl`](18985-470mi.jsonl) | `18985b7b1ff9`: 20 runs at 4 threads, 10 at 2, seeds 0–9 at 1; one 60 s seed-3 run |
| [`18985-provari.jsonl`](18985-provari.jsonl) | the same cell, provari, seeds 0–9, one thread |
| [`seed-census.jsonl`](seed-census.jsonl) | all 29 `best-v1` cells (strong + held-out), seeds 1–4, one thread |

## Findings

- **Three node modes.** Every `18985` run, at any thread count, ends near
  1.0–1.6M nodes (fast), near 7M (slow) or at 20M+ (no win in 10 s at 4
  threads, 7M at one). At 4 threads: 16 fast, 2 at 2.7 s, 2 at 8.3–8.7 s,
  0 failed; at 2: 1 of 10 failed.
- **One thread has it too.** Seeds 3, 5 and 9 find no win in 10 s (3 of
  10); seed 0, the default, takes 2.0 s. Seed 3 proves at 59.9 s (40M nodes,
  mate 25) with the same first move as seed 0 (`Bg5`); the shown lines part at
  Black's third move (`Bxe6` against `Ne4`). A seed moves the guide's step by at most 1%.
- **provari too.** One thread, seeds 0–9: 5 fast (1.6–1.9 s), seeds 4, 7,
  8 at 8.4–10.05 s, seeds 5 and 9 no win (both stop at 7,570,432 nodes).
- **Only `18985`.** Seeds 1–4 move the other cells' walls by up to ±30%
  (geomean 1.02 of seed 0 over 82 proved runs); all 9 other failures are on
  `3004`, `9c65`, `ca6a`, `d5fc`, which sit at the cap at seed 0 too.
- `--proofs` is trajectory-neutral here (1,295,847 nodes with and without);
  `--seconds 70` moves the tree (1,295,851) through the automatic memo
  (1 MB -> 0, `PD20`), as designed.
