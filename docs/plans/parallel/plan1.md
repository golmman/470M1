# Plan 1 — P1–P8: provari's shared-table threads behind `--threads N`

**Item:** P1–P8 ([initiative](initiative.md)). **Session:** plan 2026-12-07 →
execution. **Status:** executed 2026-12-08. **Report:** [`report1.md`](report1.md).

## Goal

Port provari `v0.5.0`'s threaded search as an **opt-in** `--threads N`
(default 1), keep `--threads 1` byte-identical, and read how far 2 and 4
threads move our wall, against our own one thread and against provari.

**Readback.** Goal: multi-thread score `<= 0.5`; headline single-thread
1.0477 (plan 20), multi-thread last read 1.519 (plan 9, another host). This
plan books both lines again on its host, unchanged at defaults, and shows the
`--threads 4` reading beside them. **Expected:** that reading near 0.47
(0.45–0.6), from provari's own scaling; the defaults do not move.

## Probes (read-only, 2026-12-07)

| Fact | Value |
| --- | --- |
| Host | aarch64 Apple (SME2), 6 CPUs, cgroup quota 4 (`cpu.max 400000 100000`), `nproc` 4, 15.9 GB, 4 KB pages, container `60c38d6404a7`; **no PMU** (`instructions:u` unsupported). Plan 20's container `c4e248ae7528` had `nproc` 1 |
| Sources at `b87d179` | `src/dfpn.rs` `b3831c53…`, `src/table.rs` `128c9ac2…`, `src/proofs.rs` `1379cc21…`, `src/pause.rs` `79c7c866…` |
| Scheme | shared table and proofs; seed per thread (`SEED_SPREAD`); children re-read after 16 nodes; `busy` marks (2^18 `AtomicU16`), `crowd` +1% per other thread; the first to settle the root stops the others; mates and filter changed under `Pause`; helper stack `STACK` |
| Our layouts | table slot 4×`u32`, provari's 2×`AtomicU64` in the same order (hypothesis: same bits, gate 3 checks); proofs 12-byte unordered (v0.1) against v0.5's 10-byte ordered table |
| Memory | `proofs_needed` is 1.5 MB/s: counted once per thread, `N <= 4` at 10 s keeps `split(192)` = (128, 64) and the 1 MB memo |
| provari scaling (plan 8 grid) | `m2t` 0.678, `m4t` 0.447 over 20 cells; `deep-win` 0.659 / 0.376 |

## Design (Detail decisions, recorded)

1. **Store and worker.** `Store` holds the table, proofs, stop flag, shared
   nodes, `full`, `mates_kept`, `Pause` and the `busy` marks, behind `Arc`. A
   worker is today's per-search state (path, histories, buffers, scratch,
   guide, budget). At `N = 1` no thread starts and no `together` branch runs;
   worker 0 is the calling thread.
2. **Table.** Slots become two `AtomicU64` in today's bit order, `Relaxed`;
   check bits mixed with the second word and filter bits set by `fetch_or`
   only when shared (provari).
3. **Proofs.** Our 12-byte layout as three `AtomicU32`, read and written
   under provari's stretch versions only when shared; `drop_mates` and the
   filter rebuild or drop run under `Pause`. The ordered table is not taken.
4. **Guide.** `Guide::helper(&self) -> Self` forks a thread's guide: model and
   network behind `Arc`, accumulators, refresh cache and memo per thread; the
   automatic memo is split evenly over the threads, rounded down to a power
   of two, so `N = 1` keeps 1 MB.
5. **Seeds, stop, limits.** Thread `k` takes `seed + k·SEED_SPREAD`; thread 0
   is today's. One shared stop flag; `--nodes`/`--evals` count the store's
   total as provari flushes it (exact at `N = 1`).
6. **Edges.** Thread 0 alone reports progress, with the store's nodes; the
   proof is exported after the join, on one thread, from the shared proofs.
7. **Fallback.** If gate 3's A/B misses through a `together` branch, sharing
   becomes a type parameter in this plan, before Stage B's readings.

## Steps

**Stage A — one thread, no behaviour change.**

1. P1: `PROVENANCE.md` rows; notices and `Provenance:` lines.
2. P2: split `table.rs` (table, filter, pages) and `proofs.rs` (entry, table)
   to `<= 10 KB`.
3. P3: atomic words, `Store`, `Arc` guide data. Gate 3.

