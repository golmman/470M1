# Plan 3 — P8 on the 8-core host, then P10: closure

**Item:** P8 (readings on a new host), then P10 ([initiative](initiative.md)).
**Session:** plan 2026-12-08 -> execution. **Status:** executed ([report3](report3.md)).
**Report:** `report3.md`.

## Goal

Re-measure both scores on this 8-core machine, where the default now means
8 threads. Close `parallel` only if the default still meets the goal here
(owner, Direction, 2026-12-08). Otherwise stop after the readings, and a fix
plan comes before closure.

**Readback.** Goal: multi-thread score `<= 0.5` with defaults. Headline,
single-thread: 1.034 (4-core VM), target `< 1.0`; goal score 0.387 (4-core
VM, 4 threads). This plan changes no product code and does not move the
headline. It re-baselines both numbers on this host (`PD19`, pre-authorised)
and turns "met on the 4-core VM" into a reading on 8 cores.
**Expected:** single-thread about **1.03** (1.00–1.07; same tree, host
noise). Multi-thread with defaults about **0.30** (0.24–0.42): the probe has
`core` at 0.19 of one thread at 8 threads against 0.31 at 4, but short cells
scale poorly and the table and memo shrink (probe). Stall rate on `18985`:
unknown; 1 of 5 at 8 threads in the probe.

## Probes (read-only, 2026-12-08)

Evidence: [`measurements/plan3/probe/`](measurements/plan3/probe/README.md).
Host: aarch64 Apple VM, 8 CPUs, quota 8, 15 GB, no PMU, `/tmp` is a 7.8 GB
tmpfs, and the oracle and tablebases are absent. At `N = 8` the 192 MB split
gives the table **72 MB** (128 at `N <= 4`) and the memo 0 (1 MB at 4), the
open part of report 2.

## Design (Detail decisions, recorded)

1. **No code change.** One binary, `final` = the checked-out tree, built by
   `scripts/build_bin.sh`. Audit findings that need code become backlog
   items, not fixes.
2. **Pins.** Single-thread rows: `taskset -c 1` for the driver and both
   sides, `--candidate-threads 1`. Multi-thread rows: unpinned, which gives 8.
   The 4-thread arms run under `taskset -c 0-3`, as in plan 2.
3. **Scaling and the table, one `ab.py` reading.** Sides: `d8` (defaults),
   `t4` (`--threads 4`), `t8m` (`--threads 8 --memory 336`, which gives
   `split` (128, 208) and restores the 128 MB table). All three on CPUs 0-7.
   `t8m` breaks the shared 192 MB limit, so it is a diagnostic, never a
   score.
