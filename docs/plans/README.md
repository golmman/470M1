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

As of the 2026-12-07 re-baseline (`guided` plan 19). This is a different
machine from plans 15–17 (an Apple VM with 4 KB pages), so the headline is
re-read here, not compared with the M1: **1.07x -> 1.11x because the machine
changed**.

| Score | Now | Before | Target |
| --- | --- | --- | --- |
| **Headline: one thread, defaults** (macOS VM) | **1.11x** provari's time, 20/20 proved | 1.07x (M1, plan 16); 1.39x (pre-NEON baseline) | below 1.0x |
| Goal: provari at its best (M1) | 1.52x, 19/24 proved | 2.28x, 15/24 (`guided` plan 8) | 0.5x or less |

In plain words: with default settings `470MI` now takes about 1.11 times as
long as provari on one thread and proves all 20 positions provari proves.
The 1.07x before it was measured on a different machine, so this is a
re-baseline, not a slowdown. On this machine the short-search stall with the
larger table does not happen, and the machine is quiet enough to tell a 1%
change from noise. The largest single cost found is not the search: about
5 ms per run goes on writing the 128 MB table before the search starts, and
on the shortest positions that is a third of the time. Where our search does
more work, it is mostly because it settles on longer mates, not because it
looks at more positions. Every claimed win passed both checkers.

## Waiting for you

- **Direction** ([report19](guided/report19.md)): which lever next — the
  lazy table and proof allocation, which saves the fixed ~5 ms and reads
  about 1.03 (recommended), or the longer-mate search work, which reads about
  1.065 if its extra nodes go? **If you say nothing:** the allocation fix,
  with its own row.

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
| [`guided`](guided/initiative.md) | `beat-provari` | open: 1.11x (macOS VM); next lever named in [report19](guided/report19.md) |

## Milestone map

| Milestone | Planned initiatives (`PD4`) |
| --- | --- |
| `beat-provari` | `foundation` -> `guided` (learned guide, then default `G11`), at `N = 1`; best provari via `G12` (`PD16`), no re-pin (`PD17`) |
| `proof-db` | `proof-db` |
| `nf3-d6` | `parallel` (shared-table threads), then an openings initiative on `parallel` + `proof-db` |
| `start` | continues `nf3-d6` |

Initiatives after `foundation` are candidates, not commitments; their
evidence and cheapest decisive experiments are in
[`../notes/ideas.md`](../notes/ideas.md).
