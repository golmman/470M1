# Plan 7 measurements — the checker crate and the workspace

Same session, host container `924d2eb89d0a`,
`Linux-7.3.4-401.asahi.fc44.aarch64+16k-aarch64-with-glibc2.43`, `nproc` 4,
rustc 1.100.0, provari v0.5.0 `3cd1a4ec…7118842`. One process at a time.

| Binary | sha256 | Location |
| --- | --- | --- |
| base: `f23c789` release (`git archive` into `/tmp/470M1-base-plan7`) | `adc90c86…932a9ac3` | `/tmp/470M1-plan7-row/base`, `/tmp/470M1-plan7-row2/base` |
| cand: plan 7 tree release | `7f990f40…80454d24` | `/tmp/470M1-plan7-row/cand`, `/tmp/470M1-plan7-row2/cand` |

`binaries.sha256` records the final pair. In `guard-run1/` and `guard/` the
driver's "Reference" column is the step-1 base binary (`--baseline-bin`), not
provari; this is the candidate/old regression gate. The step binaries 3–6 were
`00d1aa39…`, `25102f15…`, `56645238…` and `7f990f40…`; docs and test edits
after step 6 left the release binary at `7f990f40…`.

| Path | What |
| --- | --- |
| `measure.py` | the per-step instrument: three guard cells at the cap, `.pvr` bytes vs plan 6, one cachegrind `core` reading |
| `step1.json` … `step6.json` | the per-step record (base at step 1, then each step's delta, counters and proof bytes) |
| `diag.py` | gate-4 diagnostics: `core`/mate-in-1 `Ir` and the median of 20 startup walls |
| `cachegrind.json`, `startup.json` | final binary pair's `Ir` deltas and startup walls |
| `guard-run1/` | the first gate-4 row (geomean 1.0261, missed `<= 1.01`) |
| `guard/` | the one same-session rerun (geomean **0.9461**, gate held) |
| `proofs/` | the three gate-1 `.pvr` (final binary, 10 s / 192 MB), `claims.json` (both checkers) and `cmp.txt` (byte-identical to plan 6) |
| `test.txt`, `test-full.txt`, `doc.txt` | gate output; `make test`, `make test-full` (veto 9/9 accepted, control rejected) and `make doc` passed |
| `scope.txt`, `binaries.sha256` | identity and scope |

## Gate 2 — counters and determinism

Every completed search in every step and both guard rows has the plan 6
product:

| Cell | `mate` | `nodes` | `child_evals` | `expansions` |
| --- | ---: | ---: | ---: | ---: |
| `core` | 14 | 350,430 | 3,896,430 | 191,557 |
| `1eb80b92f92c` | 18 | 68,692 | 904,368 | 53,237 |
| `db6a741c723f` | 20 | 3,553,009 | 44,828,946 | 2,487,550 |

`step*.json` has `counters_match_step1: true` and `proofs_match_plan6: true`
for steps 2–6; both `guard*/summary.json` have `counters_identical: true` for
all three cells.

## Per-step `Ir` (cachegrind, `core`, no `--seconds`)

| Step | What landed | `Ir` | Δ vs step 1 |
| --- | --- | ---: | ---: |
| 1 | baseline `f23c789` | 6,007,176,239 | — |
| 2 | workspace, app at root, prover moved | 6,007,179,020 | +0.0000463% |
| 3 | checker crate, whole file + fixtures | 6,007,180,262 | +0.0000670% |
| 4 | `error`, `limits`, `run` | 6,007,180,295 | +0.0000675% |
| 5 | `rules`, `compact`, `jsonl`, `checker` | 6,007,180,434 | +0.0000698% |
| 6 | `walk/mod` + `walk/prove` | 6,007,180,383 | **+0.0000690%** |

The moves are `Ir`-neutral: every step is within ~4,000 instructions in 6e9
(≈ 7e-7), the same order as the instrument's jitter; the final tree reads
**+0.0000690%** against the gate `<= +0.5%`. No `#[inline]` hint was added.

## Gate 4 — guard row and diagnostics

Final pair, 5 interleaved repeats. The first row (fresh `/tmp/470M1-plan7-row`)
missed; the plan allows one same-session rerun (fresh `/tmp/470M1-plan7-row2`).

| Run | Cell | base [s] | cand [s] | Factor | base spread | cand spread |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| 1 | `1eb80b92f92c` | 0.1282 | 0.1360 | 1.0608 | 18.0% | 16.1% |
| 1 | `core` | 0.5049 | 0.5159 | 1.0218 | 4.8% | 4.7% |
| 1 | `db6a741c723f` | 5.1895 | 5.1716 | 0.9966 | 1.0% | 0.8% |
| 1 | **Geomean** | | | **1.0261** | | |
| 2 | `1eb80b92f92c` | 0.1327 | 0.1156 | 0.8711 | 18.0% | 20.5% |
| 2 | `core` | 0.5165 | 0.5012 | 0.9704 | 5.3% | 5.0% |
| 2 | `db6a741c723f` | 5.1691 | 5.1786 | 1.0018 | 0.4% | 0.8% |
| 2 | **Geomean** | | | **0.9461** | | |

Coverage 3/3 in both; every claim accepted by both checkers. The ~0.13 s cell
is the recurring instrument limit (18–21% spreads); its factor flipped from
1.0608 to 0.8711 between runs, so no lever is claimed. The row is a
refactor-regression gate, not a product row.

Diagnostics (final pair): `core` `Ir` **+0.0000384%**, mate-in-1 `Ir`
+0.0168%; startup is the median of 20 interleaved mate-in-1 walls, base
11.275 ms and cand 11.445 ms (ratio 1.015), with wide per-side spreads — a
~11 ms process, so the ratio is noise.
