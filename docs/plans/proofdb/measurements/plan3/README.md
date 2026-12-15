# Plan 3 measurements — B3 crash safety

Execution session, 2026-12-15, host `06a1b06b0f59` ([`env.json`](env.json)):
aarch64, 8 CPUs, 16 KB pages, rustc 1.100.1, LLVM 23.1.5. Preflight tree was
clean at `ce4028a`; the baseline `make test` was green (122 prover lib tests,
83 Python tests); no product path called the store. This plan books no timing
row, ledger row or warm factor.

## Scope and code

Only `crates/atomic-470m1/src/store/**`, docs and this directory changed. No
format byte, `.pvr`, checker, rules, search, CLI, app, dependency or
`Cargo.lock` change; no new public API. Non-test store files stay under
10 KB:

| File | Bytes | Change |
| --- | ---: | --- |
| `frame.rs` | 9,273 | first-create commit now syncs its parent directory via `IoOp::SyncDir`, removing the file if that sync fails; shared `directory_of`, test-only dir-sync counter |
| `compact.rs` | 5,720 | reuses `frame::directory_of` (no behavior change) |
| `mod.rs` | 8,817 | `#[cfg(test)] mod crash_tests;` |
| `crash_tests.rs` | 29,803 | test-only module: cut/bitflip matrices, field corruptions, dir-sync guard, killed-process harness |

`error.rs`, `record.rs`, `crc.rs` and `tests.rs` are unchanged. The first
directory-sync test failed before the hardening (`dir_syncs` 0, expected 1)
and passed after it.

## Commands and gates

| Command / gate | Result |
| --- | --- |
| `make test` | green: fmt, clippy `-D warnings`, licence, workspace tests (127 prover lib tests passed, 3 ignored slow harness tests), 83 Python tests |
| `make doc` | green |
| `make test-full` | green: ignored tests including the 3 crash-harness tests, unsafe-feature gate, veto (all fixtures accepted, all controls rejected) |
| One-thread / `.pvr` regression | unchanged: no product path calls `store`, no search/proof/app file touched; full suite includes existing golden and proof tests |

## Recovery matrix

Fixture files are built from raw header/frames: a new-file first commit (12-byte
header + one 2-record frame, 64 bytes) and a two-frame file (116 bytes).

- **Cuts:** 65 cuts of the first-commit file and 117 cuts of the two-frame
  file (182 total). Cuts `< 12` fail `TruncatedHeader` at offset 0; cuts inside
  a frame are ignored and counted (102 tail cuts, 0 facts before the first
  frame and the first frame's facts before the second); complete cuts load
  every fact. A failed open leaves the file bytes unchanged; every torn tail
  is repaired by the next commit (ignored tail 0, all facts kept).
- **Trailing garbage:** 5 bytes shorter than a frame header are ignored and
  counted; next commit drops them and keeps all facts.
- **Raw single-bit flips:** all 928 flips over the 116-byte two-frame file:
  96 header bits (64 `InvalidMagic` offset 0, 16 `UnsupportedFileVersion`
  offset 8, 16 `InvalidHeaderReserved` offset 10), 128 frame-header bits
  (`BadFrameLength` at the frame offset), 704 record/frame-checksum bits
  (`FrameChecksum` at the frame offset). Every flip fails typed with path,
  offset, cause and remedy, leaves file bytes unchanged and yields no wrong
  entry; the recovery branch accepts only an ignored tail with earlier facts.
  No flip was an ignored tail in this complete fixture.
- **Recomputed frame CRC:** all 640 single-bit flips in the four records'
  bytes after rewriting the frame CRC fail `RecordChecksum` at the exact
  record offset (20, 40, 72, 92), bytes unchanged.
- **Record-field corruption with valid record and frame CRCs:** 14 fixtures
  (7 cases × frame1 record 0 at offset 20 and frame2 record 1 at offset 92):
  record version 2, reserved 1, move kind 7, move with equal origin and
  destination, length 1024, limit 100, limit 254, each typed at its exact
  offset with path, cause, remedy, bytes unchanged.

## Killed-process harness

A test-only child mode in the prover test binary (`crash_child_worker`) loops
large commits (8,192-record frames, 163,852 bytes) or compactions; the parent
waits on the in-flight marker plus file growth or a non-empty temp file and
sends `Child::kill` (SIGKILL). Fixed bounded trials: 8 commit kills and 8
compaction kills. Each trial starts with a 3-fact two-frame committed prefix
and a 3,006-byte sibling `.pvr` fixture.

- **Commit kills:** every trial preserved the prefix facts, loaded only
  complete frames (no partial frame in live facts), ignored/counted any torn
  tail and repaired it on the next commit, and left the sibling `.pvr`
  byte-identical. Observed sample run: 8/8 killed with the marker and file
  growth present (append in flight), 8/8 torn tails, 0 complete extra frames
  (an earlier sample: 7/8 in flight, 6 torn tails, 2 complete extra frames —
  a kill may land before or after a write finishes; every state satisfies
  the invariants).
- **Compaction kills:** each target reopened as either the old whole file or
  the new canonical whole file; all live facts exact. Sample run: 4 old
  target, 4 new target, 8/8 left a stale temp ignored by reopen and removed
  by the next compaction (which also produced the new bytes); sibling `.pvr`
  byte-identical every trial.

## Test names

Fast (`cargo test`):
`recovery_matrix_covers_every_cut_and_repairs_tails`,
`trailing_garbage_shorter_than_a_frame_header_is_ignored`,
`bitflip_matrix_rejects_every_flip_without_wrong_facts`,
`record_field_corruptions_with_valid_crcs_fail_typed`,
`first_create_commit_syncs_the_parent_directory`.

Slow (`#[ignore = "slow: ..."]`, run by `make test-full`):
`killed_commits_preserve_the_committed_prefix_and_sibling_proof`,
`killed_compactions_leave_old_or_new_whole_and_clean_stale_temps`,
`crash_child_worker` (child harness entry, no-op without its env mode).

## Blind spot

Process kill (`SIGKILL`) is not power loss: the store's fsync calls are made
(the new first-create parent-directory sync is guarded by a test-only
counter), but torn writes and reordering on power failure are not simulated.
The deterministic cut and bitflip matrices cover every byte position; the
kill harness checks only invariants true at every kill point.
