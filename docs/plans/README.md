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

As of the 2026-12-08 re-read (`parallel` plan 1), re-baselined because this
is a 4-core container: the same binary that read 1.0477 on the 1-core one
reads 1.0407 here, and the goal score, last read six plans ago on another
host, reads 1.0124.

| Score | Now | Before | Target |
| --- | --- | --- | --- |
| **Headline: one thread, defaults** (4-core VM) | **1.0407x** provari's time, 20/20 proved | 1.0477x (plan 20, 1-core VM) | below 1.0x |
| Goal: provari at its best (M1) | 1.0124x, 21/24 proved | 1.52x, 19/24 (`guided` plan 9) | 0.5x or less |
| Not a default yet: `470MI --threads 4` | 0.386x provari's best, 21/24 | — | — |

In plain words: `470MI` can now search one position with several threads
that share what they learn, as provari does. With `--threads 4` it takes
0.39 times provari's time on the goal positions, below the goal of 0.5, and
0.92 times provari's own 4-thread time. Every claimed win passed both
checkers, and one-thread runs are unchanged to the byte. Threads are still
off by default, so the scores above do not count yet. One position sometimes
stalls with 4 threads (no win in 10 s in 4 of 28 runs); a default must not.

## Waiting for you

- **Goal (question 1): should `470MI` use all of the machine's cores by
  default once threads work?** Threads work now (`--threads 4`: 0.386x).
  Recommendation: yes, after one short plan that fixes the position that
  stalls at 4 threads. Runs with defaults would then vary a little from run
  to run, and every win would still pass both checkers; one-thread runs stay
  exactly repeatable, and the single-thread score would run `470MI` set to
  one thread. If you say nothing, threads stay off by default, plan 2
  studies the stall, and the switch waits for your yes.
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
| [`parallel`](parallel/initiative.md) | goal score, `nf3-d6` | open: plan1 done, `--threads 4` 0.386x opt-in ([report1](parallel/report1.md)); question 1 open |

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
