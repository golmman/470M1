# Plan 4 measurements — progress logging

Same session, host container `924d2eb89d0a`,
`Linux-7.3.4-401.asahi.fc44.aarch64+16k-aarch64-with-glibc2.43`, `nproc` 4,
rustc 1.100.0, provari v0.5.0 `3cd1a4ec…7118842`. One process at a time.

| Binary | sha256 | Location |
| --- | --- | --- |
| base: `fc5f130` release (`git archive` into `/tmp/470M1-base`) | `64bf0dee…8821c6e` | `/tmp/470M1-plan4-bin/base` |
| cand: plan 4 tree release | `b9bf6551…a99d93177230` | `/tmp/470M1-plan4-bin/cand` |

Both binaries were copied into the fresh directory `/tmp/470M1-plan4-bin` on
one filesystem before the row (plan 2's location finding), and the row used
those copies. `binaries.sha256` records them.

| Path | What |
| --- | --- |
| `guard/` | gate-4 row as pre-registered: `run_bench.py --mode row --set bench/sets/guard.json --side cand --baseline-bin /tmp/470M1-plan4-bin/base --bin /tmp/470M1-plan4-bin/cand --repeats 5 --seconds 10 --memory 192 --guide hand --candidate-guide hand --candidate-seed 0 --threads 1 --claim`; geomean **0.9950** (pass, `<= 1.01`) |
| `guard-run1/` | the first attempt, same command: 3/3 but geomean **1.0728** (miss), kept for the pre-registered one-rerun record. Host noise, not a code difference: `1eb80b92f92c` medians 0.1131/0.1328 shifted to 0.1208/0.1160 in the deciding rerun |
| `guard/cmp.txt` | the three claimed `.pvr` vs plan 3's `guard/proofs/candidate/`: byte-identical |
| `guard/claims.json` | ours and `provari check` accept all three; no controls here |
| `counters.json` | every completed search in both rows has the plan 3 product; no mismatch |
| `cachegrind.json` | `core` `Ir` Δ **+0.2808%** (`<= +0.5%` pass), same counters; mate-in-1 Δ +0.7379% (diagnostic); `core` at `-q` vs default −0.0435%, at `debug` +0.0005% |
| `deep_win.json` | 5 interleaved deep-win walls, `-q` vs default: medians 5.2345 / 5.1920 s, ratio 1.0082 (diagnostic) |
| `startup.json` | median of 20 interleaved mate-in-1 walls: base 11.645 ms, cand 11.225 ms, ratio 0.964 (diagnostic) |
| `diag.py` | the `Ir`, deep-win and startup instrument |
| `test.txt`, `test-full.txt`, `doc.txt` | gate output tails; `make test` and `make test-full` passed, including the veto (9/9 accepted, control rejected) |
| `scope.txt`, `binaries.sha256` | identity and scope |

## Gate 2 — counters and determinism

Every completed search in both rows (30 base + 30 cand runs) has identical
`mate` / `nodes` / `child_evals` / `expansions`, the plan 3 product:

| Cell | `mate` | `nodes` | `child_evals` | `expansions` |
| --- | ---: | ---: | ---: | ---: |
| `core` | 14 | 350,430 | 3,896,430 | 191,557 |
| `1eb80b92f92c` | 18 | 68,692 | 904,368 | 53,237 |
| `db6a741c723f` | 20 | 3,553,009 | 44,828,946 | 2,487,550 |

`counters.json` has `mismatches: []` for both rows.

## Gate 4 — medians, deciding rerun

| Cell | base [s] | cand [s] | Factor |
| --- | ---: | ---: | ---: |
| `1eb80b92f92c` | 0.1208 | 0.1160 | 0.9603 |
| `core` | 0.5095 | 0.5225 | 1.0255 |
| `db6a741c723f` | 5.2279 | 5.2291 | 1.0002 |
| **Geomean** | | | **0.9950** |

Coverage is 3/3 in both rows. The first row's 1.0728 is a miss on the
pre-registered rule, so the one allowed same-session rerun decided at 0.9950.
That row is the gate row; both are kept.

## The first `Ir` reading missed, and the fix

The first candidate (before the table-sample change) read
`core` 6,032,536,602 `Ir` against base 5,980,229,347, **+0.875%**, over the
`+0.5%` gate. At `-q` the same candidate was +0.237%, so the extra was the
`info` progress ticks under cachegrind's ~40 s `core` run: each tick called
`Table::fill()`'s 65,536-cluster sample, about 2.2M instructions. Progress now
samples 4,096 clusters (`Table::fill_sample`), which an integer percentage
does not need; the filter's rebuild estimate still uses the full sample. The
measured candidate is the fixed binary at +0.2808%.
