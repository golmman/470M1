# Report 22a — `G9`: `guided` closes; the one-thread gap moves to `solo`

**Plan:** none; the closure session after [plan22](plan22.md), on the owner's
answer to question 4 ([`PD26`](../../decisions.md#pd26--close-guided-open-solo)).
**Session:** documentation, 2026-12-08. **Elapsed time:** ~1 h, one sitting.
**Status:** `guided` closed, its goal partly met; no product code, no row.

## Owner summary

1. **Did it work?** Partly. `470MI` now uses provari's learned guide by
   default and searches as provari does, but it is still slower on one
   thread, so the milestone moves on to a new initiative.
2. **Where are we?** One thread: **1.083x** provari's time, unchanged
   (target below 1.0x). All cores: 0.245x, the goal still met.
3. **Surprise.** Read from rows already on file, the long positions are 1.14x
   on all three machines, and half of that is time per node, which we had
   called close to provari's.
4. **Needed from you.** Nothing new; question 5 (the short/long split) stays
   open with its default, yes.
5. **Next.** `solo` plan 1: a cost table of both programs on one machine,
   before any lever is chosen.

## Goal and verdict

`guided` set out to adopt provari `v0.5.0`'s learned guide, make it the
default, and then close the remaining gap with a lever of its own until the
single-thread and matched scores read below 1.0. The first two parts are
done; the third is not. The single-thread score went from 2.837 (plan 8, the
learned guide opt-in) to **1.0477** at parking (plan 20, macOS VM) and reads
**1.0828** on today's 8-core VM with the same program.

| # | Done-definition item | State |
| --- | --- | --- |
| 1 | Licence and data | met: provenance rows, digests, licence gate green |
| 2 | Opt-in guide, hand path identical | met; now the default (item 8) |
| 3 | `matched-v1` `< 1.0` | **open**: 1.0374 (parallel plan 2, 4-core VM) |
| 4 | `goal-v1` at one thread `< 1.0` | **open**: 1.0828 (parallel plan 3, 8-core VM) |
| 5 | Held-out | met at the latest row: 0.9912, 5/5 |
| 6 | Guard `<= 1.05` | met: 0.9427 |
| 7 | Determinism | met: `tree-v1` 48/48, repeats identical |
| 8 | Default switch (`G11`) | met (plan 9) |
| 9 | Closure | this report, [audit8](../../audits/audit8.md), the status line |

Items 3 and 4 are the `beat-provari` milestone and move to
[`solo`](../solo/initiative.md) unchanged. The ruler, the sets and the goal do
not change; no goal-change row.

## What `guided` delivered

Adopted: the bit-exact port (plan 1), the crate names (plan 2), the default
switch (plan 9), provari's AVX2 kernels (plan 11) and NEON twins (plan 15),
the memo (plans 14, 16), two rules-path caches (plan 13), the lazily mapped
table and proof pages (plan 20), the five measuring tools (plan 21).
Measured and not adopted: grading (plans 3, 6), the child-scan rewrites
(plan 5), the 144 MB and 16 MB table splits (plans 17, 17a, 18), the move
order hook (plan 22). Diagnoses: plans 10, 12, 19, 21, 22.

## The gap at closure

Evidence: [`measurements/plan22a/`](measurements/plan22a/README.md), from
the booked single-thread rows of three machines, no new run. Each binary
reports its own search time (`ms`); the per-node column is search time per
node, ours over provari's.

| 12 long positions (0.5 s or more) | Score | Node ratio | Time per node |
| --- | ---: | ---: | ---: |
| 8-core VM (parallel plan 3) | 1.1396 | 1.0628 | 1.0727 |
| 4-core VM (parallel plan 2) | 1.1442 | 1.0628 | 1.0793 |
| macOS VM (guided plan 20, 11 cells) | 1.1420 | 1.0804 | 1.0581 |

- The node ratio is the tie-break excess plan 22 explained; the per-node
  excess is above 1.02 on 11 of the 12 long cells on the 8-core VM, so it is
  broad, not a few cells.
- The initiative text said per-node work was close to provari's (report
  12, x86, two machines ago). On the long positions it is not.
- Outside the search (wall minus its own `ms`), provari spent about 16–17 ms
  per run on the 4-core VM and we about 12–13 ms; on the 8-core VM both
  spend about 11 ms. That is report 3's short-position move: our 4 ms lead
  is gone, and there is no provari lead to win back, only a shared fixed
  cost. This assumes both binaries start their timer at a comparable point;
  `solo` plan 1 checks it.
- The `PD23` re-entry bar (0.95 on the strong A/B) crossed 1.0 from 1.0477;
  from 1.0828 it reaches about 1.03. It no longer finishes the milestone
  alone, so it becomes one candidate lever in `solo`.

## Scope changes (Detail)

- The closure cites [audit5](../../audits/audit5.md) (code) and
  [audit6](../../audits/audit6.md) (documentation), run earlier today on the
  same tree, and runs only the workflow audit, as the owner agreed (`PD26`).
- `bench/decompose.py` is new (tested, `PD22`): it splits a booked row into
  node ratio and time per node by band, and produced the table above.

## Open parts

- L5 (table size) and the `18985` one-thread detour (`PD24`) are not
  carried as items; `solo`'s cost table decides whether they return.
- The kernels and the memo were never measured on x86 without AVX2 or on
  aarch64 without `dotprod`.

## Next steps

1. `solo` plan 1, the cost table ([initiative](../solo/initiative.md)).
2. Question 5 (short/long split), default yes from `solo` plan 1.
