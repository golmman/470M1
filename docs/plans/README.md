# Dashboard

The owner's one page: the goal, where we are, what waits for the owner, and
every initiative's status. Rules: [`../workflow.md`](../workflow.md#owner-interface);
terms: [glossary](../bench.md#glossary). The numbers mirror the
[scoreboard](../bench.md#scoreboard); the plan that changes one updates both.

## Goal

The fastest Atomic chess win prover, every win checked by two independent
checkers ([`product.md`](../product.md)).

- **Met 2026-12-09 (`beat-provari`):** faster than provari, both on one
  thread. Next: `speed` plan 4 (profile refresh), then V3 and `proof-db` (`PD27`, `PD28`).
- **Goal:** twice as fast as provari at its best.

## Where we are

As of `speed` plan 3 (2026-12-12, the 8-core host `0aa5dec9aa8f`, CPU 4
pinned): the children layout (V4) was measured and recorded negative — it is
0.5% slower on every long cell, with counters and proof bytes unchanged. The
surprise is the profile: retraining the committed profile on the unchanged
tree moves the long band by **9.25%** (0.908), because the committed profile
was trained on an older tree. That refresh is not booked yet; it is the next
plan. On one thread the program still takes 0.83 times provari's time (the
previous host read 0.74); with all cores 0.24 (was 0.19). The hand guard reads
1.10, above its 1.05 target here (was 0.92). The shift is the host, not the
search: both programs time differently on this 16 KB-page machine, and
provari is hit harder on the long cells.

| Score | Now | Before | Target |
| --- | --- | --- | --- |
| **Headline: one thread** (`--threads 1`, CPU-4 host) | **0.826x** provari's time, 17/20 claimed (3 unstable short) | 0.738x (8-core VM) | below 1.0x: **met** |
| Goal: provari at its best, `470MI` defaults (all cores) | **0.238x**, 15/24 claimed (4 capped by provari), 5 unstable | 0.191x (8-core VM) | 0.5x or less: **met here** |
| Guard: hand guide (`--guide hand`, one thread) | **1.10x** provari's time, 3/3 proved | 0.92x (8-core VM) | 1.05x or less: **missed on this host** |

In plain words: on one thread `470MI` takes 0.83 times provari's time.
The short positions run at 0.55. The long ones read 0.93: our search is
12% smaller than provari's and our time per node 7% higher. The held-out
positions read 0.98, so most of the gain is on the positions we tune on.
With all cores `470MI` takes a quarter of provari's time. Every claimed win
passed both checkers. The re-baseline is a new host, not a search change:
provari is slower on this 16 KB-page machine, so both scores move. The
children layout did not help; the stale profile is worth 9% on the long band,
and the next plan books it properly.

## Waiting for you

- **Question 18 (Direction):** insert a profile-refresh plan before V3?
  Recommendation **yes**: retraining the committed profile on the current
  tree is a measured 9% on the long band, with identical counters and proofs,
  and needs its own gates. If you say nothing, plan 4 is the profile refresh,
  then V3. The hand guard reads 1.10 on this host, above its 1.05 target; the
  profile plan re-checks it and treats that as the baseline.
  Question 17 (Direction) is answered: re-read with 8 after 16 failed the
  keep rule ([report2](tune/report2.md)); question 16 is in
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
| [`speed`](speed/initiative.md) | one-thread margin, goal score | open 2026-12-09: cheaper nodes, same search; plan 1 adopted (one thread 0.887); plan 2 negative and the lines re-baselined on the CPU-4 host (one thread 0.826, guard 1.10); plan 3 V4 negative, profile refresh next ([report3](speed/report3.md)) |

## Milestone map

| Milestone | Planned initiatives (`PD4`) |
| --- | --- |
| `beat-provari` | **met 2026-12-09** by `solo` ([report5](solo/report5.md)): `foundation` -> `guided` (learned guide, default `G11`) -> `solo` (`PD26`), at `N = 1`; best provari via `G12` (`PD16`), no re-pin (`PD17`) |
| `proof-db` | `speed` plan 1 (done), `speed` plan 2 (done, negative), the `tune` probe (done, GO), `tune` T2 (done, `EF_B` 8), then `proof-db` (`PD27`, `PD28`) |
| `nf3-d6` | `parallel` (shared-table threads, closed 2026-12-08; also the goal score), then an openings initiative on `parallel` + `proof-db` |
| `start` | continues `nf3-d6` |

Initiatives after `foundation` are candidates, not commitments; their
evidence and cheapest decisive experiments are in
[`../notes/ideas.md`](../notes/ideas.md).
