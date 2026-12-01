# Report 7 — `G10`: the scoreboard and best against best

**Plan:** [`plan7.md`](plan7.md) (`G10`). **Session:** documentation,
2026-12-01. **Elapsed time:** ~25 min. **Status:** executed. All five gates
passed. No code, set, driver or measurement file changed; no ledger row or
footnote was edited.

## Goal and verdict

The plan recorded the owner's 2026-12-01 decisions and made progress readable
in one table: the product compares **best provari with best `470MI`** on one
host and session under shared limits; there are two scores — single-thread
(`beat-provari`, `< 1.0`) and multi-thread (the goal, `<= 0.5`); a milestone
counts only with default settings; and the reference stays provari `v0.5.0`.

**Met.** `PD16` and `PD17` are in the index and as entries; `PD1`, `PD12`
and `PD13` carry append-only amendment lines; `product.md` states the new
goal, reference, fairness, scores and milestone; `bench.md` opens with the
scoreboard and gains `goal-v1`/`best-v1` column notes, the frozen oracle and
one History entry; `guided/initiative.md` gains `G10`–`G12`, the `G11`
default switch and the updated done definition; `plans/README.md` stays one
line per initiative.

## Evidence

All changes are in five documents; `git status` shows nothing else.

| File | Result |
| --- | --- |
| [`docs/decisions.md`](../../decisions.md) | `PD16`, `PD17` index rows and entries; `PD1`/`PD13` "Amended by `PD16`"; `PD12` "Re-pin plan superseded by `PD17`" |
| [`docs/product.md`](../../product.md) | multi-thread goal `<= 0.5`; reference `v0.5.0` at its best configuration (`PD16`/`PD17`); fairness by shared limits; Scores term; `beat-provari` is the single-thread score with defaults; goal-change row |
| [`docs/bench.md`](../../bench.md) | `## Scoreboard` before the columns, with six lines and targets; `goal-v1` names the single-thread reference; new `best-v1` row; oracle frozen; `N` rule superseded; History entry |
| [`docs/plans/guided/initiative.md`](initiative.md) | goal ends with the default switch (`G11`); done items 2/4 amended, new item 8 `G11`, Closure 9; non-goals; items `G10`/`G11`/`G12`; history row |
| [`docs/plans/README.md`](../README.md) | `guided` status line adds "plan7: `PD16`/`PD17`, scoreboard"; milestone map names `G11`/`G12`/`PD17` |

Scoreboard values were copied from their sources, not re-derived:

| Scoreboard line | Source | Value |
| --- | --- | --- |
| single-thread, defaults | foundation plan1 footnote, goal distance | **2.971**, 9/20 vs 20/20 |
| ↳ opt-in stack | guided plan1 footnote, goal distance | **3.430**, 19/20 vs 20/20 |
| `guided` step | guided plan4 row | **1.592**, 19/20 vs 20/20 |
| held-out | guided plan4 footnote (target 1.592 + 0.15) | **1.461**, 5/5 |
| guard | guided plan4 footnote | **1.006**, 3/3 vs 3/3 |
| multi-thread | `G12` not run | not measured |

## Gates

1. **Docs only. Passed.** `git status --short` lists only `docs/bench.md`,
   `docs/decisions.md`, `docs/plans/README.md`,
   `docs/plans/guided/initiative.md`, `docs/plans/guided/report7.md` and
   `docs/product.md`. No code, bench set, driver or measurement file changed.
2. **Numbers traced. Passed.** Every scoreboard value equals its source row
   or footnote (table above); no ledger row or footnote is edited. The
   multi-thread line is explicitly "not measured".
3. **Consistency. Passed.** `PD16`/`PD17` appear in both the index and as
   entries; `PD1`, `PD12` and `PD13` carry the required append-only markers;
   all relative links and heading anchors in the five touched documents
   resolve (checked by script); no reference-pin text outside historical
   rows now promises a re-pin.
4. **Budgets. Mixed.** `product.md` is **5,208 B** (`<= 8 KB`). `decisions.md`
   is **11,338 B** (from 9,149 B), **over the 8 KB budget by 3,954 B**; it is
   reported here for the documentation audit, and no old entry was trimmed.
   `guided/initiative.md` is **10,244 B**, also over 8 KB (it was 9,203 B
   before; it is not a standing doc and the new items are the growth).
   `plans/README.md` status entries remain one line each.
5. **`make test` green. Passed.** `cargo fmt --check`, `clippy -D warnings`,
   the workspace tests and the bench driver unit tests all succeed.

## Scope changes and problems

- **Added a `## Pins` heading** above the pin table in `bench.md`. The
  existing `#pins` link in "Names and ids" did not resolve before this
  session; gate 3 requires anchors to resolve, and the heading is the
  smallest fix. No table content changed.
- **Updated the `plans/README.md` milestone map** beyond the one status line
  the plan names. Its `beat-provari` row still promised a `PD12` re-pin and
  did not mention the default switch; leaving it would fail gate 3's
  "touched docs agree". It now names `G11`, `G12` (`PD16`) and `PD17`.
- **`decisions.md` budget breach.** The two new entries are ~2.1 KB; the
  file was already over budget (9,149 B). The documentation audit should
  decide whether to split product decisions from carried-forward ones rather
  than trim dated resolutions.

## Missing tests

None. This session changes documentation only; `make test` exercises the
existing format, checker, licence and driver gates. The scoreboard has no
executable test: gate 2 is the manual trace, and its update rule stays a
documentation-audit check.

## Open parts and next steps

- `G11` (default switch) and `G12` (best provari, plan 8) are planned but not
  executed; the multi-thread scoreboard line stays "not measured" until
  `G12`, and `beat-provari` remains 2.971 with defaults.
- The documentation audit owns the `decisions.md` budget and the
  `guided/initiative.md` size.
- Option 1 (next session): execute `G11` — make `--guide model` the default
  without changing `--guide hand`, move the default-counter fixtures, and
  re-read the single-thread score.
- Option 2: execute plan 8 (`G12`), owner-triggered, to pick best provari and
  record the first multi-thread row.
- Option 3: run the documentation audit now, closing the budget findings.