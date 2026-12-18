# Dashboard

The owner's one page: the goal, where we are, what waits for the owner, and
every initiative's status. Rules: [`../workflow.md`](../workflow.md#owner-interface);
terms: [glossary](../bench.md#glossary). The numbers mirror the
[scoreboard](../bench.md#scoreboard); the plan that changes one updates both.

## Goal

The fastest Atomic chess win prover, every win checked by two independent
checkers ([`product.md`](../product.md)).

- **Met 2026-12-09 (`beat-provari`):** faster than provari, both on one
  thread. `proof-db` closed 2026-12-16 ([report8](proofdb/report8.md));
  `openings` opened 2026-12-17 for `nf3-d6`, then `start`; plan 1 measured
  the opening scale (no win found, no finite solve estimate, hybrid resume
  recommended), plan 2 executed interruptible runs and inspection, and plan
  3 built full-state checkpoints and warm segments (exact one-thread resume,
  torn-tail recovery, 300 s default interval; no win); 2026-12-18 the owner
  chose decomposed proving (`PD29`). V3 filed `W11`, and
  plan 6 integrated it as `atomic-movegen` 2.11.1.
- **Goal:** twice as fast as provari at its best.

## Where we are

As of `speed` plan 6 (2026-12-13, the 8-core host `0aa5dec9aa8f`, CPU 4
pinned): `atomic-movegen` **2.11.1** (`W11`, the crate-private castling-rights
fast path) was measured and adopted. The pin is same-search: every
one-thread counter and `.pvr` byte is unchanged, the two crate functions'
census instructions fall **14.0%**, and the 20-repeat long band reads
**0.9909**. The profile was retrained on the pinned tree because a pin
changes hot crate code. In the same session the headline moves from
**0.744** to **0.735** times provari's time on one thread, the hand guard
from 0.955 to **0.940**, and the goal reads **0.235** with all cores (17/24
claimed, two more cells than the old row).

| Score | Now | Before | Target |
| --- | --- | --- | --- |
| **Headline: one thread** (`--threads 1`, CPU-4 host) | **0.735x** provari's time, 18/20 claimed (20/20 found) | 0.755x (speed plan4) | below 1.0x: **met** |
| Goal: provari at its best, `470MI` defaults (all cores) | **0.235x**, 17/24 claimed (4 capped by provari), 3 unstable | 0.240x (speed plan4) | 0.5x or less: **met here** |
| Guard: hand guide (`--guide hand`, one thread) | **0.940x** provari's time, 3/3 proved | 0.955x (speed plan4) | 1.05x or less: **met** |

In plain words: on one thread `470MI` takes 0.74 times provari's time.
The short positions run at 0.52, the long ones at 0.84; our search is 12%
smaller than provari's and our time per node is 4% lower. The held-out
positions read 0.88. With all cores `470MI` takes under a quarter of
provari's time. Every claimed win passed both checkers. The gain is a
rules-layer patch: no search, node or proof byte moved, and the profile was
refreshed because the patch changes hot crate code. `W11` stays open
upstream only because its absolute child-effect target was missed.

## Waiting for you

- **Direction — `W11` integration is answered by execution.** 2.11.1 is
  adopted as a speed win: the long band is **0.9909** (12/12 cells better,
  counters and `.pvr` bytes equal), so no owner choice remains. `W11` stays
  open upstream only because its absolute child-effect target was missed.
- **Direction — `openings` capacity: answered 2026-12-18.** A full proof
  table ends a run, and warm segments reload every stored fact into RAM, so
  you chose decomposed proving (`PD29`): a manager keeps the top tree on
  disk and hands its unproven ends to bounded jobs over a disk-based proof
  store. Plan 4 measures whether that works before anything is built
  ([plan4](openings/plan4.md)). If you say nothing, plan 4 runs next.
- **Direction — standing-document budgets (carried).** `decisions.md`
  (30.0 KB), `bench.md` (34.1 KB without the ledger) and `gotchas.md`
  (9.3 KB) are over the 8 KB budget; recommendation: a documentation
  session that makes decisions an append-only log with an 8 KB index,
  exempts bench footnotes/history with the ledger, and trims gotchas. If you
  say nothing, they stay carried for that session.
  Question 18 is answered by execution:
  the profile refresh is booked ([report4](speed/report4.md)); question 17
  (Direction) is answered ([report2](tune/report2.md)); question 16 is in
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
| [`speed`](speed/initiative.md) | one-thread margin, goal score | open 2026-12-09: cheaper nodes, same search; plan 1 adopted (one thread 0.887); plan 2 negative, lines re-baselined (0.826, guard 1.10); plan 3 V4 negative; plan 4 V7 adopted (one thread 0.755, goal 0.240, guard 0.955); plan 5 V3 closed with `W11` filed; plan 6 adopted `atomic-movegen` 2.11.1 (one thread 0.735, goal 0.235, guard 0.940); plan 7 V5 child-list cache negative at its probe (4 MB hit 49–58%, bar 60%); plan 8 V7 refresh negative (long 0.9512 vs bar 0.95; `pgo/` untouched, no row); next openings (`proofdb` closed) ([report8](speed/report8.md)) |
| [`proofdb`](proofdb/initiative.md) | `proof-db` milestone, openings | closed 2026-12-16 **met**: durable crash-safe proof database, exports checkable `.pvr`; plans 1–7; cold 20/20 both configs, prefill 3,110,837 live, warm root-hit 20/20 both, held-out 5/5, no factor ([report8](proofdb/report8.md)) |
| [`openings`](openings/initiative.md) | `nf3-d6`, `start` | open 2026-12-17: plans 1–3 executed (192 MB fills, no finite estimate; signals; full-state checkpoints exact at 1 thread, torn-tail + DB-prefix recovery, 300 s interval from 4.30 GB/12.3 s at 4096 MB, two chained warm segments, tree-v2 48/48, no score move); decomposed proving chosen (`PD29`); next plan 4 (O7 feasibility) ([plan4](openings/plan4.md)) |

## Milestone map

| Milestone | Planned initiatives (`PD4`) |
| --- | --- |
| `beat-provari` | **met 2026-12-09** by `solo` ([report5](solo/report5.md)): `foundation` -> `guided` (learned guide, default `G11`) -> `solo` (`PD26`), at `N = 1`; best provari via `G12` (`PD16`), no re-pin (`PD17`) |
| `proof-db` | **met 2026-12-16** by `proofdb` ([report8](proofdb/report8.md)): `speed` plan 1, plan 4 (profile refresh), `tune` probe/T2, `speed` plan 6 (2.11.1), `speed` plan 7 (V5 negative), then `proofdb` plans 1–7 (`PD27`, `PD28`) |
| `nf3-d6` | `parallel` (shared-table threads, closed 2026-12-08; also the goal score), `proofdb` (closed 2026-12-16), then [`openings`](openings/initiative.md) open 2026-12-17 |
| `start` | continues `nf3-d6` through [`openings`](openings/initiative.md) |

Initiatives after `foundation` are candidates, not commitments; their
evidence and cheapest decisive experiments are in
[`../notes/ideas.md`](../notes/ideas.md).
