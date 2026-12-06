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

As of `guided` plan 15, 2026-12-06. Re-baselined: this session's aarch64
host reads the pre-change row at 1.39x and the NEON-kernel row at 1.09x, so
the plan 14 reading of 1.57x is not comparable across the two sessions.

| Score | Now | Before | Target |
| --- | --- | --- | --- |
| **Headline: one thread, defaults** (aarch64) | **1.09x** provari's time, 19/20 proved | 1.39x (same session, pre-NEON baseline); 1.57x (plan 14, different session) | below 1.0x |
| Goal: provari at its best (aarch64) | 1.52x, 19/24 proved | 2.28x, 15/24 (`guided` plan 8) | 0.5x or less |

In plain words: with default settings `470MI` now takes about 1.09 times as
long as provari on one thread and proves 19 of the 20 positions provari
proves. The learned guide's last scoring step now uses the processor's
vector instructions, so the same search costs about 27% less wall on four
measured positions and about 17% fewer instructions per node; it moved no
node or proof byte. On this session's machine that took the score from 1.39x
to 1.09x; it is close to, but not yet past, provari. The earlier 1.57x and
1.07x readings were on different machines and cannot be compared with this
one. The goal row is still the old aarch64 reading. Every claimed win passed
both checkers. Scores hold per machine; each plan reads them on the machine
it runs on and calls a new machine a re-baseline.

## Waiting for you

Nothing.

- Answered 2026-12-02 (Goal): no fixed bench host; each session checks its
  machine and measures there ([`PD19`](../decisions.md#pd19--no-fixed-bench-host)).
- Answered 2026-12-02 (Direction): stay on `guided` and find where the time per node goes before `parallel` ([report10](guided/report10.md)).

## Initiatives

| Initiative | Serves | Status |
| --- | --- | --- |
| [`parity`](parity/initiative.md) | founding goal | closed 2026-11-17: as fast as provari's hand guide, 0.945 ([report5](parity/report5.md)) |
| [`movegen`](movegen/initiative.md) | founding goal | closed 2026-11-20: own move generator, no slowdown, 1.001 ([report13](movegen/report13.md)) |
| [`foundation`](foundation/initiative.md) | all | closed 2026-11-29: configuration, logging, errors, bench v2; search unchanged ([report8](foundation/report8.md)) |
| [`guided`](guided/initiative.md) | `beat-provari` | open: 1.09x (aarch64); kernels 0.734 on four cells; next: tree lever ([report15](guided/report15.md)) |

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
