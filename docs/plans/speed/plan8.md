# Plan 8 — V7 refresh: retrain the committed profile

**Item:** V7 refresh follow-up ([initiative](initiative.md), [proofdb
report 6](../proofdb/report6.md) Problems). **Session:** plan 2026-12-16,
HEAD `33bb5bf` (after proofdb plan 7). **Status:** drafted.
**Report:** `report8.md` (when executed); evidence in `measurements/plan8/`.

## Goal

Replace the committed `pgo/aarch64.{profdata,json}` with a profile trained
on the current tree after proofdb plan 7, keeping the search unchanged, if
it lowers the long-band time per node by the pre-registered bar and the
headline does not regress; otherwise record the refresh negative and leave
`pgo/` untouched.

**Readback.** Goal: the fastest win prover, twice provari at its best.
Headline **0.7345x** provari's time on one thread (host `0aa5dec9aa8f`),
goal **0.2354x** all cores, guard **0.9396x**. This plan moves time per node
only; no proofdb code, search, default, ruler or set changes.

**Expected.** The committed profile was trained at `4604d5b` (speed plan
6); proofdb plans 4–5 changed `proofs/`, `dfpn/memory.rs` and app control
flow, and report 6 records 49 mismatch warnings. A stale profile cost
0.9075 on the long band in speed plan 3 even with 0 warnings. Expect long
**0.90–0.95**, headline about **0.66–0.70** if kept; confidence medium
until the A/B. If the refresh equals the committed profile or misses the
bar, record negative and keep `pgo/`.

## Probes (read-only, from report 6 and the tree)

| Fact | Value |
| --- | --- |
| Host | report 6 host `2dfe37a03b4b`, aarch64, 8 CPUs; re-probe at execution (`PD19`) |
| Committed profile | `pgo/aarch64.profdata` `72a4722e…`, 1,198,144 B; JSON source commit `4604d5b`, rustc 1.100.1, LLVM 23.1.5, train digest `c110f844…`, 10/10 runs |
| Staleness | report 6: `make release` prints 49 mismatch warnings after proofdb plans 4–5; profile unchanged (boundary) |
| Current tree | HEAD `33bb5bf` after proofdb plan 6; proofdb plan 7 changes the store/app seam first |
| Tools | `scripts/pgo_train.sh`, `scripts/build_bin.sh`, `bench/ab.py`, `bench/run_bench.py`, `pgo/train.json`; no new tool |

## Design (Detail, recorded)

1. **Pin and host.** Single-thread `taskset -c 4`; defaults `0-7`; one
   process at a time. A host other than `0aa5dec9aa8f` re-reads the headline,
   guard and goal lines first (`PD19`).
