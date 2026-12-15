# Report 4 — B4: prove integration

**Plan:** [plan4](plan4.md). **Session:** execution, 2026-12-15.
**Elapsed time:** ~35 min (preflight 5, surface 5, seam 5, coordinator 4,
wiring/tests 6, evidence/docs 10). **Status:** executed; gates 1–7 pass.

## Owner summary

1. **Did it work?** Yes. The proof database is now wired into `prove`: a
   named database records accepted proofs during a cold run and supplies
   saved proofs during a warm run, while a run without a database is
   unchanged.
2. **Where are we?** Headline **0.735x** provari's time on one thread
   (previous 0.735x, target below 1.0x, met), goal **0.235x** all cores
   (target 0.5x or less, met here), guard **0.940x** (target 1.05x or less,
   met). The plan books no score.
3. **Surprise.** A warm saved root proof settles the search at zero nodes;
   the export walk still finds and uses the saved proof lines. A stale shared
   profile made the candidate read 5% slower until both sides were built
   with fresh profiles; the fair difference is 0.1%.
4. **Needed from you.** Nothing. New files, coordinator shape, counter
   definitions and test strategy were Detail and recorded; you may veto.
5. **Next.** Plan 5 adds the `db` commands: stats, verify, export and compact.

## Goal and readback

Goal: wire the store into `prove` — opt-in `--db PATH` / `[prove] db`, cold
adds through one coordinator in batched frames, warm reads for root/inner
lookups and export, typed errors and `--json` counters; with no database the
current path, counters and bytes are unchanged. **Met.**

Readback: goal the fastest win prover, twice provari at its best; headline
**0.7345x** one thread (host `0aa5dec9aa8f`), goal **0.2354x** all cores,
guard **0.9396x**. No default path uses the database; no score moved and no
ledger row was booked.

## Results

Evidence: [`measurements/plan4/`](measurements/plan4/README.md), host probe
[`env.json`](measurements/plan4/env.json), builds, warm, stress, identity and
A/B files there. Preflight: clean tree at `125889e`; `make test` and
`make doc` green; plain bundled release `511b65c7…91fa9fb`.

**Surface (Detail).** `ProveArgs`/`ProveTable`/`ProveConfig` gain `db`
(flag beats TOML, default null); `write::check_target` runs before search for
a missing parent or directory target (exit 2), a corrupt existing file is the
typed `store::Error` (exit 3 via new `Error::Store`), and a missing path opens
empty and is created on the first commit. `--json` always carries
`config.db` (path or null) and `db` (object with all 12 fields, or null);
text adds `db=<path>` only when set, leaving the no-db config line unchanged.

**Seam and seam tests.** `proofs::ProofSink` is a monomorphised trait with a
`NoSink` default: `accept` fires only when `Proofs::insert` reports
`Written` (not dominated/equal, raw full key including 0/`u64::MAX`), `warm`
answers an in-memory proof-table miss after the table filter, and `stopped`
lets a writer failure stop every thread at the tick. `Dfpn` gains the default
third type parameter; `proof_at` keeps the same in-memory path and consults
`warm` only on a miss. `NoSink` compiles to nothing in the no-db path.

**Coordinator and store.** New `store/snapshot.rs` gives a sorted immutable
snapshot matching `Store::get` (raw keys, shortest holding at the counter).
New `store/coordinator.rs` opens/validates, captures `entries_loaded` and
`ignored_tail_bytes`, auto-compacts on the B1 trigger, starts one writer
thread over a channel, and batches commits at 4096 records or 100 ms after
the first pending entry; finish drains and joins before the root proof is
encoded. The first store error sets the shared stop flag and returns exit 3
before any result or new/changed `.pvr`; earlier frames stay intact. A
`Batch` state machine takes injected times in tests; no wall-dependent
correctness assertion.

**Prove wiring.** `src/app/commands/prove/db.rs` holds the app session: it
implements `ProofSink` over the coordinator and snapshot, counts root and
inner lookups/hits and distinct `entries_used`, converts `Fact` ↔ `Proof`,
and returns the JSON counters after search and export. `prove.rs` runs one
generic search body for `NoSink` and the database sink; root lookup runs
before search; drain runs before `.pvr` encoding/result; result adds `db`.
No format, checker, rules, search-default, dependency or `Cargo.lock` change.

