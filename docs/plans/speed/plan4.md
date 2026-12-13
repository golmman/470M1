# Plan 4 — V7: the profile refresh

**Item:** V7 ([initiative](initiative.md)), report 3 next step 1
([report3](report3.md)). **Session:** plan 2026-12-13, HEAD `4600858`.
**Status:** drafted; not executed. **Report:** [`report4.md`](report4.md);
evidence in `measurements/plan4/`.

## Goal

Replace the committed profile with one trained on the current tree, same
search, if it lowers the long-band time per node by the pre-registered bar
and the headline does not regress; otherwise record the refresh negative and
leave `pgo/` untouched.

**Readback.** Goal: the fastest win prover, twice as fast as provari at its
best. Headline: **0.8263x** provari's time on one thread, CPU-4 host
(`0aa5dec9aa8f`); guard **1.1021x**, above its 1.05 target here. This plan
moves time per node only.

**Expected.** The committed profile is stale: `8e5134c` (dirty 10, rustc
1.100.0) vs HEAD `4600858` (rustc 1.100.1). Plan 3's fresh profile on the
unchanged tree read **0.9075** long (0/12 worse, 5 repeats) and 0.9349
short. Expect long **0.908**, headline **~0.75** (0.8263 × 0.908), goal
score **~0.22** if threads follow, guard unchanged against provari but not
worse than the committed profile. Confidence high long, low short/held-out.

## Probes (read-only, this session)

| Fact | Value |
| --- | --- |
| Host | `0aa5dec9aa8f`, 8 CPUs (0–3 Icestorm, 4–7 Firestorm), 16 KB pages; pin CPU 4; defaults `0-7` |
| HEAD | `4600858`, docs-only after `3fd1b14`, plan 3's fresh-profile tree |
| Committed profile | `pgo/aarch64.profdata` `146acf88…`; JSON: `8e5134c` dirty 10, rustc 1.100.0, LLVM 23.1.5, 10/10 runs |
| Training list | `pgo/train.json` `c110f844…`, unchanged: 6 high200 cells outside every set, 10 runs (6 model, 2 hand, 2 defaults) |
| Fresh profile (plan 3) | `f534b23d…` at `3fd1b14`, rustc 1.100.1, 10 runs; long **0.9075**, short 0.9349 (5 repeats) |
| Build/toolchain | `make release` on the committed profile `f803b6aa…`; rustc 1.100.1, LLVM 23.1.5, `llvm-profdata` matches |

## Design (Detail, recorded)

1. **Pin.** Single-thread `taskset -c 4`; defaults `0-7`; an unpinned row is
   invalid. A host change re-probes and re-reads the lines first (`PD19`).
