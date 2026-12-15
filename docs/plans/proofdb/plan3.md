# Plan 3 — B3: crash safety

**Item:** B3 ([initiative](initiative.md)).
**Session:** plan 2026-12-15. **Status:** planned.
**Report:** [`report3.md`](report3.md); evidence in `measurements/plan3/`.

## Goal

Prove and harden the store's crash safety on top of B2's core: atomic
commits and compaction under process kill; recovery from torn, truncated and
corrupt tails; systematic bitflip rejection; typed errors with path, offset,
cause and remedy; no failed or killed store operation changes earlier
committed entries or a sibling `.pvr`. No format, `.pvr`, checker, rules,
search, CLI or app change.

**Readback.** Goal: the fastest win prover, twice provari at its best.
Headline **0.7345x** provari's time on one thread (host `0aa5dec9aa8f`), goal
**0.2354x** all cores, guard **0.9396x**. This plan cannot move them: no
product path calls the store; it claims no speed and books no ledger row.

**Expected.** No gain; a product capability and the crash-safety base for
B4–B6. A format change is not expected; a kill or bitflip that finds a
recovery gap is fixed in the store and recorded.

## Probes (read-only, 2026-12-15)

| Fact | Value |
| --- | --- |
| Store core | `store/{mod,error,crc,record,frame,compact}.rs`; 122 prover lib tests; no product path calls the store |
| Existing recovery | `frame::append` drops an ignored tail, appends one frame and syncs; failed write/cleanup restores the earlier prefix; compaction writes a temp, syncs, renames and syncs the directory |
| Existing tests | all cuts of one 2-record second frame; spot corruption at frame/record offsets; failed open/encode paths; no killed process |
| Gaps | no killed-process harness; no systematic bitflip matrix; no kill-during-compaction test; first-create commit syncs the file but not its parent directory (compaction does); no sibling-`.pvr` invariance test |
| `.pvr` writer | `app::write::atomic` uses temp + sync + rename and has a failed-write test; no change planned |

## Scope (Detail)

- **Tests.** New `#[cfg(test)]` module `store/crash_tests.rs` beside the
  store tests; no new binary, crate, dependency, script or product API.
  `.pvr` safety is tested beside the store; `app::write` is untouched.
- **Deterministic recovery matrix.** From raw multi-frame files: every cut
  of the header, first and second frames (including a new-file first commit),
  and every single-bit flip in the header, frame headers, records and
  checksums; record-field corruptions with a recomputed frame CRC. Each open
  either returns the typed error at its exact offset with path, cause and
  remedy, or ignores only an incomplete/corrupt tail. Never a silent drop,
  panic or wrong fact; a failed open leaves the file bytes unchanged; the
  next commit repairs a torn tail.
- **Killed-process harness.** A test-only child mode in the prover test
  binary loops commits of frames large enough to span writes, then
  compactions; the parent waits for the commit/compaction to be in flight
  (file growth or temp file present) and kills it (`Child::kill`, SIGKILL)
  across fixed bounded trials. Before each run the file has a known committed
  prefix of facts and a sibling fixture `.pvr`. After each kill: reopen loads
  every earlier committed fact and no partial frame; a torn tail is ignored
  and counted; compaction leaves the old or new file whole; stale temps are
  ignored and removed by the next compaction; the sibling `.pvr` bytes are
  identical. No wall-dependent correctness assertion.
- **Store hardening.** Only what the matrix finds, expected to be a parent
  directory sync after a first-create commit (reusing `IoOp::SyncDir`, no new
  format or API); a fix starts with a failing test and keeps files under
  ~10 KB.
- **Evidence.** `measurements/plan3/env.json` (`PD19`) and `README.md` with
  host, commands, matrix counts (cuts, bit flips, kill/compaction trials,
  observed states) and test names. No timing row, ledger row or warm claim.

## Non-goals

