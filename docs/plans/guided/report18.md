# Report 18 — `G8`: the 144 MB table retry

**Plan:** [plan18](plan18.md). **Session:** execution, 2026-12-06. **Elapsed
time:** ~1.5 h, including the two bundled builds, the budget and determinism
probes, the three five-repeat A/B runs, `make test`, `make test-full` and the
veto. **Status:** gate 6 failed by 0.0001; not adopted, no ledger row, the
product split stays 128 MB.

## Owner summary

1. **Did it work?** No, just barely. The 144 MB table is about 1% faster on
   the strong 20, but the pre-registered bar was 0.99 and it read 0.9901.
2. **Where are we?** **1.07x** provari's time on one thread, 19/20 proved,
   target below 1.0x — unchanged, because no row was booked.
3. **Surprise.** The 0.978 that justified the retry was the binary's internal
   timer, not the wall clock the ledger uses; on the wall the same A/B reads
   0.9901, and one 0.09 s position is bimodal (+40-55 ms on two of five runs).
4. **Needed from you.** Nothing. The gate answered itself; the lever waits.
5. **Next.** Nothing moves until a new plan. The short-search stall is the
   named mechanism to fix; another lever is the alternative.

## Goal and verdict

Goal: re-apply the 16 MB split (144/47/1), adopt it only if the `goal-v1`
strong 20 improve by the pre-registered 1% against a same-session 128 MB
baseline, coverage does not fall, every claim passes both checkers, held-out
does not regress and the hand guard holds `PD21`'s wall/claims rule, then
book one row. **Not met: gate 6 fails.** The strong-20 wall ratio is
**0.9901**, over `<= 0.99`; everything else held (coverage 20/20 vs 19/20,
claims 14/14, held-out 0.9981, guard 1.0178). Evidence:
[`measurements/plan18/`](measurements/plan18/README.md); host, hashes and
plan values in `env.json`.

## Results

- **Strong A/B** (`strong/`). Baseline `df4b8e2b…` vs candidate `7e69306e…`,
  `goal-v1` strong 20, 5 interleaved repeats, wall. **0.9901**, 14 claimed,
  5 unstable (all sub-0.2 s), 1 censored (`1051`, the baseline misses it and
  the candidate proves it in 9.46 s). Candidate coverage 20/20, baseline
  19/20. Every one of the 14 claims was accepted by `470MI check` and
  `provari check`.
- **The same rows, other instruments** (`strong/results.json`). The binary's
  internal `ms` gives **0.9855**; without the 0.09 s `4445` cell the wall
  geomean is 0.9716. Neither is the pre-registered rule, and neither books a
  row.
- **Held-out** (`held-out/`). The fixed 5, measured after strong, 5 repeats:
  **0.9981** over 3 claimed (2 unstable), found 5/5, delta **+0.0080** against
  strong, claims 3/3. No regression, but no gain either: the held-out cells
  are neutral.
- **Guard** (`guard/`). `--guide hand`, baseline vs candidate, 5 repeats:
  **1.0178** over 2 claimed (`1eb` unstable), found 3/3, claims 2/2;
  `db6a` 1.0345, `core` 1.0014. Inside `PD21`'s 1.05, as report17a
  predicted.
- **Budgets** (`gate2.json`). 192/10, 192/30, 192/60, 128/10, 64/10, 16/1
  all allocate and find the win; the unit tests pinned the plan values
  (144/47/1, 96/95/1, 96/31/1, 32/31/1, 8/7/1).
- **Determinism** (`determinism.json`). Three repeats of model `core` and
  `18985` and hand `core`/`1eb`/`db6a` at 144 MB give identical `nodes`,
  `child_evals`, `expansions`, mate and seed, identical `.pvr` bytes, and a
  plain run without `-v` or a proof matches them.
- **Tests.** `make test`, `make test-full` (slow tests, `unsafe-feature`,
  veto) green on the candidate tree; no new dependency, no `unsafe`.

## Mechanism

The tree win is real where the search is long: `1afa` 5.457 -> 4.347 s
(0.7967, nodes 2.396M -> 1.884M), `889` 0.9177, `dfc0` 0.9494, `c2bf` 0.9759.
The short cells pay a fixed cost instead: `4445` reads base
`[0.0908 … 0.0916]` against candidate `[0.1537, 0.1127, 0.1123, 0.1151,
0.1527]` s (factor 1.2662) with identical counters and an internal `ms` of
78 against 92, two runs at 134/135 ms. The same occasional 40-55 ms stall
shows on `461` (one 0.2318 s run) and `ae` (one 0.0887 s run). Since the
counters are equal, this is not steady-state work; it is a fixed cost the
non-power-of-two table sometimes pays. That one cell is the whole gate
margin.

**The retry's premise was measured with a different ruler.** plan17a's
`ab_rerun.py` folds the binary's `ms`; the ledger and the driver fold
process wall. On this session's rows the two read 0.9855 and 0.9901. The
lever is positive on the wall too, but not by the pre-registered 1%. The
plan's expectation (1.0698 × 0.9776 ≈ 1.045) does not follow from a wall
ratio of 0.9901; it would have been ~1.059.

## Scope changes and problems

- **No product change (Detail).** The split was implemented, measured and
  reverted to 128 MB after gate 6 failed. The shipped tree is HEAD; its
  tests already pin 192/10, 192/30, 192/60, 128/10, 64/10, 16/1, 127/10 and
  the budget cases, so nothing was kept from the rejected rule.
- **Held-out and guard were run as diagnostics (Detail).** The plan's order
  stops at gate 6; both are cheap and make the mechanism report complete.
  They book nothing and are not gates.
- **The gate is a knife edge (Detail).** 0.9901 against 0.99 is 0.0001, well
  inside the sub-0.2 s cells' noise. The rule is pre-registered and is not
  re-read here; report17a's next step 3 says not to chase a third reading of
  the same lever.

## Blind spots

- One aarch64 host; the table's sign may differ on x86 and non-`dotprod`
  aarch64 (`PD19`).
- The short-search stall is measured, not profiled. Its cause (huge pages,
  first touch, or the non-power-of-two index) is open.
- Five repeats on sub-0.2 s cells remain at the instrument's edge; `4445`'s
  candidate walls are bimodal.

## Missing tests

None for the shipped tree: it is HEAD and its tests pass. The rejected rule's
tests went with it; the budget invariant and the 144 MB table-index test are
already in HEAD.

## Next steps

1. Profile the short-search stall at 144 MB (`4445`, `461`, `ae`): sample
   huge-page coverage per run and split the internal `ms` from allocation
   and first touch. If the stall is the table's 16 MB base-page remainder,
   a huge-page or 128+16 reservation fixes it and the same A/B can be
   re-read once.
2. Alternatively, treat the table lever as ~1% and move to another lever;
   do not re-run the same gate unchanged.
3. If the stall is fixed, the retry is the same plan with the same gates,
   plus a guard that the bimodality is gone.

## Files

- [`measurements/plan18/`](measurements/plan18/README.md): env, gate2,
  determinism, strong, held-out, guard.
- `docs/decisions.md` `PD21` amendment; `initiative.md` history; the
  dashboard status line and open question.
