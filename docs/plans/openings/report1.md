# Report 1 — O1: scale probe and estimate for the opening proofs

**Plan:** [plan1](plan1.md). **Session:** execution, 2026-12-17.
**Elapsed time:** ~50 min (preflight/tests 8, Probe A 10, Probe B 21, Probe C
10, checks/report/docs 5). **Status:** executed; gates 1–6 pass; no product
change, no win found, no score moved.

## Owner summary

1. **Did it work?** Yes. The probe measured both positions, their memory
   ceiling, rates and warm-restart behavior; no win was found and no score
   moved.
2. **Where are we?** Headline **0.735x** provari's time on one thread
   (previous 0.735x, target below 1.0x, met), goal **0.235x** all cores
   (target 0.5x or less, met here), guard **0.940x** (target 1.05x or less,
   met). This plan moves no score.
3. **Surprise.** Both target positions filled the proof memory at 192 MB
   before the 5-minute cap (229 s and 290 s), and warm segments cut work by
   about a third at equal wall but do not continue the same search
   trajectory.
4. **Needed from you.** Nothing blocking. One **Direction**: confirm the
   recommended order — interruptible runs next, then the hybrid resume
   design sized here — and accept that `start` has no finite wall estimate
   yet; if you say nothing, plan 2 (interruptible runs and inspection) is
   next and `start` stays on the roadmap.
5. **Next.** Execute plan 2 (interruptible runs and inspection), then the
   resume work sized by this report.

## Goal and verdict

Goal: measure, read-only, how the release behaves on `nf3-d6` and `start`,
state the wall, memory and size estimate, the capacity and resume verdicts,
and the remaining effort. **Met.** No source, checker, format, rules,
search, default, ruler or set changed; only `docs/` and
`docs/plans/openings/measurements/plan1/` are new. Both positions remain
unproved; the probe did not find a win, so no `.pvr` or checker claim exists.

Readback: goal the fastest win prover, twice provari at its best; headline
**0.735x** one thread, goal **0.235x** all cores, guard **0.940x**. No number
moved. Evidence: [`measurements/plan1/README.md`](measurements/plan1/README.md),
[`env.json`](measurements/plan1/env.json),
[`checks.json`](measurements/plan1/checks.json), seven run JSONs under
[`measurements/plan1/`](measurements/plan1/).

## Environment and probes

Host `311e67a64c50`: aarch64, 8 CPUs (Apple Icestorm/Firestorm M1), 16 KiB
pages, 15.3 GiB RAM (8 GiB cgroup memory cap), `/tmp` tmpfs 7.7 GiB; pinned
`0-7`, one process at a time, defaults (model guide, 8 threads, seed 0).
Release binary `065cf6d2…f9fb042` (bundled, `pgo/aarch64` profile
`72a4722e…`), data `3d76258c…` / `51be8f47…`, provari `v0.5.0` `19816d03…`.
`make test`, `make veto`, licence gate green; clean tree at `e4f48a6`
(product tree same as plan session `7860054`; only openings docs added).
Probe A used 192 MB / 300 s cap, Probe B 4096 MB / 600 s cap, Probe C
1024 MB with continuous 300 s against two 150 s runs sharing one fresh
database. All seven runs exited 0; every database stats/verify passed and
was removed after recording.

## Results

### Rates and fills

| Probe / position | Stop | Nodes | Child evals | Facts added | DB bytes | Nodes/s | Evals/s | Facts/s | Fill at stop |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| A `nf3-d6` 192 MB | 228.9 s proofs_full | 259.3M | 3.98B | 14.20M | 284 MB | 1.13M | 17.41M | 62.0k | proofs 90% |
| A `start` 192 MB | 290.2 s proofs_full | 270.0M | 4.18B | 15.75M | 315 MB | 0.93M | 14.40M | 54.3k | proofs 90% |
| B `nf3-d6` 4096 MB | 600 s cap | 610.4M | 9.47B | 51.90M | 1.04 GB | 1.02M | 15.78M | 86.5k | proofs 19% |
| B `start` 4096 MB | 600 s cap | 594.0M | 9.39B | 58.53M | 1.17 GB | 0.99M | 15.65M | 97.6k | proofs 22% |
| C continuous 300 s | 300 s cap | 328.3M | 5.12B | 24.61M | 492 MB | 1.09M | 17.05M | 82.0k | proofs 37% |

