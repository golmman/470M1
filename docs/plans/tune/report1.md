# Report 1 — T1: the sensitivity probe

**Plan:** [plan1](plan1.md). **Session:** execution, 2026-12-09.
**Elapsed time:** ~1 h 50 min (21:00–22:50 UTC) against the plan's ~4 h;
the runs took 1 h 20 min of it (pool scan 25 min, selection 44 min,
confirmation 5 min).
**Status:** executed; gates 1–7 passed; verdict **GO**: `EF_B` 5 → 8.

## Owner summary

1. **Did it work?** Yes. One of the ten search constants is a real lever.
   With it raised by half, the search examines about a fifth fewer nodes on
   the long positions, on seeds it had never seen.
2. **Where are we?** Headline unchanged at **0.887x** provari's time on one
   thread (`speed` plan 1; target below 1.0x, met). This plan measured
   nodes, not time. If time per node holds, the estimate after adoption is
   about 0.78–0.84x.
3. **Surprise.** The gain is larger than expected: 0.81–0.87 of the nodes
   against the plan's 0.92–0.97. The best value may lie past the one
   probed, because fewer nodes kept coming with each step up.
4. **Needed from you.** One **Direction** question: run the adoption plan
   (`tune` T2) next, before `speed` plan 2 and `proof-db`? I recommend
   **yes**, as one plan. If you say nothing, T2 is planned next.
5. **Next.** Plan T2: make the new value the default, re-read the
   one-thread score, the held-out positions, the guard and the goal score
   on both checkers, and re-record the tree golden.

## Goal and verdict

Goal: say GO, FLAT or ROUGH by the pre-registered rule, from counters only,
on cells we may tune on. Met: **GO**.

- Expected "likely FLAT or ROUGH; GO about one in three; a GO's estimate
  3–8% fewer nodes on the long positions". Got: GO, with **12.8%** fewer
  at selection (score 0.872) and **18.9%** fewer at confirmation (0.811).
- At the plan's spread (standard error ~0.03 over 54 pairs; 0.034 measured
  for this arm) a neutral arm passes both bars about 1 in 13 times over 20
  arms. 0.811 sits about six standard errors below 1.0.

## Gates

| Gate | Rule | Result |
| --- | --- | --- |
| 1 No product change | `git status` only `docs/`, `bench/`, `PROVENANCE.md`; `make test` green | **pass**: 77 Python tests, fmt, clippy, licence |
| 2 Scratch identity | `tune` with no `TUNE_*` `tree-v1` 48/48; `TUNE_NOPE=1`, `TUNE_QUIET=x` exit 2 | **pass** |
| 3 Split | `--seconds` 40 vs 10 identical on `1051`, `dfc0` | **pass**: 6/6 pairs (seeds 1–3) |
| 4 Overrides live | every arm moves the counters on some pair | **pass**: 20/20 |
| 5 Determinism | five base pairs alone = parallel | **pass**: 5/5 |
| 6 Validity | no counted wall stop; ≤ 10% long pairs dropped | **pass**: 0; 4/54 and 3/54 |
| 7 Verdict | selection ≤ 0.95, U ≤ 1.00, ≤ 1 lost cell; confirmation ≤ 0.96, same | **GO**: `EF_B_hi` 0.872 / U 0.795 / 0 lost; 0.811 / U 0.807 / 0 lost |

## Results

Evidence: [`measurements/plan1/`](measurements/plan1/README.md), which has
the per-constant table. In short, selection scores (−50% / +50%):

| Constant | −50% | +50% |
| --- | ---: | ---: |
| `THREAT` | 1.085 | 1.042 |
| `QUIET` | 1.110 | 1.032 |
| `HANGING` | 1.053 | 0.966 |
| `WEAK_THREAT` | 1.032 | 0.979 |
| `EVASIONS` | 1.034 | 0.988 |
| `UNLIKELY` | 1.143 | 0.967 |
| `EF_A` | 1.114 | 1.046 |
| `EF_B` | 1.234 | **0.872** |
| `MAGNITUDE` | 1.285 | 1.163 |
| `EPSILON` | 1.009 | 1.039 |

- **`EF_B` is the lever.** It is one of EF-PN's two weights (`scale` in
  `dfpn/numbers.rs`). At an average position the learned guide multiplies
  the attacker's new moves' proof numbers, and the defender's new replies'
  disproof numbers, by 1 + `EF_B`: 6 shipped, 9 at 8. `EF_A` (11) does the
  other two. At 8, 14 of 17
  long cells read below 1 at selection (`468f` had no pair left). The three
  that rise are `3004` (1.50), `d5fc` (1.14) and `ca6a` (1.09), all
  `best-v1`'s extra strong cells; T2's `best-v1` reading should watch them. The short cells read 0.94 in both
  phases.
- **The rest.** `MAGNITUDE` is worse both ways (1.29 and 1.16), so the
  shipped value sits near a minimum. `EPSILON` is flat (1.01 and 1.04),
  which agrees with the `speed` probe. The other six read 0.97–1.14, inside
  or near the spread. Only `HANGING`, `UNLIKELY` and `WEAK_THREAT` at +50%
  lean below 1, by 2–4%.
- **Pool re-derived.** The plan session's probe of the unscored pool was
  not saved, so `pool/scan.py` repeated it. It gave the same counts: 5 of
  164 at 109–185M evals, 53 of 56 `atomic_solver` wins, 3 FENs illegal,
  6 long cells in U.

## Scope changes

- **Pool scan (Detail).** A one-off `scan.py` was not in the plan's steps.
  The plan session's result had to be repeated because no file held it.
- **Worker sizing (Detail).** The tool ran six workers, not seven: the
  cgroup's 2.1 GB tmpfs counts against its 8 GiB. No run was killed.
- **`decide.py` readings (Detail, fixed before any arm ran).** "Lost runs on
  at most one cell" counts the scored long pairs only. The long set is fixed
  by the selection base. A censored base seed still counts toward a cell's
  length.
- **Glossary.** Two rows added to `bench.md`: search constants, seed.

## Problems, open parts, missing tests

- `468f` is long enough that 280M evals sit at the 40 s wall under load. It
  lost 6 of its 9 pairs to drops (selection 3, confirmation 3). U's long
  group is effectively 5 cells.
- One constant at a time: interactions are unread. `EF_B` 8 is the edge of
  the probed range and the trend is monotone (3: 1.23, 5: 1, 8: 0.87).
- Nodes, not wall. EF-PN's scaling is per child, so time per node should
  hold; T2's wall gate decides.
- `sweep.py` finishes the current parallel phase before it aborts on an
  exit code above 0. For a typo that fails every run, that costs seconds.
- `decide.py` is a one-off and has no unit test; it was checked on a
  synthetic sweep against a hand computation.
- Found in passing: the `PROVENANCE.md` row for `guided` plan 22's
  `lever.patch` sits under "Data pins", not "Copied material". Left for the
  documentation audit.

## Next steps

1. **T2** (on the owner's yes, or by default). `EF_B` = 8 as the compiled
   default, read as the done definition says: `goal-v1` strong vs `m1t`
   against the same session's `close`, held-out, guard, `tree-v1`
   re-recorded, goal score, every claim through both checkers. Its plan
   may also read 10 and 12 on fresh seeds (7–9) with `sweep.py` before it
   picks the value (Detail, T2's plan).
2. Then `speed` plan 2 (accumulator tiles), re-training the profile after
   T2 because the tree moves.
3. `proof-db` after both.
