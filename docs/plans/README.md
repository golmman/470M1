# Dashboard

The owner's one page: the goal, where we are, what waits for the owner, and
every initiative's status. Rules: [`../workflow.md`](../workflow.md#owner-interface);
terms: [glossary](../bench.md#glossary). The numbers mirror the
[scoreboard](../bench.md#scoreboard); the plan that changes one updates both.

## Goal

The fastest Atomic chess win prover, every win checked by two independent
checkers ([`product.md`](../product.md)).

- **Met 2026-12-09 (`beat-provari`):** faster than provari, both on one
  thread. Next: `speed` plan 1 (a profile-guided build), then the `tune`
  probe, then `proof-db` (`PD27`, `PD28`).
- **Goal:** twice as fast as provari at its best.

## Where we are

As of `solo` plan 5 (2026-12-09, the 8-core VM): **`beat-provari` is met.**
`solo` is closed; `speed` is open with plan 1 drafted; `tune` plan 1 is
drafted and now also tries ε.

| Score | Now | Before | Target |
| --- | --- | --- | --- |
| **Headline: one thread** (`--threads 1`, 8-core VM) | **0.986x** provari's time, 20/20 proved (the milestone counts plan 4's 0.979x) | 0.979x (`solo` plan 4) | below 1.0x: **met** |
| Goal: provari at its best, `470MI` defaults (all cores) | **0.245x**, 24/24 proved (provari 24/24) | 0.245x (`parallel` plan 3) | 0.5x or less: **met here** |

In plain words: on one thread `470MI` takes 0.99 times provari's time,
and the closing re-read confirms the milestone. The short positions
run at 0.79 because our start-up is faster. The long ones are still 1.16:
a search 8% larger and 7.5% more time per node. With all cores
`470MI` takes a quarter of provari's time. Every claimed win passed both checkers.

## Waiting for you

- Nothing.

- Answered: the performance review, `speed` first and ε into `tune`
  (`PD28`); question 15, the `tune` probe, then `proof-db` (`PD27`);
  question 14 is moot because the closing re-read was below 1.0.
  Questions 6–13 and their answers are in `solo`'s plans, reports and
  [history](solo/initiative.md#history); questions 1–5 and earlier answers
  are in the closed initiatives' reports and in
  [`decisions.md`](../decisions.md) (`PD19`–`PD26`).

## Initiatives

| Initiative | Serves | Status |
| --- | --- | --- |
| [`parity`](parity/initiative.md) | founding goal | closed 2026-11-17: as fast as provari's hand guide, 0.945 ([report5](parity/report5.md)) |
| [`movegen`](movegen/initiative.md) | founding goal | closed 2026-11-20: own move generator, no slowdown, 1.001 ([report13](movegen/report13.md)) |
| [`foundation`](foundation/initiative.md) | all | closed 2026-11-29: configuration, logging, errors, bench v2; search unchanged ([report8](foundation/report8.md)) |
| [`guided`](guided/initiative.md) | `beat-provari` | closed 2026-12-08: learned guide by default; the one-thread gap moves to `solo` ([report22a](guided/report22a.md)) |
| [`parallel`](parallel/initiative.md) | goal score, `nf3-d6` | closed 2026-12-08: all cores by default, goal score 0.245x on 8 cores ([report3](parallel/report3.md)) |
| [`solo`](solo/initiative.md) | `beat-provari` | closed 2026-12-09: **`beat-provari` met**, one thread 0.979x, re-read 0.986x ([report5](solo/report5.md)) |
| [`tune`](tune/initiative.md) | one-thread margin, before `proof-db` | open 2026-12-09: plan 1, a probe of the search's inherited constants and ε, drafted ([plan1](tune/plan1.md)) |
| [`speed`](speed/initiative.md) | one-thread margin, goal score | open 2026-12-09: cheaper nodes, same search; plan 1, a profile-guided build, drafted ([plan1](speed/plan1.md)) |

## Milestone map

| Milestone | Planned initiatives (`PD4`) |
| --- | --- |
| `beat-provari` | **met 2026-12-09** by `solo` ([report5](solo/report5.md)): `foundation` -> `guided` (learned guide, default `G11`) -> `solo` (`PD26`), at `N = 1`; best provari via `G12` (`PD16`), no re-pin (`PD17`) |
| `proof-db` | `speed` plan 1, then the `tune` probe (`PD27`, `PD28`), then `proof-db` |
| `nf3-d6` | `parallel` (shared-table threads, closed 2026-12-08; also the goal score), then an openings initiative on `parallel` + `proof-db` |
| `start` | continues `nf3-d6` |

Initiatives after `foundation` are candidates, not commitments; their
evidence and cheapest decisive experiments are in
[`../notes/ideas.md`](../notes/ideas.md).
