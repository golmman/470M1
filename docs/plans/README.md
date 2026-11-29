# Initiatives

The single home of initiative status. Goal and milestones:
[`../product.md`](../product.md); process: [`../workflow.md`](../workflow.md).

## Status

| Initiative | Serves | Status |
| --- | --- | --- |
| [`parity`](parity/initiative.md) | founding goal | **closed** 2026-11-17: 3/3 at 10 s, geomean 0.945 vs provari hand, 9/9 accepted ([report5](parity/report5.md)) |
| [`movegen`](movegen/initiative.md) | founding goal | **closed** 2026-11-20: prover on `atomic-movegen`, checker on shakmaty, differential 0/0; `MD6` a dated miss, last row 1.001 ([report13](movegen/report13.md)) |
| [`foundation`](foundation/initiative.md) | all; prepares `beat-provari` | **in progress** 2026-11-29: `F1` done ([report1](foundation/report1.md)); `F3` + `F2` edge done (config, exit codes, atomic writes; [report2](foundation/report2.md)); `F2` library errors done ([report3](foundation/report3.md)); `F4` done ([report4](foundation/report4.md)); `F5a` (dfpn split + seams) done ([report5](foundation/report5.md), guard 0.9967, `Ir` +0.1693%); `F5b` (moves, format) done ([report6](foundation/report6.md), guard 1.0092, `Ir` −0.0000040%); `F6` (checker crate, workspace split) done ([report7](foundation/report7.md), guard rerun 0.9461, `Ir` +0.0000690%); `F7` next |

## Milestone map

| Milestone | Planned initiatives (`PD4`) |
| --- | --- |
| `beat-provari` | `foundation` -> `guided` (learned guide) -> `parallel` (shared-table threads) |
| `proof-db` | `proof-db` |
| `nf3-d6` | an openings initiative on `parallel` + `proof-db` |
| `start` | continues `nf3-d6` |

Initiatives after `foundation` are candidates, not commitments; their
evidence and cheapest decisive experiments are in
[`../notes/ideas.md`](../notes/ideas.md).
