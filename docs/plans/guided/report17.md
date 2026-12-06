# Report 17 — `G8`: the 144 MB table

**Plan:** [`plan17.md`](plan17.md) (`G8`, the table-size lever). **Session:**
execution, 2026-12-06. **Elapsed time:** ~45 min, including both builds, the
forced-table sweep, two A/B passes, the budget/determinism probes and the
full test suite. **Status:** executed on aarch64; **not adopted**; no ledger
row.

## Owner summary

1. **Did it work?** No. A 144 MB table is about 3% faster on searches of
   0.3 s or more, but it is slower on the sub-0.2 s cells; the strong 20 is
   neutral and the hand guard is worse.
2. **Where are we?** **1.07x** provari's time on one thread, 19/20 proved,
   target below 1.0x — unchanged, because no table row was booked.
3. **Surprise.** The lever's node win is real (`1afa` −21%) but a fixed cost
   on very short searches cancels it: the strong 20 reads 1.0049 while its
   cells of 0.3 s or more read 0.9697.
4. **Needed from you.** Nothing now. The table question is answered: a table
   change may use a wall/claims guard, but this table size does not pass it.
5. **Next.** If nothing, the table lever waits for a plan that removes the
   short-search cost; the learned guide's next lever comes from the profile,
   not from a bigger table.

## Goal and verdict

Goal: at 192 MB / 10 s, give the table 144 MB instead of 128, and adopt it
only if the `goal-v1` strong 20 improves against a same-session 128 MB
baseline with coverage no lower, every claim accepted and held-out no worse;
also replace the hand guard's identity clause with wall/claims on a yes.
**Not met.** Gate 6 (keep rule `<= 0.99`) reads **1.0049**, and the guard
reads **1.0654** (gate 8 `<= 1.05`). The split is reverted; the code change
shipped is the two tests below. The owner's yes to the wall/claims guard is
recorded as [`PD21`](../../decisions.md#pd21--table-size-and-the-hand-guard).

## Results

Evidence: [`measurements/plan17/`](measurements/plan17/README.md); host,
binaries, plan values and digests in `env.json`.

- **Probe** (`table_sweep.json`). Forced table 128/144/160/176 MB, one run per
  cell, memo off. Model four cells: 144 is **0.9264** of 128 (0.974 / 0.795 /
  1.006 / 0.945 on `18985` / `1afa` / `db6a` / `core`); `1afa` falls 2.396M ->
  1.884M nodes, `18985` moves by two nodes. Hand three cells: 144 is
  **1.0418** (`1eb` 0.991, `core` 1.102, `db6a` 1.035); `db6a` moves 3.553M
  -> 3.670M nodes. The probe clears its "144 at least as fast on four cells"
  stop and predicts the hand tree change.
- **Implementation.** `split` from 128 MB up: the table takes the largest
  16 MB multiple at most `min(3/4 memory, memory - proofs_needed)`, the proofs
  and then the memo take the rest. `plan(192, 15, None) = 144/47/1`,
  `plan(192, 45, None) = 144/47/1`, `plan(192, 90, None) = 96/95/1`,
  `plan(128, 15, None) = 96/31/1`; below 128 MB the old power-of-two split
  stands (64/10 -> 32/31/1, 16/1 -> 8/7/1).
- **Four-cell wall** (`wall/`). Baseline against candidate, 3 interleaved
  repeats: factors 0.9994 / **0.7897** / 1.0037 / 0.998 (`18985` / `1afa` /
  `db6a` / `core`), geomean **0.9429**, coverage 4/4. `1afa` moves 2.396M ->
  1.884M nodes; the others keep their counters (bar `18985`'s two nodes).
- **Keep rule** (`strong-baseline/`). `goal-v1` strong 20, 3 interleaved
  repeats, baseline against candidate: **1.0049** over the 16 stable claimed
  cells; 3 unstable (`1eb`, `4610`, `e026`) and `1051` censored on the
  baseline. Coverage: the baseline proves 19/20, the candidate **20/20** —
  `1051` moves from censored to a 9.30 s win. On cells of 0.3 s or more the
  ratio is **0.9697** (12 cells); the sub-0.2 s cells read 1.16-1.30 with
  identical counters, so the loss is per-node or first-touch cost, not work.
  Tree moved on `1afa` (−21%), `8896` (−8%), `dfc0` (−6%), `c2bf` (−1%),
  `8ac` (+0.1%), `b9a` (+2.4%) and by one or two nodes on three others.
- **Guard** (`guard-ab/`). `--guide hand`, 3 cells, baseline against
  candidate: geomean **1.0654** — `1eb` 1.1605, `core` 1.0096, `db6a` 1.0321;
  `db6a` nodes 3.553M -> 3.670M, `core` and `1eb` identical. The wall/claims
  guard granted in `PD21` catches the regression, so the table is not
  adopted.
- **Budgets** (`gate2.json`). 192/10, 192/30, 192/60, 128/10, 64/10 and 16/1
  all allocate and find the `core` win; no panic. A proof need beyond the
  memory (`128 MB`, 1000 MB needed) leaves the table empty and keeps the
  total at 128 MB.
- **Determinism** (`determinism.json`). Three repeats of completed one-thread
  searches on `core` and `18985` with logging and a proof, candidate build
  at 144 MB: identical `nodes`, `child_evals`, `expansions`, mate and seed.
- **Tests.** `make test`, `make test-full` (including the ignored
  three-cell 10 s proof test on the 144 MB build) and `make veto` passed.
- **Table index.** A 144 MB table allocates without panic and uses the
  multiply-shift index (`turn = 0`, `a_144_megabyte_table_allocates_by_multiply_shift`).

## Scope changes and problems

- **Not adopted (Detail).** Gate 6 failed, so the plan's step 5 row,
  held-out and ledger row were not run; its step 6 report is this file. The
  144 MB split is not in the shipped tree. The tests added for gates 2 and 3
  are kept: the budget cases at 128 MB and beyond and the non-power-of-two
  table allocation are useful without the lever.
- **Probe timing (Detail).** The forced sweep ran after the product build,
  not before it as the plan's step order says; both are the same session and
  the product A/B is the decision, so the order did not gate anything.
- **Short-cell cost is measured, not explained (Detail).** The sub-0.2 s
  cells lose 16-30 ms with identical counters. Allocation of the extra
  16 MB is not the whole story because the total table + proof share is
  nearly constant; the next plan must profile it (first-touch pages,
  huge-page coverage, or the non-power-of-two index) before retrying.

## Blind spots

- One aarch64 host; the sign may differ on x86 and non-`dotprod` aarch64.
- The strong set's sub-0.2 s cells are at the instrument's edge; three
  unstable cells and one baseline-censored cell carry no factor.
- No provari row was measured after gate 6 failed, so this report does not
  state a new headline. The measured A/B ratio is the pre-registered
  decision.
- The forced sweep is a diagnostic build with `--memo 0`, not the product
  path.

## Missing tests

- No test pins the short-search cost; it is a measurement, not an invariant.
- The table-size rule is not kept, so no plan-value test remains for it.

## Next steps

1. Profile the 16-30 ms short-search loss (page faults, THP coverage, index)
   before any retry of a larger table.
2. If it can be removed cheaply, a table plan may reuse `PD21`'s wall/claims
   guard and this measurement's A/B as its baseline.
3. Otherwise the next `G8` lever comes from the profile of the learned
   guide, not from the table.