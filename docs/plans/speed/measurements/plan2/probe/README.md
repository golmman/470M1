# Plan 2 probe: is the tile width the `change_rows` gap?

Plan session, 2026-12-12, host `0aa5dec9aa8f` ([`../env.json`](../env.json)):
aarch64 Apple M1, 8 CPUs, cgroup quota 8, 8 GiB, 16 KB pages, rustc
1.100.1. Single thread, `--seconds 10 --memory 192`, `taskset -c 4`
(Firestorm), one process at a time. Six long `goal-v1` strong cells, five
interleaved repeats. Scratch builds only; no product change, no row.

| Side | Binary | What |
| --- | --- | --- |
| `base` | `f803b6aa…c2d8a2` | HEAD, the committed profile, 8 registers of 8 lanes |
| `reg16` | `e44e7d42…1b4e94` | the same, 16 registers of 8 lanes ([`reg16.patch`](reg16.patch)) |
| `widen` | `f803b6aa…c2d8a2` | widening add/sub ([`widen.patch`](widen.patch)); byte-identical to `base` |

Both scratch builds used `PGO_USE=pgo/aarch64.profdata`; `build.json` records
0 profile-mismatch warnings ([`builds/`](builds/)).

## Results

| Cell | `base` wall (s) | `reg16` wall (s) | Ratio |
| --- | ---: | ---: | ---: |
| `1051b3d28a27` | 6.071 | 6.076 | 1.0008 |
| `c2bf494a61e0` | 7.912 | 7.884 | 0.9965 |
| `b9a7ed7eb368` | 4.097 | 4.076 | 0.9947 |
| `1afa6ba696a7` | 4.735 | 4.715 | 0.9956 |
| `8ac94bdaadd9` | 7.327 | 7.302 | 0.9966 |
| `dfc0cc9f9cf8` | 2.947 | 2.939 | 0.9970 |
| **geomean** | | | **0.9969** |

Counters identical on all six cells ([`ab-reg16.json`](ab-reg16.json)).

## Findings

1. **The tile width is worth 0.3%, not the 50% gap.** `change_rows` reads
   0.140 us/node against provari's 0.093, but going from 8 to 16 registers
   moves the long band by 0.3%. The copy of 512 values dominates: 8 tiles
   of 8 load/store pairs and 4 tiles of 16 are the same number of memory
   operations, so only the loop and row-pointer overhead halves.
2. **The widening reformulation is already there.** `vmovl_s8` + `vaddq_s16`
   is compiled to `vaddw_s8`/`vsubw_s8`: the widening patch produced a
   byte-identical binary. There is nothing to win by writing it by hand.
3. **Provari's kernel is the same macro at `8, 16`.** Read at the pinned
   commit (`src/nnue/sfnnv20.rs:1130`): same body, 16 registers, no
   runtime feature check on aarch64. Our 8 registers was the only
   deviation, and finding 1 sizes it.

So the remaining `change_rows` gap is not the kernel's tile width. Either
the call structure differs (calls per node, rows per call, inlining) or the
probe's 0.140 attribution is not comparable. That is plan 2's first
question.

## Host pin

`identity.py --expect bench/golden/tree-v2.json` at `--cpu 1` reads
**37/48 with 11 censored** ([`identity-cpu1.json`](identity-cpu1.json)) and
at `--cpu 4` **48/48** ([`identity-cpu4.json`](identity-cpu4.json)), the
same binary both times. CPU 0–3 are Icestorm here, 4–7 Firestorm, so the
documented `taskset -c 1` ruler lands on an efficiency core on this host.
The tree is unchanged; the pin is host-relative.

## Test harness

`make test` fails on this host: `test_bench.CellRepeatsTests.test_row_cell_repeats`
marks both cells unstable because the stub's wall is Python startup (12–28 ms
over three repeats, a 0.20+ spread). A stub that sleeps 0.2 s reads both
cells claimed. The fix belongs to plan 2's preflight; no product code is
involved.

## Blind spots

One host, one CPU family, five repeats, six long cells; the short band and
the threaded score are not probed. `ab.py` is a diagnostic: the keep-rule
A/B stays `run_bench.py --baseline-bin` at 20 repeats. Wall only: no
instruction count (no PMU in this VM).
