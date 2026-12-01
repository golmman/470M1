# Initiatives

The single home of initiative status. Goal and milestones:
[`../product.md`](../product.md); process: [`../workflow.md`](../workflow.md).

## Status

| Initiative | Serves | Status |
| --- | --- | --- |
| [`parity`](parity/initiative.md) | founding goal | **closed** 2026-11-17: 3/3 at 10 s, geomean 0.945 vs provari hand, 9/9 accepted ([report5](parity/report5.md)) |
| [`movegen`](movegen/initiative.md) | founding goal | **closed** 2026-11-20: prover on `atomic-movegen`, checker on shakmaty, differential 0/0; `MD6` a dated miss, last row 1.001 ([report13](movegen/report13.md)) |
| [`foundation`](foundation/initiative.md) | all; prepares `beat-provari` | **closed** 2026-11-29: `F1`–`F7` done; bench v2, FR1–FR3, module and crate split, 1-thread counters and proofs unchanged; three closure audits, `C1`/`C2` carried to the next plan ([report8](foundation/report8.md)) |
| [`guided`](guided/initiative.md) | `beat-provari` at `N = 1` (`PD13`) | **open** 2026-11-30: model port bit-exact; matched 3.435 (19/20) → **1.592** (19/20) after the edge-cost plan 4; held-out 1.461; L2 grade 1.0353, no row; L1 placement blocked; plan 5's child scan is no lever (best +0.06%, no adoption); plan 6's defender grade proves 1/4 and is 4.58× slower on the common cell — no adoption, no row; plan7: `PD16`/`PD17`, scoreboard ([report7](guided/report7.md)); plan8: `G12` best provari `m1t` (`N=1`), `best-v1`, first multi-thread row 2.280 (15/24), single-thread refresh 2.837 (15/20) ([report8](guided/report8.md)); next is `G11` (default switch) or `parallel` (candidate threads) |

## Milestone map

| Milestone | Planned initiatives (`PD4`) |
| --- | --- |
| `beat-provari` | `foundation` -> `guided` (learned guide, then default `G11`), at `N = 1`; best provari via `G12` (`PD16`), no re-pin (`PD17`) |
| `proof-db` | `proof-db` |
| `nf3-d6` | `parallel` (shared-table threads), then an openings initiative on `parallel` + `proof-db` |
| `start` | continues `nf3-d6` |

Initiatives after `foundation` are candidates, not commitments; their
evidence and cheapest decisive experiments are in
[`../notes/ideas.md`](../notes/ideas.md).
