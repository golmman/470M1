# Plan 5 measurements — the `dfpn` tree and its seams

Same session, host container `924d2eb89d0a`,
`Linux-7.3.4-401.asahi.fc44.aarch64+16k-aarch64-with-glibc2.43`, `nproc` 4,
rustc 1.100.0, provari v0.5.0 `3cd1a4ec…7118842`. One process at a time.

| Binary | sha256 | Location |
| --- | --- | --- |
| base: `c22644f` release (`git archive` into `/tmp/470M1-base-plan5`) | `b9bf6551…a99d93177230` | `/tmp/470M1-plan5-row/base` |
| cand: plan 5 tree release | `9a0af48b…0693d97a` | `/tmp/470M1-plan5-row/cand` |

Both binaries were copied into the fresh directory `/tmp/470M1-plan5-row` on
one filesystem before the row; `binaries.sha256` records the copies. The base
binary is byte-identical to plan 4's recorded candidate (`b9bf6551…`), as the
same source builds the same release binary.

| Path | What |
| --- | --- |
| `measure.py` | the per-step instrument: three guard cells at the cap, `.pvr` bytes vs plan 4, one cachegrind `core` reading |
| `step1.json` … `step8.json` | the per-step record (base at step 1, then each step's delta, counters and proof bytes); `step7b.json`/`step8.json` are the final tree after comment-only edits |
| `diag.py` | gate-4 diagnostics: `core`/mate-in-1 `Ir` and the median of 20 startup walls |
| `cachegrind.json`, `startup.json` | final binary pair's `Ir` deltas and startup walls |
| `guard/` | gate-4 row on the final binary: `run_bench.py --mode row --set bench/sets/guard.json --side cand --baseline-bin /tmp/470M1-plan5-row/base --bin /tmp/470M1-plan5-row/cand --repeats 5 --seconds 10 --memory 192 --guide hand --candidate-guide hand --candidate-seed 0 --threads 1 --claim` |
| `guard-run1/`, `guard-run2/` | the same row before each comment-only header edit rebuilt the binary; kept for the record, both passes |
| `proofs/` | the three gate `.pvr` (final binary, 10 s / 192 MB), `claims.json` (both checkers) and `cmp.txt` (byte-identical to plan 4) |
| `test.txt`, `test-full.txt`, `doc.txt` | gate output; `make test`, `make test-full` (veto 9/9 accepted, control rejected) and `make doc` passed |
| `scope.txt`, `binaries.sha256` | identity and scope |

## Gate 2 — counters and determinism

Every completed search in every step and all three rows has the plan 4 product:

| Cell | `mate` | `nodes` | `child_evals` | `expansions` |
| --- | ---: | ---: | ---: | ---: |
| `core` | 14 | 350,430 | 3,896,430 | 191,557 |
| `1eb80b92f92c` | 18 | 68,692 | 904,368 | 53,237 |
| `db6a741c723f` | 20 | 3,553,009 | 44,828,946 | 2,487,550 |

`step*.json` has `counters_match_step1: true` and `proofs_match_plan4: true`
for steps 2–8; `guard/summary.json` has `counters_identical: true` for all
three cells.

## Per-step `Ir` (cachegrind, `core`, no `--seconds`)

| Step | What landed | `Ir` | Δ vs step 1 |
| --- | --- | ---: | ---: |
| 1 | baseline `c22644f` | 5,997,024,154 | — |
| 2 | `dfpn/mod.rs` + `dfpn/tests.rs` | 5,997,024,233 | +0.000001% |
| 3 | `numbers.rs` | 5,997,024,195 | +0.000001% |
| 4 | `guide.rs` + `Dfpn<G, O>` | 6,007,104,527 | **+0.1681%** |
| 5 | `budget.rs` | 6,007,178,876 | +0.1693% |
| 6 | `ProofSource` | 6,007,178,572 | +0.1693% |
| 7 | the rest of the tree | 6,007,178,651 | **+0.1693%** |
| 7b/8 | final tree, comment-only edits | 6,007,178,864 / 6,007,178,764 | +0.1693% |

The split, `Budget` and `ProofSource` are `Ir`-neutral; the only mover is the
guide seam's generic `step`, and it stays far inside the +0.5% gate. No
`#[inline]` hint was added. Same-binary runs differ by ~100 instructions in
6e9 (≈ 2e-8), the instrument's run-to-run jitter.

## Gate 4 — guard row and diagnostics

Final binary, 5 interleaved repeats:

| Cell | base [s] | cand [s] | Factor | base spread |
| --- | ---: | ---: | ---: | ---: |
| `1eb80b92f92c` | 0.1350 | 0.1353 | 1.0022 | 16.7% |
| `core` | 0.5072 | 0.4978 | 0.9815 | 5.0% |
| `db6a741c723f` | 5.1505 | 5.1839 | 1.0065 | 0.7% |
| **Geomean** | | | **0.9967** | |

Coverage 3/3 and every claim accepted by both checkers. `1eb80b92f92c` is the
~0.1 s instrument: this row's base spread (16.7%) stayed under the 20% rule,
the two earlier rows' (20.8%, 21.1%) did not, so they booked no factor for it
and read 1.0041 and 1.0059. All three rows pass (`<= 1.01`); the final-binary
row is the gate row.

Diagnostics (final pair): `core` `Ir` **+0.1693%**, mate-in-1 `Ir`
+0.00025%; startup is the median of 20 interleaved mate-in-1 walls, base
14.440 ms and cand 13.790 ms (ratio 0.955), with per-side spreads 75% and
52% — a ~13 ms process, so the ratio is noise (earlier pairs read 1.075 and
0.836).
