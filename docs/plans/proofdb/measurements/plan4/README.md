# Plan 4 measurements — B4 prove integration

Execution session, 2026-12-15, host `06a1b06b0f59` ([`env.json`](env.json)):
aarch64, 8 CPUs (CPU 4 pinned), 16 KB pages, rustc 1.100.1, LLVM 23.1.5.
Preflight tree was clean at `125889e`; baseline `make test` and `make doc`
were green. No ledger row, scoreboard change or warm speed factor is booked.

## Scope and builds

Only `store/**` (`coordinator`, `snapshot`, `error` and tests), `proofs/**` and
`dfpn/**` (sink/warm seam), app `cli`, `config`, `error`, `commands/prove`
(+ `prove/db.rs`), `tests/proofdb.rs`, docs and this directory changed. No
format, checker, rules, search default, dependency or `Cargo.lock` change;
non-test files stay under ~10 KB except `error.rs` (10.3 KB).

| Artifact | Value | Evidence |
| --- | --- | --- |
| Plain bundled release | `511b65c7…91fa9fb`, no PGO | [`build-plain.json`](build-plain.json) |
| Warm/identity binary | the plain bundled release above | `warm/results.json`, `identity.json` |
| Baseline A/B | `2c2864bd…d765c83`, parent profile `b7ef3d8b…`, 0 warnings | [`build-base.json`](build-base.json), [`pgo-parent.json`](pgo-parent.json) |
| Candidate A/B | `6d780fb2…baee7b`, candidate profile `bf2ce4bd…`, 0 warnings | [`build-cand.json`](build-cand.json), [`pgo-candidate.json`](pgo-candidate.json) |
| Stale-profile check | candidate with parent profile: 46 mismatch warnings | [`build-cand-parent-profile.json`](build-cand-parent-profile.json) |

Both profiles were trained with `scripts/pgo_train.sh` on this host, 10
runs / 10 `.profraw`, train-list digest `c110f844…`; LLVM 23.1.5 `llvm-tools`
was installed in the session. The committed `pgo/` pair was not changed.
The shared parent profile read **1.049** on the no-db long band with 46
stale-profile warnings (a recorded artifact, not a code result); the fresh
per-tree profiles match the speed plan 6 pattern.

## Gates and evidence

| Gate | Result | Evidence |
| --- | --- | --- |
| 1 Boundary | pass: only allowed paths; `make test` and `make doc` green | `git status`; full test log |
| 2 Surface/errors | pass: flag/TOML precedence, bad key/value, missing parent/dir exit 2, corrupt file exit 3 typed, absent `--db` untouched, JSON/text config | `tests/proofdb.rs::db_flag_and_config_precedence_and_errors`; [`../../report4.md`](../../report4.md) |
| 3 Cold adds | pass: accepted facts commit before result, reopen matches, no-win creates no file, 4096/time batching, auto compaction | `tests/proofdb.rs::cold_run_adds_and_no_win_creates_no_file`; `store::coordinator::tests::{batch_commits_at_the_record_limit_or_after_the_wait, coordinator_commits_batches_at_the_record_limit_and_drains, an_empty_database_creates_no_file_on_finish, auto_compaction_follows_the_dead_record_trigger}` |
| 4 Warm reads/no-hit | pass: 4/4 warm root hits and exports accepted by both checkers; empty/unrelated prefill counters and `.pvr` bytes equal no-db; wrong entry rejected | [`warm/results.json`](warm/results.json), [`warm/proofs/`](warm/proofs/); `warm_hits_export_and_mismatched_entries`; `dfpn::tests::{a_warm_hit_bypasses_the_table_filter_and_skips_the_search, a_no_hit_warm_source_keeps_the_one_thread_counters}` |
| 5 Concurrency/failure | pass: 4 threaded repeats reload equal entries and both checkers accept; simulated `/proc` commit failure exits 3 with no result and unchanged `.pvr`; earlier frames survive a store error | [`stress.json`](stress.json); `threaded_stress_and_commit_failure`; `a_store_error_preserves_earlier_committed_frames`; `a_failed_commit_sets_failed_and_reports_a_typed_error` |
| 6 No regression | pass: `make test-full`, identity 48/48, no-db A/B **1.00116** (`<= 1.01`), counters and proof bytes equal, no row | [`identity.json`](identity.json); [`ab.json`](ab.json) |
| 7 Closure | this README, `report4.md`, `architecture.md`, initiative history and dashboard | docs |

## Warm/cold evidence

`warm.py` is a one-off functional driver (PD22: no bench tool reads `--db`
yet; B6 owns warm/cold readings). It ran the plain release binary with
`--guide hand --threads 1 --json`: cold prefill into a fresh database, then a
warm run of the same root with `--proofs`. All four warm runs found the win
with `root_lookups = root_hits = 1`, `entries_loaded = cold entries_added`,
positive `entries_used` and `hits`, and exported `.pvr` accepted by
`470MI check` and `provari check`:

| Cell | Role | Cold nodes | Warm nodes | Entries used | Hits | Both checkers |
| --- | --- | ---: | ---: | ---: | ---: | --- |
| `core` | guard | 373,304 | 0 | 1,020 | 1,033 | true |
| `1eb80b92f92c` | guard | 80,171 | 0 | 336 | 342 | true |
| `db6a741c723f` | guard | 4,278,284 | 0 | 4,772 | 4,847 | true |
| `4445f150cfad` | strong | 138,058 | 0 | 300 | 303 | true |

Warm nodes are 0 because the root fact settles the search; the walk's export
lookups are the inner hits. No timing factor is claimed (warm is not cold).

## No-db diagnostic

`bench/identity.py --expect bench/golden/tree-v2.json --cpu 4` matched
**48/48** searches (`identity.json`). `bench/ab.py` on three long-band cells
(`3f93`, `db6a`, `core`), 5 repeats, CPU 4, both binaries built with their
fresh 0-warning profiles and the same train-list digest: candidate/base
geomean **1.00116**, every cell `counters_identical = true`, and every cell's
proof sha256 equal across sides. No row was booked.

## Blind spots

Process kill/power loss stays B3's recorded blind spot; multi-process writers
are out of scope. Warm evidence is functional, not a benchmark; cold and warm
are not compared as a speed factor. The A/B is a diagnostic on this host and
these three cells, not a scoreboard row.