`prove --db`, coordinator, batching and warm reads (B4); `db` commands and
export (B5); warm/cold readings (B6); changing v1 bytes, version, `.pvr`,
checker, rules, search, app config/CLI/defaults or dependencies; resumable
search; any claim from a store entry; multi-process writers (B4 owns the
single coordinator); a fault-injection library.

## Steps

0. **Preflight (15 min).** Clean tree; `measurements/plan3/env.json`; `make
   test` baseline; confirm no store caller; re-read `design.md` §1–2.
1. **Recovery matrix (60 min).** Raw cut and header/tail corruption tests:
   expected error table, exact offsets, unchanged file on failed open, tail
   repair on the next commit.
2. **Bitflip matrix (45 min).** Every single-bit flip over a small
   multi-frame file plus record-corruption fixtures with a valid frame CRC;
   assert typed errors/remedies and earlier-fact invariants.
3. **Kill harness (65 min).** Child mode, commit-kill and compaction-kill
   loops, in-flight markers, sibling `.pvr` fixture, fixed trials; mark the
   slow harness `#[ignore = "slow: ..."]` for `make test-full` if needed.
4. **Hardening (30 min).** Add the first-create parent-directory sync (or any
   gap the matrix finds), failing test first; keep non-test files ≤ ~10 KB
   and v1 bytes/API unchanged.
5. **Docs and report (35 min).** Measurement README, `report3.md` last, then
   initiative history and dashboard status (plan 3 done, plan 4 next).

**Effort** ~3.5 h. Overrun: cut trials, never a gate.

## Gates (pre-registered, in order)

1. **Boundary.** Only `crates/atomic-470m1/src/store/**`, docs and
   `measurements/plan3/` change; no format byte, `.pvr`, checker, rules,
   search, CLI, app, dependency or `Cargo.lock` change; `make test` and
   `make doc` green.
2. **Truncation and corruption.** Every cut before a complete frame is
   ignored and counted with earlier facts intact; every corrupted complete
   frame/record fails typed at its exact offset with path, cause and remedy
   (only tail bytes are ignored); no silent drop, wrong fact or panic;
   failed open leaves file bytes unchanged; next commit repairs a torn tail.
3. **Bitflip.** Every single-bit flip of the multi-frame fixture either
   fails typed or is in an ignored tail preserving earlier facts; record
   field errors are reached with a valid frame CRC; no flip yields a wrong
   entry. Any mismatch stops.
4. **Killed process.** Every commit-kill and compaction-kill trial preserves
   all earlier committed facts, drops no partial frame into live facts,
   leaves compaction's target old or new whole, leaves stale temp cleanup to
   the next compaction, and leaves the sibling `.pvr` byte-identical. At
   least one commit-kill trial is killed with an append in flight. Any lost
   fact, corrupted `.pvr` or panic stops.
5. **No regression.** No product path calls the store; `tree-v2` 48/48,
   one-thread counters and `.pvr` bytes unchanged; no bench/ledger/warm
   claim; `make test-full` green (including the slow kill harness, veto,
   differential and unsafe-feature gate).
6. **Closure.** `report3.md` opens with the owner summary and maps every
   gate to evidence; measurement README, initiative history and dashboard
   updated (plan 3 done, plan 4 next).

**Stop rule.** A format change, silent drop, lost earlier fact, corrupted
sibling `.pvr`, untyped failure or gate 1 diff stops; no gate is weakened.

## Owner questions

None. Crash-test module shape, matrix and trial counts, and the
first-create directory sync are Detail and recorded; the owner may veto.

## Risks

A kill may land between commits: the deterministic cut/bitflip matrix proves
every recovery state and the kill harness asserts only invariants true at
every kill point. The harness could be slow: bounded trials, and an ignored
slow test runs in `make test-full`. Test code must not add a product path or
change bytes. Process kill is not power loss: the tested guarantee is
rollback/prefix recovery plus the store's fsync calls, recorded as a blind
spot. No store entry is a claim; B4 wires search and `.pvr` output.