**Tests.** `make test` green (137 prover lib tests including 10 new store/
proof table/dfpn tests; 83 Python tests); `make test-full` green including
the slow kill harness, the unsafe-feature gate and veto (all
fixtures accepted, all controls rejected); `make doc` green. New
`tests/proofdb.rs` covers flag/TOML/error surface, cold adds, no-win no file,
warm hits and no-hit identity, mismatched entry, threaded stress and `/proc`
commit failure.

## Gates

| Gate | Result | Evidence |
| --- | --- | --- |
| 1 Boundary | pass: only `store/**`, `proofs/**`, `dfpn/**` seam, app CLI/config/error/prove (+ `prove/db.rs`), `tests/proofdb.rs`, docs and measurements changed; no format/checker/rules/default/dependency/`Cargo.lock` change; `make test` and `make doc` green | `git status`; measurement README |
| 2 Surface/errors | pass: flag/TOML precedence, bad key/value, missing parent/dir exit 2 before search, corrupt file exit 3 typed with path/offset/cause/remedy, absent `--db` untouched, JSON/text effective config | `tests/proofdb.rs::db_flag_and_config_precedence_and_errors` |
| 3 Cold adds | pass: winning cold run commits before result; reopen matches entries; no-win creates no file; 4096/injected-100 ms batching; auto compaction; counters add up | `cold_run_adds_and_no_win_creates_no_file`; `store::coordinator::tests::{batch_commits_at_the_record_limit_or_after_the_wait, coordinator_commits_batches_at_the_record_limit_and_drains, an_empty_database_creates_no_file_on_finish, auto_compaction_follows_the_dead_record_trigger}` |
| 4 Warm/no-hit | pass: guard 3 + strong 1 warm runs: root hit 1, entries_used/hits > 0, warm nodes 0, exports accepted by our checker and `provari check`; empty/unrelated prefill keeps counters and `.pvr` bytes equal no-db at 1 thread; wrong entry rejected | [`warm/results.json`](measurements/plan4/warm/results.json), [`warm/proofs/`](measurements/plan4/warm/proofs/); `warm_hits_export_and_mismatched_entries`; `dfpn::tests::{a_warm_hit_bypasses_the_table_filter_and_skips_the_search, a_no_hit_warm_source_keeps_the_one_thread_counters}`; `proofs::tests::the_sink_hears_only_facts_actually_written` |
| 5 Concurrency/failure | pass: 4 threaded repeats reload the same entries and both checkers accept each proof; `/proc` commit failure exits 3 with no result and unchanged `.pvr`; store error preserves earlier frames; no panic | [`stress.json`](measurements/plan4/stress.json); `threaded_stress_and_commit_failure`; `a_store_error_preserves_earlier_committed_frames`; `a_failed_commit_sets_failed_and_reports_a_typed_error` |
| 6 No regression | pass: `make test-full` green; identity `tree-v2` 48/48 at CPU 4; no-db long-band A/B geomean **1.00116** (`<= 1.01`), all cells counters and proof bytes equal; no row/ledger/score change | [`identity.json`](measurements/plan4/identity.json), [`ab.json`](measurements/plan4/ab.json), builds/profiles in measurements |
| 7 Closure | pass: report, measurement README, `architecture.md`, initiative history and dashboard updated (plan 4 done, plan 5 next) | this report; docs |

## Scope changes, problems, open parts

- **Scope changes:** none in product behavior. Detail files recorded:
  `store/snapshot.rs`, `store/coordinator.rs` (+ `store/coordinator/tests.rs`),
  `src/app/commands/prove/db.rs`, `tests/proofdb.rs`. `Error::Worker` was
  added to `store::Error` for an unexpected writer-thread exit and
  `Error::Store` to the app error enum. `--db` output uses `db: null` when
  absent.
- **Problems:** none blocking. The committed PGO profile is trained before
  this tree; building the candidate with the parent profile produced 46
  mismatch warnings and read 1.049 on the no-db diagnostic (an artifact, not
  a code change). Profiles were retrained for parent and candidate with the
  same training list digest (`c110f844…`) and both builds show 0 warnings;
  the fair diagnostic reads 1.00116. `pgo/` itself was not changed.
- **Open parts:** none for B4. B5 `db` commands and export; B6 warm/cold
  readings; B7 closure.

## Missing tests

Power-loss reordering (B3 blind spot) and multi-process writers (out of
scope) are not tested. Warm evidence is functional on 4 cells; timing and
larger prefills belong to B6's fixed workloads.

## Next steps

Plan 5 (B5): `db stats/verify/export/compact` commands with typed config,
`--json`, `ProofSource` export and both checkers on every exported proof;
entries remain internal and never claims. Then B6 warm/cold readings and B7
closure.
