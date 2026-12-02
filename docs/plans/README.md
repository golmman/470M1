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

As of `guided` plan 8, 2026-12-01.

| Score | Now | Before | Target |
| --- | --- | --- | --- |
| **Headline: one thread, defaults** | **2.84x** provari's time, 15/20 proved | 2.97x, 9/20 (`foundation` plan 1, another machine) | below 1.0x |
| Goal: provari at its best | 2.28x, 15/24 proved | first reading | 0.5x or less |
| Best opt-in: learned guide | 1.59x, 19/20, vs provari without tablebases | 3.44x (`guided` plan 1) | none |

In plain words: with default settings `470MI` takes about 2.8 times as long
as provari and proves 15 of the 20 positions provari proves. The learned
guide, still opt-in, gets to about 1.6 times. On this machine provari is
fastest on one thread, so the top two rows use the same provari setup on
slightly different position lists. Every claimed win so far passed both
checkers.

## Waiting for you

| Level | Question | Recommendation |
| --- | --- | --- |
| Direction | Next: make the learned guide the default (`G11`), or start multi-threading (`parallel`)? | `G11`. It moves both scores, since both measure defaults; estimate near 1.6x on the headline (unmeasured). Threads cannot move the one-thread milestone |

## Initiatives

| Initiative | Serves | Status |
| --- | --- | --- |
| [`parity`](parity/initiative.md) | founding goal | closed 2026-11-17: as fast as provari's hand guide, 0.945 ([report5](parity/report5.md)) |
| [`movegen`](movegen/initiative.md) | founding goal | closed 2026-11-20: own move generator, no slowdown, 1.001 ([report13](movegen/report13.md)) |
| [`foundation`](foundation/initiative.md) | all | closed 2026-11-29: configuration, logging, errors, bench v2; search unchanged ([report8](foundation/report8.md)) |
| [`guided`](guided/initiative.md) | `beat-provari` | open: headline 2.84x; next `G11` or `parallel` ([report8](guided/report8.md)) |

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
