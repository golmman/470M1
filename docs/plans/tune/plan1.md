# Plan 1 — T1: the sensitivity probe

**Item:** T1 ([initiative](initiative.md)). **Session:** plan 2026-12-09.
**Status:** executed 2026-12-09: **GO**, `EF_B` 5 → 8 (amended 2026-12-09: ε, `PD28`). **Report:** [`report1.md`](report1.md); evidence in [`measurements/plan1/`](measurements/plan1/README.md).

## Goal

Measure, counters only, whether any of the nine inherited starting-number
constants or ε moves the long positions' tree by 5% or more, and say GO, FLAT or
ROUGH by a pre-registered rule. No product code.

**Readback.** Goal: the fastest win prover, twice as fast as provari at its
best. Headline: 0.986x provari's time on one thread (8-core VM); the long
positions read 1.16 = nodes 1.08 × time per node 1.075. This plan does not
move it; it decides whether T2 can.

**Expected.** Likely FLAT or ROUGH; GO about one in three. A GO's estimate:
3–8% fewer nodes on the long positions, about −0.02 to −0.05 on the headline
if time per node holds. Confidence low: the surface was never probed.

## Probes (read-only, 2026-12-09, `close` `a7844942…`)

| Fact | Value |
| --- | --- |
| Pool outside every set | 164 `high200` cells (calibration excluded); 5 proved at seed 0 within 200M evals, at 109–185M |
| `atomic_solver` wins | 56 `Win` fixtures at `14abcf2`, none in `high200`; 53 proved, 52 under 4M evals; 3 smoke FENs illegal |
| Tunable strong | 20 cells strong in every set, held-out in none; 12 long (≥ 4M evals); `best-v1`'s 4 extra at 69–126M evals, 8.9–15.2 s |
| Memory split | `--seconds` 10 and 30 give identical counters (`69b3`, `db6a`); the split holds to 42 s at 192 MB |
| Seeds 1–3 vs 0 | 7 long cells: log spread 0.22; `18985` seed 3 unproved at 200M (>14x) |
| Load | 7 runs at once: 5–7.5M evals/s against ~8.4M alone; one 198M run hit 40 s |

## Design (Detail, recorded)

1. **Cells.** S = the 20 tunable strong cells. U = the 5 pool cells plus
   the 53 `atomic_solver` wins (ids `as-<name>`, Win rows only, illegal
   FENs dropped; a `PROVENANCE.md` row). Written as `runs.cells` files under
   `measurements/plan1/cells/`. Held-out (9) and calibration cells never run.
   A cell is long if the base's median child_evals over seeds 1–3 is ≥ 4M:
   12 in S and 6 in U at seed 0.
2. **Seeds.** Selection 1, 2, 3; confirmation 4, 5, 6. Never seed 0, the
   product's, so the headline's own trees are never seen.
3. **Arms** (one constant each, ±50%, rounded half up):