2. **Train once, temp dir.** On a clean tree after proofdb plan 7 (else stop
   for the owner's commit), run `PGO_DIR=/tmp/470M1-plan8-pgo
   scripts/pgo_train.sh aarch64 HEAD`. It records `source.commit`, no dirty
   field, and leaves `pgo/` untouched until adoption. The training list is
   not edited (digest `c110f844…`).
3. **Build both sides in one session.** Baseline
   `PGO_USE=pgo/aarch64.profdata scripts/build_bin.sh plan8-base HEAD`;
   candidate `PGO_USE=/tmp/470M1-plan8-pgo/aarch64.profdata
   scripts/build_bin.sh plan8-cand HEAD`. Both `bundled-data`; each
   `build.json` names its profile and 0 mismatch warnings. The baseline
   reproduces the committed-profile binary digest; a difference is a finding
   and the same-session baseline is used.
4. **One candidate.** The refreshed profile only: no second list, guide mix,
   `target-cpu` or code change. If it equals `72a4722e…`, record the refresh
   as a no-op and close without a row.
5. **A/A then keep A/B.** `bench/ab.py` on the band cells: A/A baseline vs
   itself, then baseline vs candidate. Long 12 cells × 20 repeats; short 4
   cells × 5 repeats. Long decides; short is a diagnostic. Counters and
   `.pvr` bytes must be identical on every cell.
6. **Adoption.** Only after gate 5: copy the measured
   `/tmp/470M1-plan8-pgo/aarch64.{profdata,json}` into `pgo/`, replacing the
   stale pair. `PROVENANCE.md` stays untouched (our own data). `make release`
   must reproduce the measured candidate's digest; a difference stops before
   any row.
7. **Guard and rows.** Same session, CPU 4: candidate/old on the three guard
   cells, 5 repeats, plus the vs-provari diagnostic. If kept: headline
   `goal-v1` strong vs `m1t` at `--threads 1`, 3 repeats, old and new same
   session; held-out `<=` strong + 0.15; guard vs provari recorded (target
   1.05); goal score `best-v1` strong, defaults, `0-7`, 5 repeats, `<= 0.5`,
   old and new, stalls counted; both checkers. Append the ledger, scoreboard
   and dashboard rows per bench rules. If negative, no row; record the
   guard and profile diagnostics.

## Steps

0. **Preflight (30 min).** Clean tree after proofdb plan 7; `make
   test-full`; `make release` and digest; `identity.py --expect
   bench/golden/tree-v2.json --cpu 4` 48/48; oracle, tablebases, `env.json`.
1. **Train and build (30 min).** Designs 2–3; gate 3; record profile and
   build digests.
2. **A/A then keep A/B (90 min).** Designs 4–5; gates 4–5. A long band above
   the keep bar records negative and stops at gate 6.
3. **Adopt (15 min, only if kept).** Design 6; `make release`; gate 6.
4. **Rows (2 h, only if kept).** Design 7; gate 7; headline old/new,
   held-out, guard, goal score and claims.
5. **Report (45 min).** `report8.md`, measurement README, history,
   dashboard, scoreboard and ledger if kept.

**Effort** ~5.5 h if kept, ~2.5 h if negative. Overrun: old-profile goal row
drops to 3 repeats; never gates 1–6.

## Gates (pre-registered, in order)

1. **Correctness.** `make test-full` green including slow, unsafe-feature
   and veto; every claim accepted by `470MI check` and `provari check`;
   `tree-v2` 48/48 for both binaries at CPU 4; `.pvr` bytes equal on A/B and
   guard cells. A veto stops.
2. **Same search.** Every A/B cell has the baseline's `found`, `mate`,
   `nodes`, `child_evals` and `expansions`; `.pvr` bytes equal on every A/B
   and guard cell. A difference stops.
3. **Profile.** `aarch64.json` records `source.commit` == HEAD, no dirty
   field, train digest `c110f844…`, 10 runs/10 `.profraw`, LLVM 23.1.5 ==
   rustc's; the temp profile differs from `72a4722e…`; both `build.json`s
   show 0 mismatch warnings and name their profile. A failed run, missing
   file, version mismatch or warning stops.
4. **Host and A/A.** `env.json` names host, CPU map and pin; every row
   records `cpu` 4 (or `0-7`). Baseline vs itself: long `|r − 1| <= 0.004`;
   short recorded, resized once if it misses 0.02, and cannot carry a factor.
   A long miss with no resize left ends the plan negative.
5. **Keep.** Adopt iff the 20-repeat long band `<= 0.95`, no long cell worse
   than 1.01, counters identical, short `<= 1.05`, guard candidate/old
   `<= 1.02`, and defaults candidate/old `<= 1.02` with no more stalls.
   Below the bar, the refresh is negative, `pgo/` stays untouched, and B7
   closure proceeds with the stale-profile finding recorded.
6. **Product build.** After adoption, `make release` on the committed profile
   reproduces the measured candidate digest; a difference stops before any
   row.
7. **Rows.** If kept: headline, held-out, guard and goal score old/new in
   the same session as design 7, both checkers; ledger, scoreboard/dashboard
   and pin rows updated. If negative, no row; guard and profile diagnostics
   recorded.

**Stop rule.** A profile whose `source.commit` is not HEAD, a failed
training run, a mismatch warning, or a non-identical tree at gate 2 ends the
plan: the committed profile stays. A long band above 0.95 records negative
and hands B7 closure the next slot. The training list is not retuned.

## Owner questions

None. Direction is pre-registered: refresh the stale committed profile
before `proofdb` closure, then close `proofdb`; silence means this plan.
Detail for veto: train to a temp dir, copy the measured pair into `pgo/`
only on adoption, keep the training list unchanged, keep bar 0.95 long.

## Risks and non-goals

The 0.90–0.95 estimate is from a prior stale profile on another tree; the
20-repeat A/B may read smaller. The short band is below this host's
resolution, so it cannot carry the decision. The profile trains on six
cells outside every set; held-out checks generality. No change to nodes,
proofs, the checker, ruler, sets, cap, guide weights, defaults, x86 tuning
or `atomic-movegen`; no proofdb code here.
