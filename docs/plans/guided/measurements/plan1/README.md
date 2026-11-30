# `guided` plan1 evidence

One host (`237ca30af7ae`, container UTS name), one session, cap 10 s, memory
192 MB per search, 3 interleaved `ref,cand` repeats, `N = 1`. Candidate binary
sha256 `4a740d950687c19475d8eb82c03d1213039b28811f968c89a20d704c61ee4d92`;
pre-plan baseline `7f990f40ea97251ee8166879dd7ebe674bf15916b4a795d2aa040f9e80454d24`.
Reference provari `v0.5.0` (`b87d179`) sha256 `3cd1a4ec…7118842`.

| Directory | Reading |
| --- | --- |
| `guard/` | `--guide hand` both sides, 3 cells, coverage 3/3, geomean **0.9443** |
| `guard-identical/` | counters, mate and `.pvr` bytes identical to the pre-plan binary on all 3 cells |
| `instructions/` | callgrind program totals on `core` at `--evals 200000`: 299.018M / 298.500M = **1.0017** (+0.17%) |
| `port-stop/` | `deep-win`, model, seed 0: **1.86 s** process wall (1.52 s search), mate 20, both checkers accept; gate 5 passes |
| `matched-model-strong/` | `matched-v1` strong, candidate model: coverage **19/20**, geomean **3.4348**, censored `1051b3d28a27` (bound 1.5679) |
| `matched-model-held-out/` | fixed held-out 5: coverage **5/5**, geomean **3.3336**, delta −0.1012 vs strong (gate `<= strong + 0.15`) |
| `goal-model/` | `goal-v1` strong, reference with 3-4-5 tablebases: coverage **19/20**, distance **3.4298**; `1051b3d28a27` bound 1.5447 |

Every candidate claim in `matched-model-strong`, `matched-model-held-out` and
`goal-model` was accepted by `470MI check` and `provari check`; every
reference proof by `provari check`. `claims.json` in each directory lists the
verdicts; `proofs/` holds the exported `.pvr` files.

Port result: the model port is bit-exact (`tests/model_parity.rs`) and works,
but it is **3.43×** the reference on matched `strong`, above the plan's 1.5
port gate, and coverage is 19/20 against the reference's 20/20. The nine
`foundation`-claimed common cells all remain above 1.5 (1.95–10.40). This is
the expected finding that needs the lever beyond the port (L1/L2), not a
correctness failure. Held-out, guard and port-stop gates hold.
