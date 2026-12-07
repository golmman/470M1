# Report 22 — `G8`: L4, why our search settles on longer mates

**Plan:** [plan22](plan22.md). **Session:** execution, 2026-12-07. **Elapsed time:** ~4.5 h: setup and the
oracle 0.5 h, the source diff 0.5 h, the tree diffs and the simulation hunt
2 h, the lever and its A/B 1 h, the docs 0.5 h. **Status:** executed; the explanation is the product, the lever missed
its pre-registered bar and was reverted; no product change, no row.

## Owner summary

1. **Did it work?** Partly. We can say in code why our first proof is longer;
   the one lever that explanation named made the search slower and was
   reverted.
2. **Where are we?** **1.0477x** provari's time on one thread, 20/20 proved,
   unchanged; target below 1.0x.
3. **Surprise.** The two searches are the same algorithm with the same
   numbers: they agree for thousands of search steps and first differ only where
   two moves are exactly tied. Our first proof is also far from the shortest
   one the same search can find (29–37 moves against 14–17).
4. **Needed from you.** Nothing.
5. **Next.** Plan 23 (the 144 MB table retry under the plan17 guard); the open
   L4 idea is a first pass with a length cap, measured in its own plan.

## Goal and verdict

1. **Explain in code terms** why our first proof is longer on the four longer
   cells: **met**. The policy matches the pin; the searches are identical up
   to an exact tie, which `combine` leaves to the move generator's order; the
   order difference is the cause, and a second order-dependent step (a Kawano
   simulation) decides what is recorded next. Evidence:
   [measurements](measurements/plan22/README.md).
2. **Turn it into one lever in the model path**: **built and measured, not
   adopted**. A `Guide::order` hook, default no-op, with the pin's generation
   order for `ModelGuide`; the strong-20 A/B reads **1.0907** against the
   `<= 0.995` bar, so the hook and its test were reverted. The plan's
   Decisions branch applies: no prototype reproduces the reference's proofs.
3. **Measure it**: **met**. Four cells' lengths and wall, the strong-20 A/B
   with `ab.py`, and the shorter-proof ceiling.

## Gates

| # | Gate | Reading | Verdict |
| --- | --- | --- | --- |
| 1 | Owner answer | plan 22 recorded, no new question; silence ran the Decisions branch | pass |
| 2 | Correctness | the four cells' `.pvr` are byte-identical to plan 20's and pass `470MI check` **and** `provari check` (4/4, 8/8); the reference's four proofs pass `provari check` too | pass |
| 3 | Tests | `make test`, `make test-full` and `make veto` green; the hook's default test was written with the lever and removed with it, since no hook ships | pass |
| 4 | Policy diff complete | every behaviour has a verdict with both `file:line`, or "identical": constants, `widen`/`share`, `combine`, group delay, `scale`, `step`, features, grade, recording | pass |
| 5 | Explanation | per FEN: the first child, its number, `fresh`, the class, and the reference's move and length beside it; the first divergence is an exact tie on every cell | pass |
| 6 | Keep rule | lever/base strong-20 **1.0907** (`<= 0.995` required), 20/20 found, no unstable cell, hand counters and `.pvr` identical; gate 5 supports the explanation, not the lever | **miss** |
| 7 | Rows | none: a miss books no row; no goal, matched, held-out or guard row | n/a |
| 8 | Docs | every figure is in `measurements/plan22/`; the source-reading provenance is stated | pass |

## The explanation

**The policy is the pin's.** Constants, `widen`/`share`, `scale`, `step`, the
15 features, the grade path and `combine`'s order all match provari `v0.5.0`
`b87d179` line for line; the only `combine` difference, a seed tie-break, is
inert at seed 0. H1 (an older policy) is dead on the model path.

**The searches are identical up to an exact tie.** On the four divergence
positions each child's numbers, `fresh` bit and step are equal move for move.
On the four cell roots, the expansion sequences agree until one position where
the best and second-best deciding numbers are equal and both histories are 0;
there `combine` falls to the child's index, i.e. `pos.pseudo_legal()`'s order.
`atomic-movegen` emits pawn moves per pawn (single, promotions, double,
captures, en passant); the pin emits en passant, west captures, east captures,
singles, doubles, then the pieces. Ours picks `a2a4` where the pin picks
`b2b3` in three cells; `dfc0`'s tie is a defender's captures (`c6d5` against
`e6d5`). H2 is the class, but the term that decides is the child order, not
history; H3 is not the first cause.

