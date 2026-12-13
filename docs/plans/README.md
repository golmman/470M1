# Dashboard

The owner's one page: the goal, where we are, what waits for the owner, and
every initiative's status. Rules: [`../workflow.md`](../workflow.md#owner-interface);
terms: [glossary](../bench.md#glossary). The numbers mirror the
[scoreboard](../bench.md#scoreboard); the plan that changes one updates both.

## Goal

The fastest Atomic chess win prover, every win checked by two independent
checkers ([`product.md`](../product.md)).

- **Met 2026-12-09 (`beat-provari`):** faster than provari, both on one
  thread. Next: `proof-db` (`PD27`, `PD28`); V3 filed `W11` and is closed.
- **Goal:** twice as fast as provari at its best.

## Where we are

As of `speed` plan 5 (2026-12-13, the 8-core host `0aa5dec9aa8f`, CPU 4
pinned): plan 4's profile refresh (V7) was measured and adopted. The committed
profile was stale; retraining it on the current tree takes **9.4%** off the
long band with counters and proof bytes unchanged. In the same session the
headline moves from **0.783** to **0.755** times provari's time on one
thread, and the hand guard drops to **0.955**, below its 1.05 target for the
first time on this host (was 1.10). With all cores the goal reads **0.240**;
on the 15 cells the old and new rows both claim it improved from 0.247 to
0.231, and the goal number rose from 0.238 only because two more cells
joined the claimed set. The surprise is the guard: the stale profile was
costing the hand path more than the model path.

| Score | Now | Before | Target |
| --- | --- | --- | --- |
| **Headline: one thread** (`--threads 1`, CPU-4 host) | **0.755x** provari's time, 17/20 claimed (20/20 found) | 0.826x (speed plan2) | below 1.0x: **met** |
| Goal: provari at its best, `470MI` defaults (all cores) | **0.240x**, 17/24 claimed (4 capped by provari), 3 unstable | 0.238x (speed plan2) | 0.5x or less: **met here** |
| Guard: hand guide (`--guide hand`, one thread) | **0.955x** provari's time, 3/3 proved | 1.10x (speed plan2) | 1.05x or less: **met** |

In plain words: on one thread `470MI` takes 0.76 times provari's time.
The short positions run at 0.52, the long ones at 0.84; our search is 12%
smaller than provari's and our time per node is now 3% lower (it was 7%
higher). The held-out positions read 0.89. With all cores `470MI` takes a
quarter of provari's time. Every claimed win passed both checkers. The
profile refresh is the gain: no search, node or proof byte moved. Plan 5
closed V3 without moving a product number: it filed one measured upstream
ask (`W11`) for a castling-rights fast path.

## Waiting for you

- **Direction — integrate `W11` now or after `proof-db`?** Recommendation:
  after `proof-db`. The ask is measured but small (~0.3–1.0% of the long
  band), and integration needs an owner-triggered `M7` plan, pin and
  `PROVENANCE.md` update ([report5](speed/report5.md)). If you say nothing,
  `proof-db` is next and `W11` waits. Question 18 is answered by execution:
  the profile refresh is booked ([report4](speed/report4.md)). Question 17
  (Direction) is answered: re-read with 8 after 16 failed the keep rule
  ([report2](tune/report2.md)); question 16 is in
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
| [`speed`](speed/initiative.md) | one-thread margin, goal score | open 2026-12-09: cheaper nodes, same search; plan 1 adopted (one thread 0.887); plan 2 negative, lines re-baselined (0.826, guard 1.10); plan 3 V4 negative; plan 4 V7 adopted (one thread 0.755, goal 0.240, guard 0.955); plan 5 V3 closed with `W11` filed; next `proof-db` ([report5](speed/report5.md)) |

## Milestone map

| Milestone | Planned initiatives (`PD4`) |
| --- | --- |
| `beat-provari` | **met 2026-12-09** by `solo` ([report5](solo/report5.md)): `foundation` -> `guided` (learned guide, default `G11`) -> `solo` (`PD26`), at `N = 1`; best provari via `G12` (`PD16`), no re-pin (`PD17`) |
| `proof-db` | `speed` plan 1 (done), plan 2 (negative), plan 3 (negative), plan 4 (profile refresh, done), the `tune` probe (done, GO), `tune` T2 (done, `EF_B` 8), `speed` V3 (ask filed), then `proof-db` (`PD27`, `PD28`) |
| `nf3-d6` | `parallel` (shared-table threads, closed 2026-12-08; also the goal score), then an openings initiative on `parallel` + `proof-db` |
| `start` | continues `nf3-d6` |

Initiatives after `foundation` are candidates, not commitments; their
evidence and cheapest decisive experiments are in
[`../notes/ideas.md`](../notes/ideas.md).