| Constant | Shipped | −50% | +50% |
| --- | ---: | ---: | ---: |
| `THREAT` | 4 | 2 | 6 |
| `QUIET` | 9 | 5 | 14 |
| `HANGING` | 15 | 8 | 23 |
| `WEAK_THREAT` | 8 | 4 | 12 |
| `EVASIONS` | 8 | 4 | 12 |
| `UNLIKELY` | 2 | 1 | 3 |
| `EF_A` | 10 | 5 | 15 |
| `EF_B` | 5 | 3 | 8 |
| `MAGNITUDE` | 0.25 | 0.125 | 0.375 |
| `EPSILON` (`widen`'s divisor) | 8 | 4 | 12 |

   A value applies everywhere its constant is read, the model's features
   included (`QUIET`); `FITTED_QUIET` stays 16. `EPSILON` is the integer
   divisor in `widen`'s `second / 8`.
4. **Scratch build.** `measurements/plan1/tune.patch`: each constant read
   once per process from `TUNE_<NAME>`, absent = shipped; an unknown
   `TUNE_*` or a malformed value exits 2 before the search. Built with
   `scripts/build_bin.sh tune HEAD <patch>`; never merged.
5. **Runs.** `--seconds 40 --memory 192 --json --threads 1 --seed S
   --evals B`, one process per CPU 1–7 under `taskset`. The base runs at
   B = 280M; an arm at B = min(3 × base child_evals at that seed, 280M).
   The `speed` probe's 7-way batch was killed by the 8 GiB cgroup limit
   and ran clean at 4: the preflight reads `memory.max` and sizes the
   workers to it.
   A run unproved below its budget stopped on the wall: rerun alone; a
   second wall stop drops the (cell, seed) for every arm, listed. Walls are
   recorded, never read.
6. **Tool.** `bench/sweep.py` (`PD22`: no tool runs arms by environment,
   in parallel, counters only; T2 and any later probe reuse it): `--bin`,
   `--arm NAME VAR=VALUE...`, `--cells`, `--seeds`, `--cpus`,
   `--budget-factor`, `--budget-max`, shared args after `--`; base first,
   budgets from it, rule 5's reruns; writes `results.json` and per-arm,
   per-cell node ratios. `runs.prove` gains an `env` argument. Stub tests in
   `test_tools.py`, a README row. It books nothing and decides nothing.
7. **Statistic** (one-off `measurements/plan1/decide.py`, this plan's
   formula). r = arm nodes / base nodes, same cell and seed; an arm unproved
   within its budget is a lost run at r = 3. An arm's score is the geomean
   of r over the long (cell, seed) pairs; also per group (S, U) and over
   the short cells (diagnostic).

## Steps

0. **Preflight (15 min).** `env.json` (`PD19`); `make test`; `close`
   present at `a7844942…`, else rebuilt from `c6bb790` and gate 2 decides.
   A profiled build from `speed` plan 1 has `close`'s counters, so `close`
   stays the reference; the scratch build stays plain.
1. **Cells (15 min).** Design 1, provenance row.
2. **Tool (60 min).** Design 6.
3. **Patch and build (30 min).** Design 4; gates 2–3.
4. **Selection (50 min).** Base + 20 arms × seeds 1–3; gates 4–6.
5. **Confirmation (15 min).** Base + the passing arms × seeds 4–6.
6. **Verdict and report (40 min).** `decide.py`, `report1.md`,
   measurement README, history, dashboard.

## Gates (pre-registered, in order)

1. **No product change.** `git status`: only `docs/`, `bench/` and
   `PROVENANCE.md`. `make test` green. No claim is made, so no veto runs.
2. **Scratch identity.** `tune` with no `TUNE_*`: `identity.py --expect
   golden/tree-v1.json` 48/48; `TUNE_NOPE=1` and `TUNE_QUIET=x` exit 2.
3. **Split.** Base at `--seconds 40` and `10`: identical counters on
   `1051b3d28a27` and `dfc0cc9f9cf8`.
4. **Overrides live.** Every arm's counters differ from the base on at
   least one (cell, seed).
5. **Determinism.** Five base (cell, seed) pairs rerun alone: identical
   counters to the parallel runs.
6. **Validity.** No counted run stopped on the wall. Over 10% of long
   pairs dropped: stop and report.
7. **Verdict.** *Selection pass:* score ≤ 0.95, U ≤ 1.00, lost runs on at
   most one cell. *Confirmation pass* (seeds 4–6): score ≤ 0.96, U ≤ 1.00,
   at most one lost cell. **GO** if an arm passes both; **FLAT** if none
   passes selection and every score lies in [0.95, 1.05]; else **ROUGH**.
   At spread 0.22 over 54 pairs (standard error ~0.03), a neutral arm
   reaches GO about 1 in 13 times over 20 arms; a true 0.93 about 2 in 3.

**Effort** ~4 h. Overrun: cut the short U cells from confirmation; never
gates 2–7.

## Owner question

None. A GO's report asks whether T2 runs before `proof-db`; the
recommendation will be yes, as one plan.

## Risks and non-goals

The initiative's, plus: no wall reading, no ledger row, no claim. Blind
spots: one constant at a time misses interactions (T3); ±50% may straddle
a narrow optimum; nodes are not wall, and an arm that moves work into the
guide can cost time per node (T2 reads wall); U's long group is 6 cells.
