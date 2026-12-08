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

As of `parallel` plan 2 (2026-12-08, the 4-core VM): `470MI` now uses all
cores by default, so the goal score is read with threads.

| Score | Now | Before | Target |
| --- | --- | --- | --- |
| **Headline: one thread** (`--threads 1`, 4-core VM) | **1.034x** provari's time, 20/20 proved | 1.0407x (plan 1, same program) | below 1.0x |
| Goal: provari at its best, `470MI` defaults (all cores) | **0.387x**, 24/24 proved (provari 23/24) | 1.0124x (plan 1, default one thread) | 0.5x or less: **met here** |

In plain words: with its default of all cores (4 here), `470MI` takes 0.39
times provari's time on the goal positions, below the goal of 0.5, and 0.89
times provari's own 4-thread time. Every claimed win passed both checkers,
and one-thread runs are unchanged to the byte. The position that sometimes
stalls with threads did so in 2 of 60 runs; provari on 4 threads missed it
in 2 of 5. The one-thread score is unchanged: the move from 1.0407 is
machine noise.

## Waiting for you

- **Goal (question 2): keep measuring the goal against provari on one
  thread?** provari runs about 2.2 times faster on 4 threads, but its
  4-thread times vary too much to count (plan 8; 10 of 24 positions in plan
  2), so the goal compares against its one-thread time. We now read 0.387
  on that ruler and 0.89 against provari's 4 threads. Recommendation: keep
  the goal as it is and always show the 4-thread comparison beside it; the
  alternative, provari on 4 threads as the reference, would put us at about
  0.89 against a target of 0.5. If you say nothing: keep, and show both. The
  next goal is proposed at the closing plan.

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
| [`guided`](guided/initiative.md) | `beat-provari` | parked 2026-12-07 at 1.0477x (macOS VM); re-entry: a length-capped first pass (`PD23`) |
| [`parallel`](parallel/initiative.md) | goal score, `nf3-d6` | open: plan2 done, all cores by default, goal score 0.387x ([report2](parallel/report2.md)); next: [plan3](parallel/plan3.md), 8-core re-measure, then closure |

## Milestone map

| Milestone | Planned initiatives (`PD4`) |
| --- | --- |
| `beat-provari` | `foundation` -> `guided` (learned guide, then default `G11`), at `N = 1`; best provari via `G12` (`PD16`), no re-pin (`PD17`); `guided` parked (`PD23`) |
| `proof-db` | `proof-db` |
| `nf3-d6` | `parallel` (shared-table threads; next, `PD23`, and also the goal score), then an openings initiative on `parallel` + `proof-db` |
| `start` | continues `nf3-d6` |

Initiatives after `foundation` are candidates, not commitments; their
evidence and cheapest decisive experiments are in
[`../notes/ideas.md`](../notes/ideas.md).
