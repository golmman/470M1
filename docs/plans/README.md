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

As of the 2026-12-07 re-read (`guided` plan 20). This is the same Apple VM
with 4 KB pages as plan 19, so the headline compares with plan 19's 1.11x.

| Score | Now | Before | Target |
| --- | --- | --- | --- |
| **Headline: one thread, defaults** (macOS VM) | **1.0477x** provari's time, 20/20 proved | 1.1056x (plan 19) | below 1.0x |
| Goal: provari at its best (M1) | 1.52x, 19/24 proved | 2.28x, 15/24 (`guided` plan 8) | 0.5x or less |

In plain words: with default settings `470MI` now takes about 1.05 times as
long as provari on one thread and proves all 20 positions provari proves. The
table and proof pages are no longer written before the search starts, which
took about 5 ms off every run; the shortest positions gained about a third of
their time, the long ones barely moved. The search itself is unchanged: the
same positions, the same proof lengths, the same trees. Where our search does
more work, it is still mostly because it settles on longer mates, not because
it looks at more positions. Every claimed win passed both checkers. Plan 21
changed no product code: it turned the measuring scripts into tested tools.
Read with them, removing the longer-mate extra work alone would bring the
number to about 1.01, not below 1.0. Plan 22 explained the longer mates: the
search matches the reference's policy and numbers and first differs only where
two moves are exactly tied, which the move generator's order settles; a
model-path order alignment made the search slower (1.0907) and was reverted.

## Waiting for you

- **Goal (question 1): should `470MI` use all of the machine's cores by
  default once threads work?** Recommendation: yes. Runs with defaults would
  then vary a little from run to run, and every win would still pass both
  checkers; one-thread runs stay exactly repeatable, and the single-thread
  score would run `470MI` set to one thread. If you say nothing, threads
  stay off by default and the switch waits for your yes.
- **Goal (question 2): keep measuring the goal against provari on one
  thread?** provari itself runs about 2.2 times faster on 4 threads, but its
  4-thread times varied too much to count (plan 8), so the goal compares
  against its one-thread time. If our threads give the same speed-up, we
  reach 0.5 while being about as fast as provari on 4 threads.
  Recommendation: keep the goal as it is and always show our 4 threads
  against provari's 4 threads beside it; the alternative, provari on 4
  threads as the reference, would mean reaching about 0.22 on today's ruler,
  which threads alone cannot reach. If you say nothing: keep, and show both.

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
| [`parallel`](parallel/initiative.md) | goal score, `nf3-d6` | open 2026-12-07: [plan1](parallel/plan1.md) drafted, threads opt-in; two Goal questions |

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
