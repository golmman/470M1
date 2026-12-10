# Initiative: `tune` — the search's inherited constants

**Serves:** the one-thread margin, before `proof-db`
([`PD27`](../../decisions.md#pd27--tune-before-proof-db)).
**Opened:** 2026-12-09. **Status:** closed 2026-12-10 **met**; T1 GO ([report1](report1.md)), T2 adopted `EF_B` 5 → 8 ([report2](report2.md)), T4 closure ([report3](report3.md)).

## Goal

Find out whether the starting-number constants our search inherited from
provari, and the 1+ε rule's ε, are a lever, and if one is, adopt a value that lowers the
single-thread score with `470MI` defaults.

## Evidence at opening

- Our default search is provari `v0.5.0`'s up to exact ties
  ([guided plan 22](../guided/measurements/plan22/README.md)): the nine
  constants in `dfpn/numbers.rs` (`THREAT`, `QUIET`, `HANGING`,
  `WEAK_THREAT`, `EVASIONS`, `UNLIKELY`, `EF_A`, `EF_B`, `MAGNITUDE`) are
  provari's, never fitted to our tree; so is ε, the divisor 8 in `widen`
  (`PD28`). They are the one lever that can make
  our tree smaller than provari's by design instead of by tie luck.
- Tie luck alone moves the long positions' node ratio from 0.66 to 1.31
  (solo plan 5's row); a gain must clear that.
- `atomic_solver`'s `tune` (pin `14abcf2`) shipped only an optimizer
  interface: its tuned set was never adopted or read on held-out cells, and
  its hand sweep (`lean` plan 10) found aggregate winners that each lost a
  case. `ideas.md` §5b's surface, the hand evaluation, now only drives the
  guard.

## Done definition

1. **Probe verdict** (T1): GO, FLAT or ROUGH by plan 1's pre-registered
   rule, with the per-constant table.
2. **Adoption** (T2, only on GO): with the adopted value, `goal-v1` strong
   vs `m1t` at `--threads 1` below the same session's `close` reading,
   coverage `>=` the reference's, every claim accepted by both checkers;
   held-out no more than 0.15 above strong; guard `<= 1.05`; `tree-v1`
   re-recorded; the goal score re-read `<= 0.5`.
3. **Closure** (T4): report, the three audits, status, ledger rows if T2 ran.

FLAT or ROUGH closes `tune` after its report; `proof-db` follows.

## Non-goals

Model or network weights (a refit is its own initiative), `DECISIVE`,
`FITTED_QUIET`, grading, threads; exposing the constants as flags or config;
an optimizer interface (T3 needs an owner decision); any ruler, set or cap
change; running held-out or calibration cells before an adoption reading;
seed 0 in selection.

## Items

| # | Item | Content |
| --- | --- | --- |
| T1 | **Sensitivity probe** | plan 1: each constant at ±50% from a scratch build, counters only, on cells we may tune on, seeds 1–3, confirmed on seeds 4–6 |
| T2 | **Adoption** | one plan if T1 says GO: the confirmed arm (and the pair of the top two, if both confirm) as compiled defaults, read on the rulers as solo's done items |
| T3 | **Joint search** | an outside optimizer over the constants, `atomic_solver`-style; only on an owner decision after T1 or T2 |
| T4 | **Closure** | audits, docs, status |

## Risks

| Risk | Mitigation |
| --- | --- |
| A lucky arm passes (20 arms, tie noise) | selection and a confirmation on fresh seeds, both pre-registered; false GO about 1 in 13 |
| ε's selection seeds already seen (`speed` probe: divisor 4 read 0.979 nodes, 16 read 1.039, 12 long strong cells, seeds 1–3) | its arms run like the others; seeds 4–6, unseen, decide |
| Tuning on strong biases the headline | selection never runs seed 0, the product's; held-out first runs in T2 |
| Few long positions outside the sets (5 of 164) | the unscored group must agree in direction; T2's held-out reading decides |
| Heavy seed tails (one cell >14x at a seed) | a lost run counts at 3x and at most one lost cell per arm |
| Fewer nodes, more time per node | T2's gate is wall, not nodes |
| A faster tree proves a false win | T1 claims nothing; T2 claims through both checkers |

## History

| Date | Session | Result |
| --- | --- | --- |
| 2026-12-09 | opening | opened on question 15 (`PD27`) after a consultation on `atomic_solver`'s `tune` |
| 2026-12-09 | plan 1 | drafted: 18 arms × 3 seeds on 20 strong + 58 unscored cells, confirmation on seeds 4–6; no question ([plan1](plan1.md)) |
| 2026-12-09 | plan 1 amended | ε added as a tenth constant, 20 arms; runs after `speed` plan 1 (`PD28`) |
| 2026-12-09 | report 1 | **GO**: `EF_B` 8 reads 0.872 nodes (seeds 1–3), confirmed 0.811 (seeds 4–6); the other 19 arms fail; question 16 (Direction): T2 next ([report1](report1.md)) |
| 2026-12-09 | plan 2 | drafted on question 16's yes: value pick 8–16 on seeds 7–9, A/A, keep A/B vs today's program, rows, `tree-v2`; no question ([plan2](plan2.md)) |
| 2026-12-10 | report 2 | **adopted `EF_B` 8**: the pick chose 16, which failed the keep gate on the short positions (1.14); question 17 (Direction): re-read 8, which passed; one thread 0.887x → **0.738x**, goal score 0.191x, guard 0.92 ([report2](report2.md)) |
| 2026-12-10 | plan 3 | drafted T4 closure: three audits (12–14), docs-only fixes, backlog rows, status; preflight re-confirms the adopted digest and `tree-v2`; no question ([plan3](plan3.md)) |
| 2026-12-10 | report 3 | **closed met**: done definition 1–3 with evidence; audits 12–14 (one process change: a pick reads every band its keep gate tests); docs-only fixes; backlog rows in [`notes/ideas.md`](../../notes/ideas.md) §5b ([report3](report3.md)) |
