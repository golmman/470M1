# Report 2 — V2: the `change_rows` gap

**Plan:** [plan2](plan2.md). **Session:** execution, 2026-12-12.
**Elapsed time:** ~50 min of execution (preflight 10, rows 19, profile and
counter 7, gates and docs the rest). The plan's 5 h estimate was not needed:
step 2's verdict stopped the plan before step 3/4.
**Status:** executed; **V2 negative**; the re-baseline is booked; gates 1–4
and 7 pass, gate 6 is the recorded negative, gate 5 is not applicable.

## Owner summary

1. **Did it work?** No. The `change_rows` gap the plan was written for is not
   there on this machine, so nothing was adopted and V2 is recorded negative.
2. **Where are we?** Headline **0.826x** provari's time on one thread,
   re-baselined from 0.738x on the previous machine; below 1.0x, so the
   milestone still holds. Goal **0.238x** with all cores (was 0.191x), guard
   **1.10x** (was 0.92x), above its 1.05x target on this machine.
3. **Surprise.** The old machine's numbers did not carry over: both programs
   time differently on this 16 KB-page host, and provari more so on the long
   cells, so the same program reads 0.826x, not 0.738x, and the hand guard
   reads 1.10x, not 0.92x. The probe's `change_rows` gap also did not
   reproduce: our self cost is within 0.008 us/node of provari's.
4. **Needed from you.** Nothing. Direction is pre-registered: V4 then V3.
5. **Next.** V4 (children layout), then V3 (the upstream ask). The next plan
   should re-check the guard, which is the one line above target here.

## Goal and verdict

Goal: cut the time per node of the learned guide's first-layer update on the
long band without moving a counter or a proof byte, **or** record V2 negative
with evidence and hand the next lever to V4/V3. The second outcome was
reached.

The plan's step-2 bar was a lever worth **>= 2%** of the long band. On the two
profiled long cells our `change_rows` self is **+0.0078 us/node** on `dfc0`
(0.33% of node time) and **+0.0007** on `1051` (0.03%). The call structure is
2.785/3.033 calls per node and 4.269/4.328 rows per call, so neither the
kernel nor the calls can close 2%. The 16-register kernel (probe: 0.3%) is
below the A/A's resolution and stays unadopted.

## Results

Evidence: [`measurements/plan2/`](measurements/plan2/README.md); commands in
`readings.sh`, gates in `gates.json`.

| Reading | Geomean | Coverage | Was (previous host) |
| --- | ---: | --- | ---: |
| Headline, `goal-v1` strong, `--threads 1` | **0.8263** | 17/20 claimed, 3 unstable | 0.7380 |
| Held-out, `goal-v1` | 0.9822 | 4/5 | 0.8452 |
| Guard, `--guide hand` | **1.1021** | 3/3 | 0.9205 |
| Goal score, `best-v1` strong, defaults | **0.2377** | 15/24 claimed, 5 unstable, 4 censored | 0.1908 |
| Goal score held-out, `best-v1` | 0.2787 | 4/5 | 0.2218 |

- **Same program, new host.** `make release` gives `f803b6aa…`, 0 mismatch
  warnings; `tree-v2` is 48/48 at CPU 4. All 86 claims passed both checkers.
  The headline's long band is 0.9303 = nodes 0.878 × time per node 1.0695.
- **Re-baseline, not a regression.** PD19: a host change re-reads the lines.
  The 8-core VM's 0.7380 and 0.9205 were read at `taskset -c 1`; here CPU 1 is
  an Icestorm core and the session pins CPU 4 (Firestorm). Both programs time
  differently on this 16 KB-page host; the long band's time per node is 7%
  above provari's (plan 1: 3% below) while our node count is 12% lower. That
  is a host reading, not a search change.
- **Coverage moved with the host.** The goal score is over 15 cells because
  provari `m1t` hit the 10 s cap on four `best-v1` strong cells here; our side
  found 24/24. The held-out delta is +0.1559 against the initiative's 0.15
  bar, just over; the guard is 1.10 against 1.05. Both are host readings.
- **Profile.** `dfc0` and `1051`, both sides, 5 repeats, CPU 4. The release
  binaries carry no line tables, so `profile.py` put every symbol in `other`;
  the comparison is by symbol self. `change_rows`: ref 0.1776/0.2045, cand
  0.1854/0.2052 us/node. `Network::follow` self: ref 0.0513/0.0588, cand
  0.0494/0.0543. The counter's scratch build (`cb1cc723…`) has 0 mismatch
  warnings and counters equal to the release binary's.

## Scope changes

- **`--cpu` on the bench driver (Detail).** Gate 3 requires every row's runs
  to record their pin; `run_bench.py` now prefixes `taskset -c CPU` when
  asked, records `cpu` per run, and has a test. No row's command or metric
  changed otherwise.
- **Bench stub timing (Detail).** `test_bench`'s stub sleeps 0.2 s (test
  only) so its wall is not Python startup; `make test` is green.
- **No product code, no candidate, no A/A.** The plan's stop rule ended the
  session at gate 6.

## Problems and open parts

- The probe's 0.140 vs 0.093 `change_rows` attribution did not reproduce on
  this host; the plan's risk said it might not be comparable. The profile has
  no file/area split (no line tables) and no PMU.
- The guard is **above** its 1.05 target on this host (1.1021; `core` 1.0575,
  `1eb8` 1.2406, `db6a` 1.0204). It is stable on the two larger cells and
  noisy on `1eb8` (a ~0.1 s cell). This is a host reading, not a search
  change, but it is a finding for the next plan: a hand-path `EF_B` is
  already a backlog row in [`notes/ideas.md`](../../notes/ideas.md).
- The goal score's coverage fell to 15/24 because the reference capped on
  four cells; the score is not comparable with the old 24/24 row.
- Missing: an A/A (no candidate), a line-tables profile, a provari call
  counter, and a second host.

## Next steps

Per the plan: V4 (children layout), then V3 (the upstream ask), then
`proof-db` (`PD28`). V2 is closed negative in the initiative's history and
the backlog. The next plan re-reads the guard on its own host and treats
1.1021 as the baseline for a hand-path change, not as a regression to undo.
