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

As of `guided` plan 16, 2026-12-06. Same aarch64 host as plan 15, so the
comparison is 1.09x; plan 14's 1.57x was another session and is not
comparable.

| Score | Now | Before | Target |
| --- | --- | --- | --- |
| **Headline: one thread, defaults** (aarch64) | **1.07x** provari's time, 19/20 proved | 1.09x (plan 15, same host); 1.39x (pre-NEON baseline) | below 1.0x |
| Goal: provari at its best (aarch64) | 1.52x, 19/24 proved | 2.28x, 15/24 (`guided` plan 8) | 0.5x or less |

In plain words: with default settings `470MI` now takes about 1.07 times as
long as provari on one thread and proves 19 of the 20 positions provari
proves. The learned guide keeps a 1 MB note of positions it has already
scored instead of a 32 MB one; the same search costs about 2% less wall on
four measured positions and moved no node or proof byte. A bigger table for
the search, tested only as a diagnostic, looks worth another 2–4% but changes
which moves the hand guide tries, so it needs its own plan and guard. The
earlier 1.09x, 1.39x and 1.57x readings are on this dashboard's history. The
goal row is still the old aarch64 reading. Every claimed win passed both
checkers. Scores hold per machine; each plan reads them on the machine it
runs on and calls a new machine a re-baseline.

## Waiting for you

- **Goal:** may a later plan treat the table size as a tree change and
  replace the hand guard's "counters and proof bytes identical" clause with a
  wall/claims guard? **Recommendation: yes** — the table lever is worth 2–4%
  and the guard exists to catch slowdowns, not to freeze the table. If you say
  nothing, the table lever waits and the 1 MB memo stands.

- Answered 2026-12-02 (Goal): no fixed bench host; each session checks its
  machine and measures there ([`PD19`](../decisions.md#pd19--no-fixed-bench-host)).
- Answered 2026-12-02 (Direction): stay on `guided` and find where the time per node goes before `parallel` ([report10](guided/report10.md)).

## Initiatives

| Initiative | Serves | Status |
| --- | --- | --- |
| [`parity`](parity/initiative.md) | founding goal | closed 2026-11-17: as fast as provari's hand guide, 0.945 ([report5](parity/report5.md)) |
| [`movegen`](movegen/initiative.md) | founding goal | closed 2026-11-20: own move generator, no slowdown, 1.001 ([report13](movegen/report13.md)) |
| [`foundation`](foundation/initiative.md) | all | closed 2026-11-29: configuration, logging, errors, bench v2; search unchanged ([report8](foundation/report8.md)) |
| [`guided`](guided/initiative.md) | `beat-provari` | open: 1.07x (aarch64); memo 0.982 on four cells; next: table lever ([report16](guided/report16.md)) |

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
