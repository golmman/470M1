# Plan 8 — G12: best provari and the multi-thread score

**Item:** G12. **Session:** plan→execution. **Status:** executed; the grid
chose `m1t` (`N=1`), both rows recorded. **Report:**
[`report8.md`](report8.md). **Requires:** plan 7 executed (`PD16`, `PD17`,
scoreboard).

## Goal

Choose "best provari" by a pre-registered, reference-only grid (`PD16`);
select the `best-v1` set with it; record the first **multi-thread** row
(`470MI` defaults against best provari) and a fresh **single-thread** row
with defaults; add the provari ladder to the scoreboard. No candidate source
change.

## Probes (read-only, 2026-12-01, HEAD `efe7da8`)

| Fact | Value |
| --- | --- |
| Host | `nproc` = 4 in this container; the owner's host may differ, so the run records `P` |
| Thread evidence | none: foundation plan1's calibration cells never proved (`r(1)` 10.024, `r(2)` 10.0237, `r(4)` 10.025) |
| provari `v0.5.0` options | `--threads`, `--memory` (default "from the time"), `--tablebases`, `--shorten` (off); guide model by default |
| Driver | `run_bench.py` has `--threads`, `--tablebases`, `--mode select`, `--column`; one reference command per call; `REF_VERSION` gates `v0.5.0` |
| `goal-v1` set | 25 members: 20 strong, 5 held-out |
| Tablebases at 1 thread | guided plan1, same session: 3.4298 with tablebases vs 3.4348 without, i.e. no measurable change |

## Steps

1. **Setup (30 min).** Run `make oracle` and `make tablebases`. Build
   `470MI` release with default features. Record `P`, the platform string,
   the binary sha256s and the data digests in
   `measurements/plan8/env.json`. Keep the host otherwise idle.
2. **Grid (≤ 1.5 h), reference only.** Use the `goal-v1` strong 20 at 10 s,
   192 MB, seed 0. Configurations:

   | Id | Guide | Threads | Tablebases | Role |
   | --- | --- | ---: | --- | --- |
   | `h1` | hand | 1 | none | ladder only |
   | `m1` | model | 1 | none | ladder; single-thread check |
   | `m1t` | model | 1 | 3-4-5 | the single-thread reference |
   | `m2t` | model | 2 | 3-4-5 | multi-thread candidate config |
   | `m4t` | model | 4 | 3-4-5 | multi-thread candidate config, if `P >= 4` |
   | `m8t` | model | 8 | 3-4-5 | multi-thread candidate config, if `P >= 8` |

   A plan-local driver in `measurements/plan8/` runs the configurations
   round-robin per cell: 3 repeats at 1 thread, 5 above. It records
   medians, spreads, mates and `nodes`. Memory is a limit, not a grid
   option; `--shorten` stays off.
3. **Choice (pre-registered, written to `choice.json` before any
   candidate run).**
   - **Multi-thread:** among `m1t` and the threaded configurations, a
     configuration that proves fewer cells than another is out, and so is
     one with more than 4 of 20 cells unstable (spread `>= 20%`). Walk the
     thread counts upward from `m1t`. A higher count replaces the current
     choice only if its geomean, over the cells both prove and excluding
     unstable ones, is `<= 0.9 ×` the current choice's.
   - **Single-thread:** `m1t` stays the reference unless `m1` proves at
     least as many cells and is `<= 0.95 ×` faster. Then stop, report and
     propose a new decision entry; do not swap silently.
4. **Select `best-v1` (≤ 2 h).** Run `--mode select --column best-v1` with
   the chosen command over the 193 eligible cells, using the existing rule
   (under 9.0 s at 1/1, else 2 of 3; every 5th cell is held-out). Write
   `bench/sets/best-v1.json` and gate its sha256 like `goal-v1`. Driver
   tests cover the threaded reference command shape and the new set gate.
   The set is never edited afterwards.
5. **Rows (≤ 1.5 h, same session).**
   - **Multi-thread:** `best-v1` strong; reference the chosen
     configuration; candidate `470MI` defaults (no flags, 1 thread); 5
     interleaved repeats; claims; held-out after strong.
   - **Single-thread refresh:** `goal-v1` strong; reference `m1t`; candidate
     defaults; 3 repeats; claims.
   - Record both rows in the ledger with their notes, update the two
     scoreboard lines, and add the ladder:

     | provari configuration | wall vs best | Coverage | Source |
     | --- | ---: | --- | --- |
     | the chosen best | 1.0 | n/20 | plan 8 grid |
     | `m1t`, `m1`, `h1` | geomean over cells both prove | n/20 | plan 8 grid |

     The ladder is measured on the `goal-v1` strong 20 and says so.
6. **Guard and report (45 min).** `--guide hand` counters, mates and `.pvr`
   on the three guard cells identical to plan 7's tree. Run `make
   test-full`. The report states elapsed time, the grid, the choice, the
   set, both rows, the ladder, and whether threads helped provari at all.

## Gates (pre-registered)

1. **Correctness.** Every candidate claim is accepted by `470MI check` and
   `provari check`; every reference proof by `provari check` with
   tablebases. A disagreement is a veto. `make test-full` is green.
2. **Reference-only choice.** `choice.json` is written before any candidate
   run, and its timestamp and contents are in the report. The choice follows
   step 3 exactly.
3. **Protocol.** `v0.5.0` version gate, 192 MB, 10 s, the 3-4-5 manifest
   gated, one process at a time, one host and session. `N` and `P` are
   recorded in every row.
4. **No shopping.** Rows are recorded whatever their value. No cap, set or
   configuration change after the choice; no earlier row is rewritten.
5. **Scope.** No candidate source change; the only code change is the
   driver and its tests. No upgrade, no candidate threads or tablebases,
   no default switch (`G11`).

## Non-goals and risks

Non-goals: `parallel`, candidate tablebases, `--shorten`, the 6-piece
tables, memory above 192 MB, a provari upgrade, tuning `470MI`. About
5–6 h.

| Risk | Mitigation |
| --- | --- |
| Threads give provari nothing at 10 s | the 0.9 rule keeps `N = 1`; the multi-thread score then equals the single-thread one, which is a finding |
| Thread variance makes cells unstable | 5 repeats above 1 thread; the 4-of-20 limit; unstable cells counted, never given a factor |
| 192 MB shared by `N` threads starves provari | it is the limit (`PD16`); the report states it and whether a higher `N` lost coverage |
| A threaded selection is noisy | inherent to `best-v1`; the 2-of-3 rule; membership is recorded, never edited |
| The host is not the owner's bench host | `P`, platform and binary sha256 in `env.json`; the multi-thread score is per host |
