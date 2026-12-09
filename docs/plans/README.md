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

As of `solo` plan 4 (2026-12-09, the 8-core VM): the one-thread score is
below 1.0 for the first time; `solo` waits for its closing checks.

| Score | Now | Before | Target |
| --- | --- | --- | --- |
| **Headline: one thread** (`--threads 1`, 8-core VM) | **0.979x** provari's time, 20/20 proved | 1.083x (`parallel` plan 3) | below 1.0x: **reached on the strong positions** |
| Goal: provari at its best, `470MI` defaults (all cores) | **0.245x**, 24/24 proved (provari 24/24; the previous program) | 0.387x (plan 2, 4 cores) | 0.5x or less: **met here** |

In plain words: on one thread `470MI` now takes 0.98 times provari's time.
The gain is start-up (the guide's data is read in place): the seven
positions under 0.2 s went from 1.03 to 0.78, the twelve longer ones stayed
at 1.14. On those, half the gap is a larger search and half time per node,
mostly the move rules and the guide ([solo report1](solo/report1.md)). With
all cores `470MI` takes a quarter of provari's time. Every claimed win
passed both checkers; the search is unchanged to the byte.

## Waiting for you

- **Goal (question 14): if closure's one-thread re-read reads 1.0 or
  more, does the milestone still count on plan 4's 0.979x?**
  Recommendation: no; closure waits and the report shows both readings.
  If you say nothing: no ([solo plan 5](solo/plan5.md)).

- Answered 2026-12-09 (Direction, question 13): yes, by the kickoff:
  `solo` closes at 0.979x ([solo plan 5](solo/plan5.md)).

- Answered 2026-12-09 (Direction, question 12, in session): yes, the mixed
  version is adopted despite two noise-flagged positions
  ([solo report4](solo/report4.md)).

- Answered 2026-12-09 (Direction, question 11, in session): yes. If the
  re-read misses only on the long positions and they read 1% slower or
  less, the mixed version is adopted ([solo plan 4](solo/plan4.md)).

- Answered 2026-12-09 (Direction, question 10): yes, by the kickoff: the
  mixed version is re-read with 5 runs on the 7 short positions and 20 on
  the 13 longer ones, as [solo plan 4](solo/plan4.md).

- Answered 2026-12-09 (Direction, in session): continue plan 3 past its
  start-up check's same-program miss (0.53 ms, bar 0.3, cut 7.2 ms).

- **Direction (question 8): if reading the guide's data in place speeds
  up start-up but slows the long positions by more than 2%, keep it?**
  Recommendation: no. If you say nothing: no ([solo plan 2](solo/plan2.md)).
  Moot: the adopted mixed version costs the long positions 0.13%.

- Answered 2026-12-09 (Direction, question 9): yes, by the kickoff: the
  mixed version reads the guide's data in place at start-up and copies it
  onto large memory pages once a search runs past 0.1 s
  ([solo plan 3](solo/plan3.md)).

- Recorded 2026-12-08 (Direction, question 7): no answer, so its default
  held: the start-up data read before the longer proofs; it ran as
  `solo` plan 2 ([solo report1](solo/report1.md)).

- **Direction (question 6): may a cut in the fixed cost of each run count
  toward the one-thread milestone?** Both programs spend about 11 ms per run
  outside the search; cutting ours moves the score mostly through the 7
  short positions. Recommendation: yes, with the long positions' score
  beside it. If you say nothing: yes ([solo plan 1](solo/plan1.md)).

- Recorded 2026-12-08 (Direction, question 5): no answer, so its default
  held: every one-thread score is shown split into short and long
  positions; the bench driver prints the split from `solo` plan 1
  ([audit7](../audits/audit7.md), [audit8](../audits/audit8.md)).

- Answered 2026-12-08 (Goal, question 3; Direction, question 4): keep the
  goal and work on the one-thread score next; `guided` is closed and `solo`
  opens for it, starting with a cost table of both programs, and parks if
  its levers cannot reach 1.0
  ([`PD26`](../decisions.md#pd26--close-guided-open-solo)).

- Recorded 2026-12-08 (Goal, question 2): no answer, so its default holds:
  the goal stays measured against provari on one thread, with the
  equal-threads comparison beside it
  ([`PD25`](../decisions.md#pd25--the-goal-ruler-stays-m1t)).

- Answered 2026-12-08 (Goal, question 1): yes, all cores by default, in
  plan 2 ([`PD24`](../decisions.md#pd24--all-cores-by-default)). The
  `18985` stall turned out to be the search's own (one thread fails on 3 of
  10 seeds, provari on 2 of 10), so it is not a thread fix and waits outside
  `parallel`.

- Answered 2026-12-07 (Direction): `guided` is parked at 1.0477 and
  `parallel` opens next; the 144 MB retry is dropped; `guided` resumes only
  through a length-capped first pass that must read 0.95 or less
  ([`PD23`](../decisions.md#pd23--park-guided-parallel-next)).

- Answered 2026-12-07 (Direction): build the measuring tools first, then the
  longer-mate work. The tools landed in plan 21 ([report21](guided/report21.md));
  the longer-mate work ran as plan 22 ([report22](guided/report22.md)): the
  explanation landed, the order lever missed, no product change.

- Answered 2026-12-07 (Direction): silence on plan 19's question meant the
  lazy allocation. It ran as plan 20 and was adopted: 1.1056 -> 1.0477.

- Answered 2026-12-07 (Direction): spend the plan's time on diagnosis, the
  stall test and the node census rather than a direct lever. It ran as
  written and changed no product code ([report19](guided/report19.md)).

- Answered 2026-12-06 (Direction): the 144 MB retry was approved at the
  plan18 kickoff; it missed its own 0.99 wall bar at 0.9901, so nothing was
  adopted ([report18](guided/report18.md)).

- Answered 2026-12-06 (Goal): a table change may use a wall/claims guard
  instead of tree identity ([`PD21`](../decisions.md#pd21--table-size-and-the-hand-guard));
  the 144 MB default is re-measured in [report17a](guided/report17a.md).
- Answered 2026-12-02 (Goal): no fixed bench host; each session checks its
  machine and measures there ([`PD19`](../decisions.md#pd19--no-fixed-bench-host)).
- Answered 2026-12-02 (Direction): stay on `guided` and find where the time per node goes before `parallel` ([report10](guided/report10.md)).

## Initiatives

| Initiative | Serves | Status |
| --- | --- | --- |
| [`parity`](parity/initiative.md) | founding goal | closed 2026-11-17: as fast as provari's hand guide, 0.945 ([report5](parity/report5.md)) |
| [`movegen`](movegen/initiative.md) | founding goal | closed 2026-11-20: own move generator, no slowdown, 1.001 ([report13](movegen/report13.md)) |
| [`foundation`](foundation/initiative.md) | all | closed 2026-11-29: configuration, logging, errors, bench v2; search unchanged ([report8](foundation/report8.md)) |
| [`guided`](guided/initiative.md) | `beat-provari` | closed 2026-12-08: learned guide by default; the one-thread gap moves to `solo` ([report22a](guided/report22a.md)) |
| [`parallel`](parallel/initiative.md) | goal score, `nf3-d6` | closed 2026-12-08: all cores by default, goal score 0.245x on 8 cores ([report3](parallel/report3.md)) |
| [`solo`](solo/initiative.md) | `beat-provari` | open: one thread 0.979x (plan 4); plan 5 drafted: closure ([plan5](solo/plan5.md)) |

## Milestone map

| Milestone | Planned initiatives (`PD4`) |
| --- | --- |
| `beat-provari` | `foundation` -> `guided` (learned guide, default `G11`; closed) -> `solo` (`PD26`), at `N = 1`; best provari via `G12` (`PD16`), no re-pin (`PD17`) |
| `proof-db` | `proof-db` |
| `nf3-d6` | `parallel` (shared-table threads, closed 2026-12-08; also the goal score), then an openings initiative on `parallel` + `proof-db` |
| `start` | continues `nf3-d6` |

Initiatives after `foundation` are candidates, not commitments; their
evidence and cheapest decisive experiments are in
[`../notes/ideas.md`](../notes/ideas.md).
