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

As of `guided` plan 14, 2026-12-03. Re-baselined: the headline moved back
from the x86_64 host (AMD Ryzen 9 5950X) to an aarch64 host, where the
session ran; the aarch64 platform's plan 9 row read 1.58x.

| Score | Now | Before | Target |
| --- | --- | --- | --- |
| **Headline: one thread, defaults** (aarch64) | **1.57x** provari's time, 19/20 proved | 1.58x (same aarch64 host, plan 9); 1.07x on the x86 host (plan 11) | below 1.0x |
| Goal: provari at its best (aarch64) | 1.52x, 19/24 proved | 2.28x, 15/24 (`guided` plan 8) | 0.5x or less |

In plain words: with default settings `470MI` takes about 1.57 times as
long as provari on one thread and proves 19 of the 20 positions provari
proves. The learned guide now remembers each position's network value and
its last scoring step, so a position searched twice costs that work once;
on four measured positions that took 2.2% of the wall and 3.9% of the
instructions, and moved no node or proof. It is not enough to pass provari.
The earlier 1.07x reading was on a different processor and cannot be
compared with this one. The goal row is
still the old aarch64 reading. Every claimed win passed both checkers.
Scores hold per machine; each plan reads them on the machine it runs on and
calls a new machine a re-baseline.

## Waiting for you

Nothing.

- Answered 2026-12-02 (Goal): no fixed bench host; each session checks its
  machine and measures there ([`PD19`](../decisions.md#pd19--no-fixed-bench-host)).
- Answered 2026-12-02 (Direction): stay on `guided` and find where the time per node goes before `parallel` ([report10](guided/report10.md)).

## Initiatives

| Initiative | Serves | Status |
| --- | --- | --- |
| [`parity`](parity/initiative.md) | founding goal | closed 2026-11-17: as fast as provari's hand guide, 0.945 ([report5](parity/report5.md)) |
| [`movegen`](movegen/initiative.md) | founding goal | closed 2026-11-20: own move generator, no slowdown, 1.001 ([report13](movegen/report13.md)) |
| [`foundation`](foundation/initiative.md) | all | closed 2026-11-29: configuration, logging, errors, bench v2; search unchanged ([report8](foundation/report8.md)) |
| [`guided`](guided/initiative.md) | `beat-provari` | open: 1.57x (aarch64); memo 0.9779 on four cells; next: tree lever ([report14](guided/report14.md)) |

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
