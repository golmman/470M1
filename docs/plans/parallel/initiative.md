# Initiative: `parallel` — threads that share one search

**Serves:** the goal (multi-thread score `<= 0.5`) and `nf3-d6`'s long runs
([`PD23`](../../decisions.md#pd23--park-guided-parallel-next)).
**Opened:** 2026-12-07. **Status:** closed 2026-12-08 ([report3](report3.md)).

## Goal

Search one position with `N` threads that share its table and proofs, after
provari `v0.5.0`'s Lazy-SMP design, keep `--threads 1` byte-identical, and
bring the multi-thread score to `<= 0.5` with `470MI`'s defaults.

## Evidence at opening

provari's own scheme, read from the plan 8 grid
([`grid.json`](../guided/measurements/plan8/grid.json), `goal-v1` strong 20,
`P = 4`, medians): 4 threads take **0.447** of its 1-thread wall over all 20
cells, 0.348 on the 12 cells of 0.5 s or more and 0.89 on the 4 below 0.05 s;
2 threads take 0.678; `deep-win` 0.659 and 0.376. Report 22 found our 1-thread
search to be provari's algorithm with its numbers. If the scheme transfers,
the multi-thread score lands near 1.05 × 0.45 ≈ **0.47**: the goal, with
little margin. An estimate from provari's search, not our measurement.

## Done definition

All readings: cap 10 s, 192 MB per search shared by its threads, one host and
session, `N = 4` readings only on a host with `P >= 4` (`PD19`), threaded
readings with 5 repeats and spread.

1. **Licence.** Every fragment taken from provari `v0.5.0` (`table.rs`,
   `proofs.rs`, `pause.rs`, `dfpn.rs`) keeps its notice, a `Provenance:`
   line and a [`PROVENANCE.md`](../../../PROVENANCE.md) row; licence gate green.
2. **Configuration.** `--threads N` and the TOML key `threads`, a typed
   `Threads` (1..=64), the effective value in `--json`; CLI tests for the
   value, the file key and the errors.
3. **One thread unchanged.** [`tree-v1`](../../../bench/golden/tree-v1.json)
   48/48; `identity.py --repeat` counters and `.pvr` bytes identical on the
   guard cells; `goal-v1` strong wall A/B at one thread `<= 1.01` against the
   pre-initiative binary after an A/A; `instructions:u` on `core` within
   +0.5% wherever the host has a PMU.
4. **Threaded correctness.** The table and the proofs pass one contract suite
   alone and shared, plus a concurrent stress test in which no read returns a
   value never written for its key; every threaded claim is accepted by both
   checkers; a stress gate of `>= 75` threaded proofs has zero vetoes, no
   panic and no run past cap + 1 s.
5. **Scaling.** `goal-v1` strong geomean wall at `N = 2` and `N = 4` against
   `N = 1`, same binary, per cell and by length band; a reading, not a gate.
6. **Multi-thread score.** `best-v1` strong (24) against the frozen `m1t`
   ([`PD16`](../../decisions.md#pd16--best-against-best),
   [`PD17`](../../decisions.md#pd17--reference-frozen-at-v050)), `470MI`
   defaults: geomean `<= 0.5`, coverage `>=` the reference's, claims accepted,
   held-out no more than 0.15 above strong; the equal-threads line (provari
   `m4t` against `470MI` at 4 threads) stated beside it (question 2).
7. **Default.** One switch plan, if the owner agrees (question 1): the
   single-thread score re-read with `--threads 1`; `identity.py`, `ab.py`,
   the golden and every fixture pass `--threads 1` explicitly.
8. **`C1` debt.** `table.rs` and `proofs.rs` split to the file budget
   ([`PD14`](../../decisions.md#pd14--foundation-carry-overs)).
9. **Closure.** A closing report, the three audits, the status line, the
   ledger rows, and a goal-change row if the goal moves.

## Non-goals

Deterministic threaded search; process portfolios or seed races (~1.2× for 4×
the cores, [`ideas.md`](../../notes/ideas.md) §2); threaded guide inference
inside one node; candidate tablebases; `proof-db` and openings; provari
`v0.5.0`'s ordered proof table and `drop_short` (they change the one-thread
tree: their own plan if ever); table-size work beyond sharing it (L5 may
return after P3, in its own plan); a re-pin, a set edit or a cap change.

## Items

| # | Item | Content |
| --- | --- | --- |
| P1 | **Take-list** | provenance rows for the shared table, the proofs' stretch versions, `pause.rs` and the threading in `dfpn.rs` at `b87d179` |
| P2 | **Split** | `table.rs` and `proofs.rs` to `<= 10 KB` files, no behaviour change (`C1`) |
| P3 | **Shared store** | a `Store` (table, proofs, stop, nodes, full, mates, pause, marks) shared by `Arc`; atomic words in today's bit layout |
| P4 | **Workers** | `--threads N`; per-thread search state, seed and guide fork; shared stop; node and evaluation limits over all threads |
| P5 | **Spread** | the 16-node re-read of a position's children (`REFRESH_AFTER`) and Kaneko's virtual numbers (`busy`, `crowd`) |
| P6 | **Pause** | mates dropped and the filter rebuilt or dropped while the other threads wait |
| P7 | **Driver** | `run_bench.py --candidate-threads N`; `ab.py --cpu` takes a CPU list (it pins one CPU today); tests |
| P8 | **Readings** | host re-baselines, scaling, stress claims, the opt-in multi-thread reading and the equal-threads line |
| P9 | **Default switch** | after question 1; its own plan |
| P10 | **Closure** | audits, docs, status, ledger |

## Risks

| Risk | Mitigation |
| --- | --- |
| A torn read invents a win | table check bits mixed with the second word; proofs read under stretch versions; stress test; both checkers on every claim |
| Atomics or `together` branches cost the one-thread path | gate 3; fallback: sharing becomes a type parameter |
| The scheme does not transfer to our tree | plan 1 stop rule on `deep-win`; per-cell comparison with provari's grid |
| Short cells hold the geomean up (0.89 at 4 threads for provari) | inside the 0.47 estimate; never removed from a set |
| The host has fewer than 4 cores (plan 20's container had 1) | probe first; read `N` only up to `P`; a `P != 4` score says so |
| Thread noise hides a 5% effect | 5 repeats, spread, an A/A at `N = 4` |
| A pause deadlocks or a helper panics | provari's `Part` guard; the no-hang gate |
| The 69 MB network copied per thread | loaded once, shared by `Arc` |

## Plan 2 inputs

Superseded 2026-12-08 by the plan 2 probe: the `18985` tail is the search's
own, at one thread and in provari, so these arms are not run
([plan2](plan2.md), [`PD24`](../../decisions.md#pd24--all-cores-by-default)).

From comparing `atomic_solver`'s failed parallel initiative with ours
(2026-12-08, consultation). Hypotheses, not measurements.

- **Which part earns 0.379, and does it cause the `18985` stall?** Two arms
  at 4 threads on `goal-v1` strong plus `18985`: (A) `SPREAD` and the
  `REFRESH_AFTER` re-read off; (B) only the root thread may settle the root,
  `atomic_solver`'s coordinator-only shape. An arm that moves 0.379 towards
  0.6–1.0 is the lever.
- **Table pressure.** `atomic_solver` suspected four threads filling one
  fixed table drove its bad runs (its `reexamination.md` §2; its later data
  weakened it there). Cheap here: `18985` at 4 threads, `--memory` 192
  against a larger label.
- **Count stalls, not medians** ([`gotchas.md`](../../gotchas.md#product-growth-prd-2026-11-24)).

## History

| Date | Session | Result |
| --- | --- | --- |
| 2026-12-07 | opening | initiative and [plan1](plan1.md) drafted; two Goal questions open (dashboard) |
| 2026-12-08 | plan1 execution | P1–P8 done, all gates pass: one thread byte-identical (A/B 1.0007), 4 threads 0.379 of one, opt-in `best-v1` 0.3859, `m4t` line 0.921; `18985` stalls in 4 of 28 4-thread runs ([report1](report1.md)) |
| 2026-12-08 | consultation | why threads work here and failed in `atomic_solver`; three plan 2 inputs recorded above |
| 2026-12-08 | plan2 drafted | question 1 answered yes (`PD24`); probe: `18985`'s tail is the search's (one thread 3/10 seeds fail, provari 2/10); [plan2](plan2.md) switches the default (P9) |
| 2026-12-08 | plan2 execution | P9 done, all gates pass: default = available cores; `--threads 1` byte-identical; `best-v1` with defaults **0.3867** (goal met on this host), held-out 0.4112; single-thread 1.0340; `18985` stalls 2 of 60; 356/356 stress proofs accepted ([report2](report2.md)) |
| 2026-12-08 | plan3 drafted | new 8-core host: default is 8 threads, table 72 MB; [plan3](plan3.md) re-measures both scores, then closes if the goal holds |
| 2026-12-08 | plan3 execution, closure | P8 on 8 cores: defaults **0.2447** (goal holds), single-thread 1.0828 (short-cell start-up), `18985` 2 of 60; audits 5–7; `PD25`; closed ([report3](report3.md)) |