4. **Equal threads.** provari `m4t` against `t4` under `0-3` (continuity
   with plans 1–2), plus `m8t` against `d8` unpinned (new here). These are
   readings beside the score, not scores (question 2's default).
5. **`matched-v1` and oversubscription are dropped.** Neither is a score,
   and plan 2 covered oversubscription for correctness.
6. **Readings script.** It follows plan 2's
   [`readings.sh`](measurements/plan2/readings.sh) shape in
   `measurements/plan3/`, with the same tools and no new one.

## Part A — readings (in order, one process at a time)

0. **Preflight.** `make oracle`, `make tablebases` (verified manifest); check
   `/tmp` usage after the fetch and use `ORACLE_ROOT` on `/` if over 3 GB;
   `make test-full`; host probe into `env.json` (`available_parallelism`:
   8 unpinned, 4 under `0-3`, 1 under `1`); build `final`.
1. **One thread unchanged:** `identity.py --expect bench/golden/tree-v1.json`
   and `--repeat bench/sets/guard.json`, `--cpu 1`.
2. **Single-thread score:** `goal-v1` strong (3 repeats, booked), then its
   held-out cells and the guard row.
3. **Multi-thread score:** `best-v1` strong vs `m1t`, defaults, 5 repeats,
   `--claim`, booked; then held-out.
4. **Scaling and table:** design 3, `best-v1` strong, 5 repeats.
5. **Equal threads:** design 4, 5 repeats each.
6. **Stalls and stress:** `stress.py`, defaults, unpinned, all 29 `best-v1`
   cells x 10, then `18985` x 50 more; every `.pvr` goes through both
   checkers.

## Gates (pre-registered)

1. **Correctness.** `make test-full` green; zero vetoes, no panic and no run
   past cap + 1 s over every threaded proof (about 340, `>= 75` required).
   A veto stops the plan and goes to the owner.
2. **One thread unchanged.** `tree-v1` 48/48; `--repeat` identical; guard
   `proof_sha256` equal to plan 2's
   [`repeat-final.json`](measurements/plan2/identity/repeat-final.json).
3. **Effective threads.** 1 in single-thread rows, 8 in default rows, 4 in
   `t4`; a mismatch voids the row.
4. **Multi-thread score on this host:** `best-v1` strong `<= 0.5`, coverage
   `>=` the reference's, every claim accepted, held-out `<= +0.15` over
   strong.
5. **Stalls.** No cell other than `18985` finds no win where one thread
   proves it under 5 s; `18985` fails in at most 9 of 60 runs.
6. **Single-thread score.** A reading; a move above 3% from 1.034 is
   explained in the report as a host change, not a gate.

**Stop rule.** Gates 1–5 pass: Part B runs. Gate 4 or 5 fails: Part B does
not run; `report3.md` gives the readings, and the next plan is a fix (a
default thread cap or a split that does not shrink the table, chosen from
reading 4). The default stays as `PD24` until the owner decides.

**Findings, not stoppers.** If `d8` reads above 1.05x `t4`, or `t8m` below
0.95x `d8`, the result is recorded as a backlog item naming the cause (more
threads, or the table share).

## Part B — closure (only if Part A passes)

1. **Audits** under `docs/audits/`, each with the `workflow.md` checklist,
   findings with severity and an owner action:
   - `audit5.md` code and architecture: the `parallel` code (shared store,
     workers, pause, `Threads`), including whether `table/tests.rs` at
     10.6 KB breaks the file budget (done definition 8).
   - `audit6.md` documentation.
   - `audit7.md` workflow, with at most one process change.
2. **Fixes** are documentation only and audit-approved: `product.md`'s
   `beat-provari` wording aligned to `PD24` (defaults with `--threads 1`), as
   a dated wording row; `bench.md` "4 here" phrases; the architecture map if
   it has drifted.
3. **Question 2.** If the owner is still silent at execution, record its
   default (keep the `m1t` ruler, show equal threads beside it) as `PD25`,
   as was done for plan 19's question.
4. **Done definition.** The report lists items 1–9 with evidence, pass or
   open. Already known to be open: item 3's `instructions:u` (no PMU on
   either host).
5. **Status.** The initiative is closed with a history row; dashboard,
   scoreboard and ledger rows are updated, with "re-baselined: 4-core VM ->
   8-core VM" in the owner summary.
6. **Next-goal proposal** (Goal question in `report3.md`, not applied):
   (a) keep the goal and return to `beat-provari` through `guided`'s
   re-entry (`PD23`); (b) tighten the multi-thread goal; (c) change the
   formulation: `proof-db`, whose proofs carry over between runs, towards
   `nf3-d6`. The recommendation is chosen from the readings; if the owner
   says nothing, (a).

## Effort, split rule, report

About 3.5 h plus the oracle build and tablebase fetch: Part A ~1.5 h, Part
B ~2 h. If it overruns one sitting, Part A and `report3.md` land first;
Part B becomes its own session (`report3a.md`). The report follows
`workflow.md`; evidence goes in `measurements/plan3/`.

## Risks and non-goals

Non-goals: any search, split, default or set change; the `18985` detour
(`PD24`); a re-pin; the `G12` grid re-run (the reference is frozen, `PD16`).

| Risk | Mitigation |
| --- | --- |
| Tablebases fill the RAM-backed `/tmp` and skew walls | preflight size check, `ORACLE_ROOT` on disk |
| 8-thread noise hides a 5% effect | 5 repeats, spread, stall counts beside medians |
| The 72 MB table or memo 0 costs the default | reading 4's `t8m` arm names the cause |
| A booked default row silently runs fewer threads | design 2, gate 3 |
