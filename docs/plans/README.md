# Dashboard

The owner's one page: the goal, where we are, what waits for the owner, and
every initiative's status. Rules: [`../workflow.md`](../workflow.md#owner-interface);
terms: [glossary](../bench.md#glossary). The numbers mirror the
[scoreboard](../bench.md#scoreboard); the plan that changes one updates both.

## Goal

The fastest Atomic chess win prover, every win checked by two independent
checkers ([`product.md`](../product.md)).

- **Met 2026-12-09 (`beat-provari`):** faster than provari, both on one
  thread. Next: `tune` T2 (adopt the probe's lever), then `speed` plan 2,
  then `proof-db` (`PD27`, `PD28`).
- **Goal:** twice as fast as provari at its best.

## Where we are

As of `speed` plan 1 (2026-12-09, the 8-core VM): the program is now built
with a profile of its own runs, the same search, 9% faster on one thread.
`tune` plan 1 found one search constant that cuts the long positions'
nodes by 13–19% on seeds it was not tuned on. Not yet adopted, so the
scores below are unchanged.

| Score | Now | Before | Target |
| --- | --- | --- | --- |
| **Headline: one thread** (`--threads 1`, 8-core VM) | **0.887x** provari's time, 20/20 proved | 0.986x (`solo` plan 5) | below 1.0x: **met** |
| Goal: provari at its best, `470MI` defaults (all cores) | **0.207x**, 24/24 proved (provari 24/24); 0.209x without `18985` | 0.245x (`solo` plan 5) | 0.5x or less: **met here** |

In plain words: on one thread `470MI` takes 0.89 times provari's time.
The short positions run at 0.70. The long ones read 1.05: our time per
node is now 3% below provari's, but our search is 8% larger. With all
cores `470MI` takes a fifth of provari's time. Every claimed win passed
both checkers.

## Waiting for you

- **Question 16 (Direction):** run `tune` T2 next, adopting the probe's
  constant (`EF_B` 5 → 8) and reading it on every ruler, before `speed`
  plan 2 and `proof-db`? Recommendation **yes**, as one plan; if you say
  nothing, T2 is planned next ([report1](tune/report1.md)).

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
| [`tune`](tune/initiative.md) | one-thread margin, before `proof-db` | open 2026-12-09: probe **GO**, `EF_B` 5 → 8 cuts long nodes 13–19%; T2 next ([report1](tune/report1.md)) |
| [`speed`](speed/initiative.md) | one-thread margin, goal score | open 2026-12-09: cheaper nodes, same search; plan 1, the profile-guided build, adopted: one thread 0.887x ([report1](speed/report1.md)) |

## Milestone map

| Milestone | Planned initiatives (`PD4`) |
| --- | --- |
| `beat-provari` | **met 2026-12-09** by `solo` ([report5](solo/report5.md)): `foundation` -> `guided` (learned guide, default `G11`) -> `solo` (`PD26`), at `N = 1`; best provari via `G12` (`PD16`), no re-pin (`PD17`) |
| `proof-db` | `speed` plan 1 (done), the `tune` probe (done, GO), `tune` T2, then `proof-db` (`PD27`, `PD28`) |
| `nf3-d6` | `parallel` (shared-table threads, closed 2026-12-08; also the goal score), then an openings initiative on `parallel` + `proof-db` |
| `start` | continues `nf3-d6` |

Initiatives after `foundation` are candidates, not commitments; their
evidence and cheapest decisive experiments are in
[`../notes/ideas.md`](../notes/ideas.md).
