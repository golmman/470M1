# Report 3 — B3: crash safety

**Plan:** [plan3](plan3.md). **Session:** execution, 2026-12-15.
**Elapsed time:** ~10 min (preflight 2, matrices 4, harness 2, hardening 1,
docs 1). **Status:** executed; gates 1–6 pass; no product path uses the store.

## Owner summary

1. **Did it work?** Yes. The proof database store now has crash-safety tests
   for every truncation and bit flip, killed commits and killed compactions,
   plus a fix that syncs the parent folder on first create; every gate is
   green.
2. **Where are we?** Headline **0.735x** provari's time on one thread
   (previous 0.735x, target below 1.0x, met), goal **0.235x** all cores
   (target 0.5x or less, met here), guard **0.940x** (target 1.05x or less,
   met). This plan moves no score.
3. **Surprise.** None. The matrix found no recovery gap except the expected
   missing parent-directory sync on a first-create commit; no format byte or
   recovery rule needed changing.
4. **Needed from you.** Nothing. The test module shape, matrix and trial
   counts, and the first-create directory sync were Detail and recorded; you
   may veto them.
5. **Next.** Plan 4 (B4) wires the store into `prove --db`: opt-in database,
   cold adds, warm reads and the single coordinator; with no database the
   current path stays unchanged.

## Goal and readback

Goal: prove and harden the store's crash safety on B2's core — atomic
commits and compaction under process kill, recovery from torn, truncated and
corrupt tails, systematic bitflip rejection, typed errors with path, offset,
cause and remedy, and no failed or killed store operation changing earlier
committed entries or a sibling `.pvr`; no format, `.pvr`, checker, rules,
search, CLI or app change. **Met.** One hardening fix: a first-create commit
syncs its parent directory (and removes the file if that sync fails),
reusing `IoOp::SyncDir`.

Readback: goal the fastest win prover, twice provari at its best; headline
**0.7345x** one thread (host `0aa5dec9aa8f`), goal **0.2354x** all cores,
guard **0.9396x**. This plan cannot move them; no product path calls the
store, it claims no speed and books no ledger row.

## Results

Evidence: [`measurements/plan3/`](measurements/plan3/README.md), host probe
[`env.json`](measurements/plan3/env.json). Preflight: clean tree at `ce4028a`;
no store caller outside `store/**`; baseline `make test` green (122 prover
lib tests, 83 Python tests); `design.md` §1–2 re-read.

**Recovery matrix.** New `#[cfg(test)] mod crash_tests` in
`crates/atomic-470m1/src/store/crash_tests.rs`. Raw header/frame fixtures:
65 cuts of a new-file first-commit file and 117 cuts of a two-frame file (182
total), plus a 5-byte trailing-garbage file. Cuts before 12 bytes fail typed
`TruncatedHeader` at offset 0; cuts inside a frame are ignored and counted
(102 tail cuts) with the earlier facts intact; complete cuts load every fact.
A failed open never changes file bytes; every torn tail is repaired by the
next commit.

**Bitflip matrix.** 928 raw single-bit flips over the 116-byte two-frame
file: 96 header flips (magic/version/reserved typed at 0/8/10), 128 frame
header flips (`BadFrameLength` at frame offsets), 704 record/frame-checksum
flips (`FrameChecksum` at frame offsets). All typed with path, offset, cause
and remedy, file bytes unchanged, no wrong entry. 640 flips in record bytes
after rewriting the frame CRC: all `RecordChecksum` at exact record offsets.
14 record-field corruptions with valid record and frame CRCs (version 2,
reserved 1, move kind 7, equal-square move, length 1024, limit 100, limit
254) fail typed at their exact record offset in both frames. No flip yielded
an accepted wrong fact.

**Kill harness.** Test-only child mode `crash_child_worker` in the prover
test binary loops 8,192-record commits or compactions; the parent waits for
the in-flight marker plus file growth or a temp file, then sends SIGKILL.
Fixed 8 commit-kill and 8 compaction-kill trials, each from a known 3-fact
two-frame prefix with a 3,006-byte sibling `.pvr` fixture. Commit kills:
all prefix facts loaded, only complete frames in live facts, torn tails
ignored and counted and repaired by the next commit, sibling `.pvr`
byte-identical; sample run 8/8 killed with an append in flight and 8/8 torn
tails (an earlier run landed 7/8 in flight, 6 torn and 2 complete extra
frames). Compaction kills: target must be old whole or new whole (4/4 each
in the sample run); all live facts exact; stale temps ignored on reopen and
removed by the next compaction; sibling `.pvr` byte-identical. The three
slow tests carry `#[ignore = "slow: ..."]` and run in `make test-full`.

