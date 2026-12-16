# Report 7 — B6 follow-up: cold-store overhead and B6 re-read

**Plan:** [plan7](plan7.md). **Session:** execution, 2026-12-16.
**Elapsed time:** ~25 min (preflight 4, probe/builds 8, fix/tests 3, B6 re-read 5, regression 3, docs 2).
**Status:** executed; gates 1–6 pass.

## Owner summary

1. **Did it work?** Yes. With a fresh database one thread now finds all 20 cells
   under the 10 s cap, and warm root-hit finds 20/20 at both thread settings;
   every found proof passed both checkers.
2. **Where are we?** Headline **0.735x** provari's time on one thread
   (previous 0.735x, target below 1.0x, met), goal **0.235x** all cores
   (target 0.5x or less, met here), guard **0.940x** (target 1.05x or less,
   met). This plan books no score; same host, no re-baseline.
3. **Surprise.** Storing, encoding and syncing were not the cost: the search
   handing each fact to the writer through a mutex and channel, both on the
   pinned CPU, cost about 2.8 s; batching that handoff left ~0.3 s overhead.
4. **Needed from you.** Nothing. The seam shape, batching window and tests were
   Detail and recorded; you may veto. Next is B7 closure.
5. **Next.** Run B7 closure: the three audits, closing report, status and
   warm/cold evidence.

## Goal and readback

Goal: remove the cold `--db` overhead that left two one-thread cells unproved
at the fixed 10 s cap, then re-read B6 so cold coverage and the warm root-hit
pass reach 20/20 at both configurations; keep search, format, checker, rules,
defaults, crash-safety contract, ruler, score and ledger unchanged. **Met.**

Readback: goal the fastest win prover, twice provari at its best; headline
**0.7345x** one thread (host `0aa5dec9aa8f`, same host), goal **0.2354x** all
cores, guard **0.9396x**. No default, score, ledger row or headline moved.

## Results

Evidence: [`measurements/plan7/`](measurements/plan7/README.md), host probe
[`env.json`](measurements/plan7/env.json), plain evidence build
[`build.json`](measurements/plan7/build.json), probe
[`probe/`](measurements/plan7/probe/), cold
[`cold/results.json`](measurements/plan7/cold/results.json) and proofs there,
prefill [`prefill.json`](measurements/plan7/prefill.json), warm
[`warm/results.json`](measurements/plan7/warm/results.json) and proofs there,
identity [`identity.json`](measurements/plan7/identity.json), no-db/fresh-db
[`fresh-db.json`](measurements/plan7/fresh-db.json), A/B
[`ab.json`](measurements/plan7/ab.json). Preflight: clean tree at `50f25c6`;
`make test-full`, `make doc` and `make oracle` green; plain bundled evidence
binary `00b3cc9a…4e70e9` (no PGO, 0 warnings), same data/oracle digests.

**Probe and cause.** One-off [`probe/probe.py`](measurements/plan7/probe/probe.py)
(PD22: scratch phase builds make it unsuitable as a reusable workload; the
cold/warm driver stays `bench/proofdb.py`). On the two report-6 misses,
one thread, CPU 4, cap 10 s, 192 MB, seed 0: base no-db finished at 7.20–7.22 s
and 7.79 s; base fresh-db hit 10.05 s unproved. A scratch build where the
writer drops every fact (`drop`: no store, encode, write or sync) still read
9.98 s for `8ac94bdaadd9` (found, added 0) and 10.01 s for `c2bf494a61e0`
(unproved, added 0); `memory` and `nosync` also hit the cap. The cost was the
per-fact sink mutex + channel send and writer wake/receive on the same pinned
CPU, not store work or sync.

**Change (Detail).** `src/app/commands/prove/db.rs` buffers accepted facts in
`Pending` (at most `BATCH_RECORDS = 4096`, or `BATCH_WAIT = 100 ms` after the
first buffered fact when the next fact arrives) and sends one
`Coordinator::add_batch`; `drain` flushes the remainder before the result.
`crates/atomic-470m1/src/store/coordinator.rs` adds `add_batch`; its writer
commits each queued batch as one v1 frame. Record bytes, checksums, format,
idempotent dominance, crash-safe append/sync and typed errors are unchanged;
no proofs/dfpn change. The batching window is bounded by 4096 accepted facts
or 100 ms after the first buffered fact on the next accept, with the remainder
committed by drain before output, and is pinned by deterministic
injected-clock tests
(`pending_batches_at_the_record_limit_or_after_the_wait`,
`batch_commits_at_the_record_limit_or_after_the_wait`,
`add_batch_commits_each_batch_as_one_frame_and_drains`).

**Cold.** 20 cells × 2 configurations, fresh empty `--db` per cell,
`--seconds 10 --memory 192 --seed 0`, plain bundled release, default guide.
Defaults **20/20**; one thread **20/20** (`8ac94bdaadd9` 7.911 s,
`c2bf494a61e0` 8.668 s). All 40 found proofs passed `470MI check` and
`provari check`; all 40 databases verify with `entries_added > 0`,
`root_hits = 0`, `entries_used = 0`, `ignored_tail_bytes = 0`; no factor.