Bytes per fact are 20.00 (12-byte proof slot, DB record overhead). At
192 MB / 300 s the effective split is table 48 MB, proof share 144 MB, memo
0 MB (needed 450 MB); both positions first filled the proof table at
~135–138 s (dropping mates in one), refilled it and stopped at 228.9 s
(`nf3-d6`) and 290.2 s (`start`). At 4096 MB / 600 s the split is table
2048 MB, proofs 2047 MB, memo 1 MB (needed 900 MB); the table filled 100% at
290 s / 317 s and only slowed the search, while proofs stayed at 19% / 22%.
At 1024 MB / 150–300 s the split is table 512 MB, proofs 511 MB, memo 1 MB.

Root proof/disproof trend at 4096 MB: `nf3-d6` 98,481/28,916 at 1 s →
1,853,463/654,486 at 600 s (18.8x / 22.6x); `start` 106,346/24,858 →
2,500,252/456,057 (23.5x / 18.3x). Both rise with plateaus and no
convergence or refutation. At 192 MB the stop roots were 921,747/337,595
and 1,134,597/223,498.

### Capacity verdict

`proofs_full` is the binding ceiling, not the wall cap: at 192 MB the proof
share reaches its 90% stop in 229 s / 290 s, before 300 s. At 4096 MB the
linear fill rate extrapolates to 90% in ~47 min (`nf3-d6`) and ~41 min
(`start`), with high uncertainty because the rate already declines as the
table and proofs fill; the proof share is therefore good for roughly
0.7–1.5 h per uninterrupted 4 GB segment, not a multi-hour proof. The
database grows at ~1.04–1.17 GB per 10 min (~6–7 GB/h) and facts at
~52–59M per 10 min (~310–350M/h).

### Wall, memory and size estimate

Assumptions: fixed 8-thread defaults, no tablebases in `470MI`, constant
observed fact/fill rates, 20 bytes per DB fact, 12 bytes per proof slot;
rates fall as the table fills, so these are order-of-magnitude ceilings.

- **Solve wall and memory:** the 10-minute trend does **not** support a
  finite estimate for either position. Root numbers are still growing
  18–24x, proofs fill linearly, and there is no mate or refutation. The
  probe gives only lower bounds: >10 min, >52M (`nf3-d6`) / >59M (`start`)
  facts, >1.0 / >1.2 GB database, and >4 GB memory to avoid the next
  `proofs_full` beyond ~1 h. If the current rate continued without a solve,
  a 10 h run would need ~40–50 GB of proof memory and ~60–70 GB of database
  — a capacity floor, not a solve prediction. `start` is not cheaper than
  `nf3-d6` on these readings.
- **Size:** each hour adds ~310–350M facts, ~6–7 GB of DB and ~114% of a
  4 GB proof table. The host's `/tmp` tmpfs (7.7 GiB) would fill in ~1 h;
  long runs need a real disk or larger memory.

### Resume verdict

Probe C: the two 150 s warm segments used 221.0M nodes (67.3% of the
continuous 328.3M), 3.42B child evals (66.8%), 13.85M facts added (56.3%)
and 277 MB of DB (56.3%). Segment 2 loaded 12.64M entries, used 5.33M
(42.2%), made 939.5M lookups for 23.51M inner hits (`root_hits = 0`), and
added 1.22M new facts. Root at 150 s: continuous 959,979/295,139, segment 1
946,590/301,453; after the second 150 s, segment 2 635,621/215,670 against
continuous at 300 s 1,242,841/428,390. Warm segments restart the search
from the root with warm facts: they cut work at equal wall but change the
trajectory and slow the node rate (424k/s in segment 2 vs 1.09M/s
continuous), and they do not preserve the in-memory table, root numbers or
search state.