**Hardening.** A failing test `first_create_commit_syncs_the_parent_directory`
showed `dir_syncs` 0 on the first create; `frame::append` now calls
`sync_directory` (`IoOp::SyncDir`) after syncing a newly created file and
removes the file if that sync fails, so a retry can recreate it. Appends to
an existing file do not sync the directory. `compact.rs` reuses the shared
`frame::directory_of` (no behavior change). Non-test store files stay under
~10 KB (`frame.rs` 9,273 bytes); no unwrap/expect/panic outside tests; no new
public API.

**Tests and commands.** `make test` green (127 prover lib tests passed, 3
ignored slow tests; 83 Python tests), `make doc` green, `make test-full`
green including the slow kill harness, unsafe-feature gate and veto (all
fixtures accepted, all controls rejected). No search, proof, checker, rules,
app, CLI, dependency or `Cargo.lock` file changed.

## Gates

| Gate | Result | Evidence |
| --- | --- | --- |
| 1 Boundary | pass: only `store/**`, docs and `measurements/plan3/` change; no format byte, `.pvr`, checker, rules, search, CLI, app, dependency or `Cargo.lock` change; `make test` and `make doc` green | `git status`; measurement README; test logs |
| 2 Truncation and corruption | pass: 182 cuts; every pre-header cut typed `TruncatedHeader`; every cut inside a frame ignored and counted with earlier facts; 14 field corruptions typed at exact offsets with path, cause, remedy; failed opens leave bytes unchanged; every torn tail repaired by next commit | `recovery_matrix_covers_every_cut_and_repairs_tails`, `trailing_garbage_shorter_than_a_frame_header_is_ignored`, `record_field_corruptions_with_valid_crcs_fail_typed` |
| 3 Bitflip | pass: 928 raw flips and 640 recomputed-frame-CRC flips all typed at exact offsets with file bytes unchanged; no flip yields a wrong entry; record field errors reached with valid frame CRC | `bitflip_matrix_rejects_every_flip_without_wrong_facts`, `record_field_corruptions_with_valid_crcs_fail_typed` |
| 4 Killed process | pass: 8 commit kills and 8 compaction kills; all prefix facts kept, no partial frame in live facts, torn tails ignored/counted, compaction target old or new whole, stale temps cleaned next compaction, sibling `.pvr` byte-identical; at least one commit kill with append in flight | `killed_commits_preserve_the_committed_prefix_and_sibling_proof`, `killed_compactions_leave_old_or_new_whole_and_clean_stale_temps`; measurement README |
| 5 No regression | pass: no product path calls the store; no bench/ledger/warm claim; existing one-thread golden and proof tests included in green `make test-full` | `git status`; full test log; measurement README |
| 6 Closure | pass: report, measurement README, initiative history and dashboard updated (plan 4 next) | this report; `measurements/plan3/README.md`; `initiative.md`; `docs/plans/README.md` |

## Scope changes, problems, open parts

- **Scope changes:** none. Detail choices recorded: test module
  `store/crash_tests.rs`; fixture sizes and matrix counts; fixed 8+8 kill
  trials with a test-only child test mode and in-flight marker; first-create
  parent-directory sync using `IoOp::SyncDir` with file removal on sync
  failure; a test-only directory-sync counter in `frame.rs`. The owner may
  veto.
- **Problems:** none blocking. Process kill is not power loss: fsync calls
  are made and the new directory sync is guarded structurally, but power-loss
  reordering is a recorded blind spot.
- **Open parts:** none for B3. B4 `prove --db` integration, coordinator and
  warm reads; B5 `db` commands and export; B6 warm/cold readings; B7 closure.

## Missing tests

Power-loss simulation and multi-process writers are out of scope (B4 owns the
single coordinator); no other missing test identified for B3.

## Next steps

Plan 4 (B4): opt-in `prove --db` integration with the single coordinator,
cold adds and warm reads, keeping the absent-database path unchanged. Then B5
commands/export, B6 warm/cold readings, B7 closure.
