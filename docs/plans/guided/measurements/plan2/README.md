# `guided` plan2 evidence

One host (`237ca30af7ae`), one session, cap 10 s, memory 192 MB, `N = 1`.
This plan is a name change (`C3`), not a code or speed change: it books no
`bench.md` row. The only row here is a **diagnostic** baseline comparison.

| Directory | Reading |
| --- | --- |
| `baseline/` | `git archive HEAD` at `69c4771`, release binary sha256 `4a740d95…ee4d92`; the three guard cells' counters and `.pvr` sha256 match the plan1 fixture |
| `guard/` | diagnostic `--side cand --baseline-bin` row, `--guide hand`, 3 cells; counters identical on all 3; geomean **1.0127** is a wall diagnostic, not a ledger factor |
| `guard/guard-identical.json` | baseline and candidate `mate / nodes / child_evals / expansions` and `.pvr` sha256 identical; both checkers accept every candidate proof |
| `guard/proofs/` | the six `.pvr` files compared above |

The baseline is `/tmp/470M1-base-plan2/target/release/470MI` (sha256
`4a740d950687c19475d8eb82c03d1213039b28811f968c89a20d704c61ee4d92`); the
renamed candidate is `target/release/470MI` (sha256
`dd99f0f2d1eefcd9b931409e936f1860489f91b8f12f41035ec94a04f315065b`). The
binary digest changes with source paths; counters and proof bytes do not.