**Recommendation: hybrid.** (1) Use **full-state checkpoint/resume** for
exact pause/resume within a segment, to satisfy O3's one-thread
counters/`.pvr`-byte identity gate and avoid repeating work; snapshot bytes
and write cost were not measured here, so O3's first task is to measure
them at the chosen memory (start at 1024 MB, then 4096 MB) and set the
interval from that, not a guess. (2) Use **warm proof-database segments** as
the capacity remedy and across process restarts when the proof table fills:
the store is already crash-safe and verified, and Probe C shows it retains
real work (33% fewer nodes/evals, 42% of loaded facts reused). (3) Raise
long-run memory to 4096 MB and plan disk (not 7.7 GiB tmpfs) for ~6–7 GB/h;
bounded segments let a run continue past `proofs_full` by reloading facts
into a fresh table.

### Effort estimate for O2–O5

- **O2 interruptible runs and inspection:** 1–2 sessions, ~2–4 h wall
  (signal handling, drain, partial result, progress fields/flags/TOML,
  tests).
- **O3 resumable long runs:** 2–3 sessions, ~1–2 days wall (hybrid format,
  validation, torn-tail recovery, snapshot cost measurement, one-thread
  identity gate, capacity remedy, tests).
- **O4 `nf3-d6` proof:** 1 evidence/export session plus search wall that
  this probe does not bound (lower bound >10 min; ~40–50 min per 4 GB
  segment before `proofs_full`); likely hours to days of search if the
  trend persists.
- **O5 `start` proof:** same or longer than O4, reusing stored facts where
  valid; 1 evidence/export session plus unbounded search wall.
- **Total remaining:** ~4–6 sessions (~1–2 weeks agent wall) plus the
  unestimated search wall; no milestone date is claimed.

## Gates

| # | Gate | Result |
| --- | --- | --- |
| 1 | No product change | pass: `git status` only `docs/`; `make test` green; no source, checker, format, rules, search, default, ruler or set change; owner's notes untouched |
| 2 | Probe integrity | pass: seven runs exit 0 with recorded config; series monotone and fills in `[0,1]`; final JSON counters meet last-sample lower bounds (rounded `B-start` note in [`checks.json`](measurements/plan1/checks.json)); every DB stats/verify ok and removed; no panic/OOM |
| 3 | Completeness | pass: A both positions at 192 MB; B both at 4096 MB; C `nf3-d6` continuous plus two segments; `proofs_full` times and no lowered-memory reason needed; no raw transcripts or DB files committed |
| 4 | Estimate and recommendation | pass: rates, fills, root trend, wall/memory/size estimate with no-finite-trend statement, capacity verdict, hybrid resume verdict with O3 mechanism and capacity remedy, O2–O5 effort; no solve claimed |
| 5 | Correctness and licence | pass: licence gate green; no copied source or dependency; no proof found/claimed; DBs verified |
| 6 | Closure | pass: this report with owner summary and verdict; measurement README, initiative history/status and dashboard updated; next plan named |

## Scope changes, problems and open parts

No scope change. Problem: the progress log did not emit a `proofs full`
line because the proof-table stop landed between 1-second ticks; the final
JSON `error` field recorded the stop, and Probe A times use its exact `ms`.
The `B-start` last progress line rounds 593.95M up to 594.0M while exact
final nodes are 593,994,912; the lower bound is recorded in `checks.json`.
Open: full-state snapshot size/write cost is unmeasured (O3 first probe);
solve wall for both positions remains unbounded by this probe; `start` is
not shown to be cheaper than `nf3-d6`.

## Missing tests and next steps

No product code, so no new product tests; `probe.py` is one-off (PD22) and
the gates are recorded in `checks.json`. Next: plan 2 for O2
(interruptible runs and inspection), then O3 using the hybrid recommendation
and measuring snapshot cost before fixing the checkpoint interval.
