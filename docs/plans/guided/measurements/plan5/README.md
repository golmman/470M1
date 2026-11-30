# `guided` plan5 evidence

One host (`237ca30af7ae`, container UTS name), one session 2026-11-30, cap
10 s, memory 192 MB, `N = 1` (`PD13`), seed 0. Reference not used: this plan
books no row. Baseline `git archive HEAD` (`9e11ac4`) at
`/tmp/470M1-base-plan5`, built `--features bundled-data`, binary sha256
`ea18febc…0882` — bit-identical to guided plan4's final bundled binary, so
the plan-4 tree is reproduced exactly.

| Directory / file | Reading |
| --- | --- |
| `baseline/guard/` | `--guide hand` counters, mates and `.pvr` sha256 on `core`, `easy-win`, `deep-win`; identical to plan4's `baseline/guard/` |
| `baseline/model/` | `--guide model` on plan4's five cells; identical to plan4's `baseline/model/` |
| `tree-pin/` | the unadopted EffectContext build against the baseline: three interleaved repeats per binary on the three guard and five model cells; counters, mates and `.pvr` identical on all 8 cells x 3 repeats |
| `instructions.json` | `core` callgrind for the baseline and the three implemented routes, same command and instrumentation |
| `probe-counts.json` | call counts per expansion on `core` and `18985b7b1ff9` from a `/tmp` instrumented build |
| `probe.py` | the counters/mates/`.pvr` helper copied from plan4 |
| `reference-census/` | the same two cells profiled in the pinned oracle: children+legality is 48.4% / 44.0% against our 44.8% / 41.7%; diagnostic, no repeats |

Instruction command, both sides built `CARGO_PROFILE_RELEASE_DEBUG=1
--features bundled-data`:

```
valgrind --tool=callgrind <bin> prove <core FEN> \
  --evals 200000 --guide model --memory 192 --seconds 10
```

| Route | `core` Ir | Delta |
| --- | ---: | ---: |
| baseline (`Mover::legal` then `Mover::effect`) | 498,860,356 | — |
| `EffectContext::effect_and_post` + `hash_after_with(Legal)` | 611,086,634 | **+22.50%** |
| legality inside a fused `child_effect` (`/tmp` crate prototype) | 526,932,790 | **+5.63%** |
| old two-pass path behind one scan, `for_each_pseudo_legal`, `plain` into `evaluate` | 499,166,986 | **+0.06%** |

All four runs have the same counters and the same found/no-win result
(`core` at `--evals 200000`: 13,559 nodes, no win). The fused crate prototype
also passed the scan-vs-old-path differential (unit `moves::` suite) before it
was measured; it is a `/tmp` probe with a patched `/tmp/atomic-movegen-fused`
and is not committed.

**Blind spot.** Instructions, not cache misses or wall; callgrind on one
`core` run at a fixed evaluation count. No row, so no interleaved wall.

**Nothing adopted.** The working tree was restored to `HEAD` after the
measurement; `target/release/470MI` rebuilt to `ea18febc…0882`.
