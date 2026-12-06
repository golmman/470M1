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

As of the 2026-12-06 table profile (`guided` plan 17's row is unchanged). Same
aarch64 host as plan 15, so the comparison is 1.09x; plan 14's 1.57x was
another session and is not comparable.

| Score | Now | Before | Target |
| --- | --- | --- | --- |
| **Headline: one thread, defaults** (aarch64) | **1.07x** provari's time, 19/20 proved | 1.09x (plan 15, same host); 1.39x (pre-NEON baseline) | below 1.0x |
| Goal: provari at its best (aarch64) | 1.52x, 19/24 proved | 2.28x, 15/24 (`guided` plan 8) | 0.5x or less |

In plain words: with default settings `470MI` now takes about 1.07 times as
long as provari on one thread and proves 19 of the 20 positions provari
proves. The learned guide keeps a 1 MB note of positions it has already
scored instead of a 32 MB one; the same search costs about 2% less wall on
four measured positions and moved no node or proof byte. A 144 MB search
table was tried and is not adopted yet. A 2026-12-06 profile re-ran the same
two binaries: the strong 20 reads **0.978** and the hand guard **1.010**, so
the earlier sub-0.2 s loss was a session artifact. The tree win is mostly the
flat index; a 128 MB flat-index build fails the hand guard. A short retry
plan is next. The earlier 1.09x, 1.39x and 1.57x readings are on this
dashboard's history. The goal row is still the old aarch64 reading. Every
claimed win passed both checkers. Scores hold per machine; each plan reads
them on the machine it runs on and calls a new machine a re-baseline.

## Waiting for you

- **Direction:** May a short plan re-run the 144 MB table row with five
  repeats, adopt it if strong `<= 0.99`, held-out no worse, every claim
  accepted and guard `<= 1.05`, then book the row? **Recommendation: yes** —
  the same binaries now read strong 0.978 and guard 1.010, and the 16 MB is
  what keeps the hand `db6a` tree inside its guard. If you say nothing,
  plan18 is written next session.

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
| [`guided`](guided/initiative.md) | `beat-provari` | open: 1.07x (aarch64); memo 0.982; table 144 re-read 0.978/1.010 after the short-cost profile, short retry plan next ([report17a](guided/report17a.md)) |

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