**Stage B — threads.**

4. P4: workers; `--threads` flag, TOML key, `Threads` value, `--json` field.
5. P5 and P6: refresh, `crowd`, `busy`, `Pause`, helper stack.
6. Tests: one contract suite for the table and the proofs alone and shared;
   a stress test (4 threads, random puts and gets over few keys, every read a
   miss or a value written for that key); CLI and config tests; a threaded
   `prove --proofs` test checked by our checker.
7. P7: `run_bench.py --candidate-threads N`; `ab.py --cpu` takes a
   `taskset` list (`0-3`); it pins every run to CPU 1 today, which would
   confine all threads to one core. Tests for both.
8. Readings, then `report1.md`.

## Readings (in order, one process at a time)

0. **Preflight.** `make test-full`; probe the host into `env.json`; build the
   pre-plan binary with `scripts/build_bin.sh`. If `P < 2`, run Stage A and
   reading 1 only; if `P < 4`, read `N` only up to `P` and say so.
1. **Re-baseline** (`PD19`, pre-plan binary, before any lever):
   `make bench-goal-default` (single-thread line, 3 repeats) and
   `make bench-best-default` (multi-thread line, 5 repeats); both rows booked.
2. **One thread:** `identity.py --expect bench/golden/tree-v1.json`;
   `identity.py --repeat` on the guard cells; A/A then A/B, `goal-v1` strong,
   5 repeats, `run_bench.py --side cand --baseline-bin`.
3. **Stop rule:** `deep-win` (`db6a741c723f`), `ab.py`, 9 repeats,
   `--threads 2` against `--threads 1`, same binary, `--cpu 0-3` on both.
4. **Scaling:** `ab.py --cpu 0-3`, `goal-v1` strong, `N` = 1, 2, 4, 5
   repeats; an A/A at `N = 4`.
5. **Stress claims:** `goal-v1` strong + held-out at `N = 4`, 3 repeats, each
   with `--proofs`, every `.pvr` through `470MI check` and `provari check`.
6. **Opt-in multi-thread reading:** `best-v1` strong, reference `m1t`,
   candidate defaults plus `--threads 4`, 5 repeats, `--claim`; held-out
   after; the equal-threads line: provari `m4t` against `--threads 4`, same
   session, unstable cells listed.

## Gates (pre-registered)

1. **Provenance.** Rows and notices complete; licence gate green; nothing
   from `/tmp` committed.
2. **Correctness.** `make test-full`; contract and stress tests green; every
   threaded claim accepted by both checkers, zero vetoes in reading 5; no
   panic and no run past cap + 1 s. Any veto stops the plan.
3. **One thread unchanged.** `tree-v1` 48/48 and the `--repeat` bytes
   identical; A/A within 1%; A/B `<= 1.01`.
4. **Stop rule** (`PD23`). `deep-win` median at 2 threads `< 0.75` of one
   thread, else stop before readings 4–6 and report.
5. **Scaling** (reading 4, 4 threads against 1): `<= 0.50` on track;
   0.50–0.65 a finding, the next plan tunes refresh, spread and memo; `> 0.65`
   the scheme did not transfer, no default plan until explained.
6. **Opt-in.** Reading 6 is stated beside the row with coverage, claims and
   spread; it books no row (`bench.md` rule 4).
7. **Scope.** Default stays 1; no set edit, cap change or rewritten row.

## Effort, split rule, report

~6 h: Stage A ~2 h, Stage B ~2.5 h, readings ~1.5 h. If Stage B overruns one
sitting, stop after Stage A and reading 1, report the gates that ran, and
carry Stage B to plan 2: a stated split, not an extension. The report states
the owner summary, goal and verdict, elapsed time, evidence under
`measurements/plan1/`, rows, gates, scope changes, open parts and next steps.

## Risks and non-goals

Non-goals as in the [initiative](initiative.md#non-goals); no default switch.

| Risk | Mitigation |
| --- | --- |
| Torn read invents a win | mixed check bits, stretch versions, stress test, gate 2 |
| One-thread cost | gate 3, design 7 |
| The scheme does not transfer | gate 4, then gate 5's bands |
| No PMU on this host | gate 3 uses identity and wall; `instructions:u` waits for a PMU host |
| A one-CPU pin hides the threads | P7's `--cpu` list; reading 4 states the pin |
