# Dashboard

The owner's one page: the goal, where we are, what waits for the owner, and
every initiative's status. Rules: [`../workflow.md`](../workflow.md#owner-interface);
terms: [glossary](../bench.md#glossary). The numbers mirror the
[scoreboard](../bench.md#scoreboard); the plan that changes one updates both.

## Goal

The fastest Atomic chess win prover, every win checked by two independent
checkers ([`product.md`](../product.md)).

- **Met 2026-12-09 (`beat-provari`):** faster than provari, both on one
  thread. Next: `speed` plan 2, then `proof-db` (`PD27`, `PD28`).
- **Goal:** twice as fast as provari at its best.

## Where we are

As of the `tune` closure (2026-12-10, the 8-core VM): one search
constant, inherited from provari, is now set to 8 instead of 5. The
search examines a fifth fewer nodes on the long positions, and the
program is 17% faster on one thread. A larger value, 16, was faster
still on the long positions but slower on the short ones, so it was not
kept. The initiative closed met; its remaining levers are backlog rows
in [`notes/ideas.md`](../notes/ideas.md).

| Score | Now | Before | Target |
| --- | --- | --- | --- |
| **Headline: one thread** (`--threads 1`, 8-core VM) | **0.738x** provari's time, 20/20 proved | 0.887x (`speed` plan 1) | below 1.0x: **met** |
| Goal: provari at its best, `470MI` defaults (all cores) | **0.191x**, 24/24 proved (provari 24/24); 0.194x without `18985` | 0.207x (`speed` plan 1) | 0.5x or less: **met here** |
| Guard: hand guide (`--guide hand`, one thread) | **0.92x** provari's time, 3/3 proved | 0.80x (`speed` plan 1) | 1.05x or less: **met** |

In plain words: on one thread `470MI` takes 0.74 times provari's time.
The short positions run at 0.58. The long ones read 0.84: our search is
now 12% smaller than provari's and our time per node 4% lower. The
held-out positions read 0.85, so most of the gain is on the positions we
tune on. With all cores `470MI` takes a fifth of provari's time. Every
claimed win passed both checkers.

## Waiting for you

- Nothing open. Question 17 (Direction) is answered: re-read with 8 after
  16 failed the keep rule ([report2](tune/report2.md)); question 16 is in
  [plan2](tune/plan2.md). Questions 6–14 are in `solo`'s plans, reports and
  [history](solo/initiative.md#history); 1–5 and earlier answers in the
  closed initiatives' reports and [`decisions.md`](../decisions.md)
  (`PD19`–`PD28`).

## Initiatives

| Initiative | Serves | Status |
| --- | --- | --- |
| [`parity`](parity/initiative.md) | founding goal | closed 2026-11-17: as fast as provari's hand guide, 0.945 ([report5](parity/report5.md)) |
| [`movegen`](movegen/initiative.md) | founding goal | closed 2026-11-20: own move generator, no slowdown, 1.001 ([report13](movegen/report13.md)) |
| [`foundation`](foundation/initiative.md) | all | closed 2026-11-29: configuration, logging, errors, bench v2; search unchanged ([report8](foundation/report8.md)) |
| [`guided`](guided/initiative.md) | `beat-provari` | closed 2026-12-08: learned guide by default; the one-thread gap moves to `solo` ([report22a](guided/report22a.md)) |
| [`parallel`](parallel/initiative.md) | goal score, `nf3-d6` | closed 2026-12-08: all cores by default, goal score 0.245x on 8 cores ([report3](parallel/report3.md)) |
| [`solo`](solo/initiative.md) | `beat-provari` | closed 2026-12-09: **`beat-provari` met**, one thread 0.979x, re-read 0.986x ([report5](solo/report5.md)) |
| [`tune`](tune/initiative.md) | one-thread margin, before `proof-db` | closed 2026-12-10: `EF_B` 8, one thread 0.738x; audits and backlog ([report3](tune/report3.md)) |
| [`speed`](speed/initiative.md) | one-thread margin, goal score | open 2026-12-09: cheaper nodes, same search; plan 1, the profile-guided build, adopted: one thread 0.887x ([report1](speed/report1.md)); [plan 2](speed/plan2.md) drafted 2026-12-12: a new host re-reads the lines first |

## Milestone map

| Milestone | Planned initiatives (`PD4`) |
| --- | --- |
| `beat-provari` | **met 2026-12-09** by `solo` ([report5](solo/report5.md)): `foundation` -> `guided` (learned guide, default `G11`) -> `solo` (`PD26`), at `N = 1`; best provari via `G12` (`PD16`), no re-pin (`PD17`) |
| `proof-db` | `speed` plan 1 (done), the `tune` probe (done, GO), `tune` T2 (done, `EF_B` 8), then `proof-db` (`PD27`, `PD28`) |
| `nf3-d6` | `parallel` (shared-table threads, closed 2026-12-08; also the goal score), then an openings initiative on `parallel` + `proof-db` |
| `start` | continues `nf3-d6` |

Initiatives after `foundation` are candidates, not commitments; their
evidence and cheapest decisive experiments are in
[`../notes/ideas.md`](../notes/ideas.md).
