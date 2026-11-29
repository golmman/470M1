# Plan 6 measurements — the `moves` and `format` trees

Same session, host container `924d2eb89d0a`,
`Linux-7.3.4-401.asahi.fc44.aarch64+16k-aarch64-with-glibc2.43`, `nproc` 4,
rustc 1.100.0, provari v0.5.0 `3cd1a4ec…7118842`. One process at a time.

| Binary | sha256 | Location |
| --- | --- | --- |
| base: `5a7507b` release (`git archive` into `/tmp/470M1-base-plan6`) | `9a0af48b…0693d97a` | `/tmp/470M1-plan6-row/base` |
| cand: plan 6 tree release | `204a2d02…061526950` | `/tmp/470M1-plan6-row/cand` |

Both binaries were copied into the fresh directory `/tmp/470M1-plan6-row` on
one filesystem before the row; `binaries.sha256` records the copies. The base
binary is byte-identical to plan 5's candidate (`9a0af48b…`), as the same
source builds the same release binary.

| Path | What |
| --- | --- |
| `measure.py` | the per-step instrument: three guard cells at the cap, `.pvr` bytes vs plan 5, one cachegrind `core` reading |
| `step1.json` … `step7.json` | the per-step record (base at step 1, then each step's delta, counters and proof bytes) |
| `diag.py` | gate-4 diagnostics: `core`/mate-in-1 `Ir` and the median of 20 startup walls |
| `cachegrind.json`, `startup.json` | final binary pair's `Ir` deltas and startup walls |
| `guard/` | gate-4 row on the final binary: `run_bench.py --mode row --set bench/sets/guard.json --side cand --baseline-bin /tmp/470M1-plan6-row/base --bin /tmp/470M1-plan6-row/cand --repeats 5 --seconds 10 --memory 192 --guide hand --candidate-guide hand --candidate-seed 0 --threads 1 --claim` |
| `proofs/` | the three gate `.pvr` (final binary, 10 s / 192 MB), `claims.json` (both checkers) and `cmp.txt` (byte-identical to plan 5) |
| `test.txt`, `test-full.txt`, `doc.txt` | gate output; `make test`, `make test-full` (veto 9/9 accepted, control rejected) and `make doc` passed |
| `scope.txt`, `binaries.sha256` | identity and scope |

## Gate 2 — counters and determinism

Every completed search in every step and all three rows has the plan 5 product:

| Cell | `mate` | `nodes` | `child_evals` | `expansions` |
| --- | ---: | ---: | ---: | ---: |
| `core` | 14 | 350,430 | 3,896,430 | 191,557 |
| `1eb80b92f92c` | 18 | 68,692 | 904,368 | 53,237 |
| `db6a741c723f` | 20 | 3,553,009 | 44,828,946 | 2,487,550 |

`step*.json` has `counters_match_step1: true` and `proofs_match_plan5: true`
for steps 2–7; `guard/summary.json` has `counters_identical: true` for all
three cells.

## Per-step `Ir` (cachegrind, `core`, no `--seconds`)

| Step | What landed | `Ir` | Δ vs step 1 |
| --- | --- | ---: | ---: |
| 1 | baseline `5a7507b` | 6,007,178,340 | — |
| 2 | `moves/mod.rs` + `moves/tests.rs` | 6,007,180,261 | +0.0000320% |
| 3 | `moves/map.rs`, `explosion.rs`, `material.rs` | 6,007,180,104 | +0.0000294% |
| 4 | `moves/rules.rs`, `check.rs`, `exposure.rs`, `threat.rs` | 6,007,180,248 | +0.0000318% |
| 5 | `format/mod.rs` + `format/tests.rs` | 6,007,180,271 | +0.0000321% |
| 6 | `format/error.rs`, `source.rs`, `order.rs`, `walk.rs` | 6,007,180,178 | +0.0000306% |
| 7 | `format/encode.rs`, `decode.rs`, `jsonl.rs` | 6,007,178,098 | **−0.0000040%** |

The six steps move the count by at most ~2,000 instructions in 6e9 (≈ 3e-7),
the same order as the instrument's run-to-run jitter; the final tree is
`−0.0000040%`. No `#[inline]` hint was added. Same-binary runs differ by ~100
instructions in 6e9 (≈ 2e-8).

## Gate 4 — guard row and diagnostics

Final binary, 5 interleaved repeats:

| Cell | base [s] | cand [s] | Factor | base spread |
| --- | ---: | ---: | ---: | ---: |
| `1eb80b92f92c` | 0.1351 | 0.1337 | 0.9896 | 16.1% |
| `core` | 0.5022 | 0.5225 | 1.0404 | 4.1% |
| `db6a741c723f` | 5.2084 | 5.1988 | 0.9982 | 0.9% |
| **Geomean** | | | **1.0092** | |

Coverage 3/3 and every claim accepted by both checkers. The `core` factor is
the row's noisy cell even though its `Ir` is neutral: its candidate spread was
8.9% against the base's 4.1%. `1eb80b92f92c` is the ~0.1 s instrument (16.1%
base spread). The row passes `<= 1.01`; no rerun was needed.

Diagnostics (final pair): `core` `Ir` **−0.000039%**, mate-in-1 `Ir`
−0.0163%; startup is the median of 20 interleaved mate-in-1 walls, base
11.645 ms and cand 14.090 ms (ratio 1.210), with per-side spreads 91% and
57% — a ~13 ms process, so the ratio is noise.
