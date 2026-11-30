# `guided` plan3 evidence

One host (`237ca30af7ae`, container UTS name), one session, cap 10 s, memory
192 MB per search, `N = 1` (`PD13`), seed 0. Baseline binary (plan2 tree,
`git archive HEAD` to `/tmp/470M1-base-plan3`) sha256
`dd99f0f2d1eefcd9b931409e936f1860489f91b8f12f41035ec94a04f315065b`; final
candidate binary sha256
`828b3d642bc43a325769a1247b5ecee882ee2a3f6e1d3fa900947c652eff3a42`.
Reference provari `v0.5.0` (`b87d179`) sha256 `3cd1a4ec…7118842`.
`probe.py` is the small single-binary helper; the bench driver remains the
authority for interleaved rows.

| Directory | Reading |
| --- | --- |
| `baseline/guard/` | `--guide hand` on the 3 guard cells: counters and `.pvr` sha256 equal plan2's recorded row |
| `baseline/model/` | `--guide model` on `core` and `deep-win`: the ungraded plan2 counters and `.pvr` |
| `baseline/strong-model/` | `--guide model` on three strong cells (`18985…`, `61e7…`, `9a85…`) |
| `census/` | L1 census: `expansions / distinct expanded hashes` 1.30–1.51; placement drops the memo |
| `default-off/model/`, `default-off/guard/` | final binary, default model and hand: identical counters, mates and `.pvr` to `baseline/` |
| `default-off/strong-model/` | final binary default model on the same three strong cells: identical to `baseline/strong-model/` |
| `smoke/graded/` | first graded search (`core`, `deep-win`): mates 13 / 25, both checkers accept |
| `hand-guard/` | `--guide hand` old vs final, 3 cells, 3 interleaved repeats: coverage 3/3, counters identical, geomean **1.0113**; callgrind `core` +0.0059% |
| `l2-ungraded-vs-graded/` | old binary (`model`, ungraded) against final binary (`model --grade`), `strong`, 3 interleaved repeats: coverage 19/20, geomean **1.0353** (gate `<= 0.97` fails) |
| `profile/` | callgrind on `core`, `--evals 200000`, `--guide model`, no `--json`: 499.909M instructions, guide **34.61%** |

The L1 census used a temporary instrumented build (a `HashSet` of expanded
hashes and `(hash, remaining)`), reverted before any commit. `distinct_hashes`
equalled `distinct_keys` on every cell, so each position was expanded at one
remaining value in these searches.

`profile/apportion.json` holds the category totals; the command was
`valgrind --tool=callgrind target/release/470MI prove <core> --guide model
--evals 200000 --model data/model.json --network data/network.nnue`, with the
binary built `CARGO_PROFILE_RELEASE_DEBUG=1` for symbols and no `--json` (the
SHA-256 digest of the 69 MB network otherwise dominates the program total).
