# Dashboard

The owner's one page: the goal, where we are, what waits for the owner, and
every initiative's status. Rules: [`../workflow.md`](../workflow.md#owner-interface);
terms: [glossary](../bench.md#glossary). The numbers mirror the
[scoreboard](../bench.md#scoreboard); the plan that changes one updates both.

## Goal

The fastest Atomic chess win prover, every win checked by two independent
checkers ([`product.md`](../product.md)).

- **Next stop (`beat-provari`):** faster than provari, both on one thread.
- **Goal:** twice as fast as provari at its best.

## Where we are

As of `guided` plan 9, 2026-12-02.

| Score | Now | Before | Target |
| --- | --- | --- | --- |
| **Headline: one thread, defaults** | **1.58x** provari's time, 19/20 proved | 2.84x, 15/20 (`guided` plan 8) | below 1.0x |
| Goal: provari at its best | 1.52x, 19/24 proved | 2.28x, 15/24 (`guided` plan 8) | 0.5x or less |

In plain words: with default settings `470MI` takes about 1.6 times as long
as provari and proves 19 of the 20 positions provari proves. The learned
guide used to be opt-in; it is now how the prover runs by default. On this
machine provari is fastest on one thread, so both rows use the same provari
setup on slightly different position lists. Every claimed win so far passed
both checkers.

## Waiting for you

| Level | Question | Recommendation |
| --- | --- | --- |
| Goal | Is the x86 machine used for `guided` plan 10 the bench host from now on? Silence: the next plan re-reads the score on the host it runs on | say which host you keep; scores are per host, and x86 reads about 2.2x on three test positions today |

Answered 2026-12-02 (Direction): stay on `guided` and find where the time per node goes before `parallel` ([report10](guided/report10.md)).

## Initiatives

| Initiative | Serves | Status |
| --- | --- | --- |
| [`parity`](parity/initiative.md) | founding goal | closed 2026-11-17: as fast as provari's hand guide, 0.945 ([report5](parity/report5.md)) |
| [`movegen`](movegen/initiative.md) | founding goal | closed 2026-11-20: own move generator, no slowdown, 1.001 ([report13](movegen/report13.md)) |
| [`foundation`](foundation/initiative.md) | all | closed 2026-11-29: configuration, logging, errors, bench v2; search unchanged ([report8](foundation/report8.md)) |
| [`guided`](guided/initiative.md) | `beat-provari` | open: headline 1.58x; the guide is 96% of the per-node gap; next: its fast kernels ([report10](guided/report10.md)) |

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