**The next difference is a simulation.** With the order aligned, the two
searches agree for 6,224 `combine` steps at the `889` root; the next difference is
a proof: we prove the child after `c7d6` by a Kawano replay (length 2) and
keep it, while the pin expands it and keeps a mate in one (length 1). The
replay walks the defence list in the same move order and spends a fixed
16-position budget, so the order decides what it proves and how long the
proof is. The recording policy itself matches.

**The first proof is not the shortest.** The existing `shorten` loop, run
behind a temporary flag, takes `61e7` from 29 to 25 in 1.4 s and to 14 by
58 s, `889` from 31 to 24 in 3.1 s and to 16 by 3.4 s, `c2bf` from 37 to 35 in
5.1 s and to 14 by 18 s, `dfc0` from 34 to 30 in 2.9 s and to 17 by 23 s; none
is proven shortest in 60 s. Length is an ordering artifact, not a quality
measure — and the reference's 25/24/36/32 is not shortest either.

## The lever and its measurement

The lever is a `Guide::order` hook (default no-op, so `Hand` and `NoGuide`
keep their trees) whose `ModelGuide` implementation sorts the children into
the pin's generation order. `ab.py`, base vs lever, `goal-v1` strong-20, 5
interleaved repeats, cap 10 s, 192 MB, CPU 1:

| Reading | Value |
| --- | --- |
| lever / base geomean | **1.0907** (bar `<= 0.995`) |
| coverage | 20/20 both sides, every repeat found |
| unstable cells | none (largest base spread 15.9%) |
| counters identical | 2/20 (`ae87` 1.0390, `e026` 1.0227: the sort's cost alone) |

The four longer cells: `61e7` 29 → 26 (1.0169), `889` 31 → 28 (0.9286),
`c2bf` 37 → 43 (1.1139), `dfc0` 34 → 37 (1.0570). Two shorter, two longer,
three of four slower: the hook does not reproduce the reference's proofs, and
the sort costs 2–4% of the wall even where it changes no tree. The hand tree is
unchanged (base vs lever `core`/`18985`, identical counters and proof bytes).

## Scope changes

None. The probe patches (`DUMP_ROOT`, `DUMP_TREE`, `SHORTEN`) and the lever
are measurement records under `measurements/plan22/` (`probe.patch`,
`lever.patch`); the product source is HEAD, byte-for-byte. The lever's
`order.rs` fragment carries a provenance line and a `PROVENANCE.md` row marked
"measurement record only, not shipped".

## Problems

- The first lever build was wrong: it re-sorted the whole children list after
  the plain group opened, which broke the group's `children[first..]`
  partition and corrupted the stored group numbers. The tree diff caught it
  (the second build's first difference moved from line 22 to line 6,225);
  fixed before any measurement. The corrected lever still missed.
- The divergence tool's four FENs, run fresh, choose the same first child on
  both sides, so the plan's "one run per FEN" prototype cannot show the
  divergence; the search-level tree diff is the instrument that does. Recorded
  as a finding, not a defect.
- The host has no hardware `perf` events, so the lever's sort cost is read
  from the two unchanged-counter cells' wall, not from instructions.

## Open parts and missing tests

- The simulation's defence order is the second named difference; aligning it
  for the model path is untested. It would still pay the order's per-node
  cost, so its bar must include that.
- A cold bounded first pass (the plan's lever C) is untested: the `shorten`
  readings start from the unbounded search's table, so they are a ceiling,
  not a cold-pass cost.
- No instruction counter and no host probe tool; the next plan that needs one
  promotes it (`PD22`).
- No test ships with a reverted lever; the hand-identity check is the evidence
  that the default hook left `Hand`/`NoGuide` alone.

## Next steps

1. Plan 23 (`G8`, L5): the 144 MB table retry under `PD21`'s wall/claims
   guard, as plan 18 left it (0.9901 strong, 1.0178 guard, over its 0.99 bar).
2. An L4 follow-up, its own plan: a cold bounded first pass at a length below
   our usual first win, with the failed pass's cost and the cap in the gate;
   optionally the simulation's order beside it, measured together because
   both are per-node costs.
3. The 0.9879 census reading (both classes' excess removed) stays the size of
   the L4 prize; this plan shows the excess is tie-order luck, not a policy
   bug, so a lever must buy shorter proofs without paying more per node.