**Prefill.** All 20 one-thread source DBs verified; frames unioned in sorted
cell order and verified; first compact 3,862,878 records → 3,110,837 live
entries (752,041 dead dropped), 77,269,128 → 62,216,788 bytes; second compact
byte-identical; base sha256 `2dec2107…71a45ea`.

**Warm.** Held-out 5: **5/5** at each configuration, all exports accepted by
both checkers, root hits 4/5 at each (the remaining cell uses inner hits and
adds entries). Root-hit pass: **20/20** at each configuration, every run
`root_hits = 1`, `entries_added = 0`, copied database byte-identical, every
exported `.pvr` accepted by both checkers. Base prefill sha changed
`False`; all 90 evidence `.pvr` files (40 cold + 50 warm) accepted by both
checkers. Warm runs are reported apart: no mixed geomean, warm-vs-cold or
warm-vs-provari factor, no ledger row.

**No regression.** `make test-full` green including slow crash/kill tests,
unsafe-feature gate and veto; `bench/identity.py --expect
bench/golden/tree-v2.json --cpu 4` matched **48/48**; one-thread no-db vs fresh
`--db` counters and `.pvr` bytes equal on `4445f150cfad`,
`8ac94bdaadd9` and `c2bf494a61e0`; no-db long-band A/B (3 cells, 5 repeats,
CPU 4) with shared parent profile `473bcf2d…` read **1.00095** (`<= 1.01`),
every cell counters identical and proof bytes equal.

## Gates

| Gate | Result | Evidence |
| --- | --- | --- |
| 1 Boundary | pass: only store coordinator (+ tests), app prove/db.rs, measurements/plan7 and docs changed; no format/checker/rules/search-default/dependency/`Cargo.lock` change; `make test`, `make doc`, licence green | `git status`; test logs |
| 2 Cause and mechanism | pass: probe names the sink-to-writer channel cost; batching targets it; v1 format/record bytes unchanged; crash/kill/truncate/bitflip tests green; drain commits all accepted facts before result; batching window tested deterministically | [`probe/`](measurements/plan7/probe/); `make test-full`; coordinator/app tests |
| 3 Cold coverage | pass: 20/20 at defaults and one thread, fresh DB each, fixed cap/memory/seed, all found proofs accepted by both checkers, every DB verifies with added > 0 and zero hits/used/tail; no factor | [`cold/results.json`](measurements/plan7/cold/results.json), [`cold/proofs/`](measurements/plan7/cold/proofs/) |
| 4 Prefill and warm | pass: 20 sources and union verify; compact preserves live union, second compact byte-identical; held-out 5 reported at both; root-hit 20/20 both with root_hits 1, added 0, unchanged copy, all exports accepted; base sha unchanged; no mixed factor/geomean/row | [`prefill.json`](measurements/plan7/prefill.json), [`warm/results.json`](measurements/plan7/warm/results.json), [`warm/proofs/`](measurements/plan7/warm/proofs/) |
| 5 No regression | pass: `make test-full` green including slow/unsafe/veto; identity 48/48; no-db vs fresh-db counters and bytes equal on all three cells; no-db long-band A/B 1.00095 <= 1.01 with identical counters/bytes; no default or score change | [`identity.json`](measurements/plan7/identity.json), [`fresh-db.json`](measurements/plan7/fresh-db.json), [`ab.json`](measurements/plan7/ab.json) |
| 6 Closure | pass: report opens with owner summary and gate map; measurement README/env/build/results/prefill/proofs complete; architecture updated; initiative history and dashboard say plan 7 done, B7 closure next | this report; [`measurements/plan7/README.md`](measurements/plan7/README.md); docs |

## Scope changes

- **None in product scope.** Detail files changed: `store/coordinator.rs`,
  `store/batch.rs`, `store/mod.rs` and coordinator tests,
  `src/app/commands/prove/db.rs`; one-off probe and fresh-db scripts and
  evidence under `measurements/plan7/`; docs.

## Problems

- **Profile warnings.** The shared parent profile produced 12 mismatch
  warnings on the candidate, all in db/coordinator functions not exercised by
  the no-db training runs; the no-db hot path matched counters and proof bytes
  on every A/B cell. The committed `pgo/` profile was not changed (speed plan
  8 owns staleness).

## Open parts and missing tests

- **Open:** B7 closure (three audits and closing report).
- **Missing tests:** process-kill/power-loss durability remains B3's blind
  spot; the batching window is tested with injected clocks but a process-kill
  mid-sink-buffer case is not added; the A/B is a three-cell diagnostic, not a
  scoreboard row.

## Next steps

B7 closure: run the code/architecture, documentation and workflow audits;
write the closing report; update status and warm/cold evidence.