2. **Train once, temp dir.** On a clean tree (`git status --porcelain` empty;
   else stop for the owner's commit), run `PGO_DIR=/tmp/470M1-plan4-pgo
   scripts/pgo_train.sh aarch64 HEAD`. It records `source.commit`, no dirty
   field, and leaves `pgo/` untouched until adoption. The training list is
   **not edited**: its digest stays `c110f844…`.
3. **Build both sides in one session.** Baseline
   `PGO_USE=pgo/aarch64.profdata scripts/build_bin.sh plan4-base HEAD`;
   candidate `PGO_USE=/tmp/470M1-plan4-pgo/aarch64.profdata
   scripts/build_bin.sh plan4-cand HEAD`. Both `bundled-data`; each
   `build.json` names its profile, 0 mismatch warnings. The baseline should
   reproduce `f803b6aa…`; a different digest is a finding, and the
   same-session baseline is used.
4. **One candidate.** The refreshed profile only: no second list, guide mix,
   `target-cpu` or code change. If it equals `146acf88…`, the refresh is a
   no-op: record and close without a row.
5. **A/A then keep A/B.** `bench/ab.py` on the band cells: A/A baseline vs
   itself, then baseline vs candidate. Long 12 cells, 20 repeats; short 4
   cells, 5 repeats. `ab.py` is the tested cell-subset tool; rows use
   `run_bench.py`. Long decides; short is a diagnostic (plan 3: 4/4 unstable
   at 20 repeats).
6. **Adoption.** Only after gate 5: copy the measured
   `/tmp/470M1-plan4-pgo/aarch64.profdata` and `.json` into `pgo/`, replacing
   the stale pair. `PROVENANCE.md` stays untouched (our own data; plan 1
   design 7). `make release` must then produce the measured candidate's
   digest; a difference stops before any row.
7. **Guard.** Same session, CPU 4: candidate/old on the three cells, 5
   repeats, plus the vs-provari diagnostic. The 1.05 target is diagnostic
   because the host baseline is 1.10; the keep bar is candidate/old
   `<= 1.02`. The hand-path `EF_B` stays the `tune` backlog row.

## Steps

0. **Preflight (30 min).** Clean tree; `make test-full`; `make release` and
   digest; `identity.py --expect bench/golden/tree-v2.json --cpu 4` 48/48;
   oracle, tablebases, `env.json`.
1. **Train and build (30 min).** Design 2–3; gate 3; record profile and build
   digests.
2. **A/A then keep A/B (90 min).** Design 5; gates 4–5. A long band above
   0.95 records the refresh negative and stops at gate 6.
3. **Adopt (15 min, only if kept).** Design 6; `make release`; gate 6.
4. **Rows (2 h, only if kept).** Gate 7: headline old/new, held-out, guard,
   goal score old/new, claims.
5. **Report (45 min).** `report4.md`, measurement README, history, dashboard,
   scoreboard, pin row, ledger row.

**Effort** ~5.5 h. Overrun: the old-profile goal row drops to 3 repeats;
never gates 1–6.

## Gates (pre-registered, in order)

1. **Correctness.** `make test-full` green; every claim accepted by `470MI
   check` and `provari check`; `tree-v2` 48/48 for both binaries at CPU 4;
   `.pvr` bytes equal on the A/B and guard cells. A veto stops the plan.
2. **Same search.** Every A/B cell has the baseline's `found`, `mate`,
   `nodes`, `child_evals` and `expansions`; `.pvr` bytes equal on every A/B
   and guard cell. A difference stops the plan: a profile must not move the
   tree.
3. **Profile.** `aarch64.json` records `source.commit` == HEAD, no dirty
   field, train digest `c110f844…`, 10 runs/10 `.profraw`, LLVM 23.1.5 ==
   rustc's; the temp profile differs from `146acf88…`; both `build.json`s
   show 0 mismatch warnings and name their profile. A failed run, missing
   file, version mismatch or warning stops.
4. **Host and A/A.** `env.json` names host, CPU map and pin; every row
   records `cpu` 4 (or `0-7`). Baseline vs itself: the long band
   `|r − 1| <= 0.004` is the gate; the short band is recorded, resized once
   if it misses 0.02, and cannot carry a factor on this host (plan 3: 4/4
   unstable at 20 repeats). A long miss with no resize left ends the plan
   negative.
5. **Keep.** Adopt iff the 20-repeat long band `<= 0.95`, no long cell worse
   than 1.01, counters identical, short `<= 1.05`, guard candidate/old
   `<= 1.02`, and defaults candidate/old `<= 1.02` with no more stalls. Below
   the bar, the refresh is negative, `pgo/` is untouched, V3 is next.
6. **Product build.** After adoption, `make release` on the committed profile
   produces the measured candidate's digest; a difference stops before any
   row.
7. **Rows.** If kept: headline `goal-v1` strong vs `m1t` at `--threads 1`,
   CPU 4, 3 repeats, old and new in the same session; held-out `<=` strong +
   0.15; guard vs provari recorded (target 1.05, host baseline 1.10); goal
   score `best-v1` strong, defaults, `0-7`, 5 repeats, `<= 0.5`, old and new,
   stalls counted. Both checkers. Append the ledger, scoreboard/dashboard and
   pin rows. If negative, no row; guard and profile diagnostics are
   recorded.

## Stop rule

A profile whose `source.commit` is not HEAD, a failed training run, a
mismatch warning, or a non-identical tree at gate 2 ends the plan: the
committed profile stays. A long band above 0.95 at gate 5 records the
refresh negative and hands V3 the next slot. The training list is not
retuned to rescue a miss.

## Owner questions

None. Direction is pre-registered: question 18's recommendation is the
profile refresh, then V3, then `proof-db` (`PD28`); silence means plan 4.
Detail for veto: train to a temp dir and copy the measured pair into `pgo/`
only on adoption; keep the training list unchanged; the keep bar is 0.95
long.

## Risks and non-goals

The initiative's, plus: the 9.25% is a 5-repeat reading on one host; the
20-repeat keep A/B may be smaller. The short band is below this host's
resolution, so it cannot carry the decision. The profile is trained on 6
cells outside every set; held-out checks generality. No change to nodes,
proofs, the checker, the ruler, the training list, the hand path or any
default; no x86 tuning; no `atomic-movegen` fork.
