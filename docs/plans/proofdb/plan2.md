# Plan 2 — B2: the store core

**Item:** B2 ([initiative](initiative.md)).
**Session:** plan 2026-12-15. **Status:** planned.
**Report:** [`report2.md`](report2.md); evidence in `measurements/plan2/`.

## Goal

Implement the `store` layer core fixed by B1: the `proofdb` v1 header, frame,
record and CRC-32C codec; load and recovery; the live fact map with
idempotent `add`, `get`, dominance and `ANY`; deterministic compaction; stats
and typed `store::Error` naming path, offset, cause and remedy. Contract tests
cover round-trip, limits, dominance, corruption and compaction. No app, CLI,
search or proof change.

**Readback.** Goal: the fastest win prover, twice provari at its best.
Headline **0.7345x** provari's time on one thread (host `0aa5dec9aa8f`), goal
**0.2354x** all cores, guard **0.9396x**. This plan cannot move them: it
wires no product path, claims no speed and adds no ledger row. It builds the
core of the `proof-db` milestone.

**Expected.** No gain; a product capability and the base for B3–B6. Only a
format contradiction or layer seam would surprise; record it without changing
bytes silently.

## Probes (read-only, 2026-12-15)

| Fact | Value |
| --- | --- |
| Exports | `lib.rs` has no `store`; `format::encode_source` accepts any `ProofSource` |
| Fixed design | bytes, recovery, dominance, compaction, stats: [`measurements/plan1/design.md`](measurements/plan1/design.md) |
| Proof facts | `Proof { m, length, limit }` is in the search layer (`proofs/entry.rs`); `Proofs::add/get` in `proofs/shared.rs` |

## Scope

- **Module.** New `crates/atomic-470m1/src/store/`: `mod.rs` (API, live map,
  stats), `error.rs`, `crc.rs`, `record.rs`, `frame.rs` (header, frames, load,
  commit), `compact.rs`, tests. Files stay under ~10 KB of non-test code;
  `lib.rs` adds `pub mod store`.
- **Layer boundary.** `store` owns `Fact { m: Option<Move>, length, limit }`
  (same fields as `Proofs::Proof`), depends only on rules (`board::Move`),
  not search; B4 bridges the two.
- **File v1.** Exact header, 20-byte record, frame, field rules, CRC-32C
  (Castagnoli, check `0xE3069283`) and error cases of `design.md` §1. No
  reserved key; `limit == 255` decodes as `u32::MAX` (`ANY`). A missing path
  opens as an empty database without creating a file; the first commit writes
  the header and first frame. `store::Error` is one enum with `Display` +
  `Error`, naming path, offset, cause and remedy; no `String` errors,
  `unwrap`, `expect` or panic outside tests.
- **Load and commit.** Load reads frames from offset 0: a short or truncated
  tail is ignored and counted in `ignored_tail_bytes`; a complete bad frame
  or record is a typed error at its offset, never a silent drop. Replay in
  file order through the dominance rule derives live facts, dead records and
  counts. `commit` drains pending records as one frame (B4 batches) and syncs;
  a failed write/sync leaves earlier frames intact and returns a typed error.
  The store is single-owner (`&mut self`); locking is B4's.
- **Facts and lookup.** `add` validates `length <= 1023` and `limit <= 99` or
  `ANY`, then follows `design.md` §2: if any stored fact for the key dominates
  (`length <= new.length && limit >= new.limit`), ignore it and append
  nothing; else mark facts it dominates (`length >= new.length && limit <=
  new.limit`) dead, add it and queue one record. Equal facts are idempotent;
  trade-offs (shorter/lower counter and longer/higher counter) both stay live.
  `get(key, counter)` returns the shortest live fact with `limit >= counter`
  (or `ANY`); no key is reserved.
- **Compaction and stats.** Write the same-directory temp
  `.<name>.<pid>.<counter>.tmp`: header, frames of at most 1,048,576 records
  sorted `(key, length, limit, move)`, `sync_all`, rename, directory sync; on
  error remove the temp and leave the target untouched. Stale temps are
  ignored by load and removed best-effort next compaction; an empty live set
  gives a header-only file. `Stats` exposes version, live entries, records,
  dead records, live keys, frames, bytes, length/limit ranges, `ANY` count,
  health and ignored tail for B5. The compaction trigger is reported, not
  enforced, here.

## Non-goals

Crash harness, `kill -9`/bitflip tests (B3); `prove --db`, coordinator,
warm lookups and counters (B4); `db` commands, export and checkers (B5);
warm/cold readings (B6); changing the fixed format, `.pvr`, checker, rules,
search or defaults; new dependencies; resumable search; any claim from a
store entry.

## Steps

0. **Preflight (15 min).** Clean tree; `measurements/plan2/env.json` (`PD19`);
   `make test` baseline; confirm no `store` and no new dependency.
1. **Codec (60 min).** CRC-32C and record/frame/header encode/decode with exact
   v1 bytes; tests for the check vector, every field boundary and invalid
   version/reserved/length/limit/move/checksum, plus a pinned byte golden.
2. **Store, load, commit (65 min).** Live map, replay, pending batch, `open`,
   `get`, `add`, `commit`, `stats`; tests for missing path, header errors,
   truncated tails, corrupt frames/records at exact offsets, temp round-trip.
3. **Semantics contract (45 min).** Mirror the `Proofs` contract: shortest at
   each counter, shorter wins, higher limit dominates, trade-offs and `ANY`
   kept, duplicates idempotent, key 0/`u64::MAX`, defender move `None`,
   dead/live counts after replacement and reload; invalid input is typed.
4. **Compaction (45 min).** Deterministic sorted rewrite, chunking, temp name
   and cleanup, header-only empty file, two insertion orders giving identical
   bytes, every live lookup unchanged; failure leaves the old target intact.
5. **Docs and report (35 min).** Update `architecture.md` (store row/as-built
   map), measurement README and `report2.md` last; then initiative history and
   dashboard status (plan 2 done, plan 3 next).

**Effort** ~3.5 h. Overrun: cut optional stress/property tests, never a gate.

## Gates (pre-registered, in order)

1. **Boundary.** Only `crates/atomic-470m1/src/store/**`, `lib.rs` (`pub mod
   store`), docs and `measurements/plan2/` change; no search, rules, proof,
   checker, CLI or existing test change; no dependency or `Cargo.lock` change;
   `make test` (fmt, clippy `-D warnings`, licence, tests) and `make doc`
   green.
2. **Bytes.** Tests pin the 12-byte header, 20-byte record layout, frame
   header/checksum and CRC-32C check vector; round-trip covers key 0/`u64::MAX`,
   move 0 and all `proof_bits`, length 0/1023, limit 0/99/`ANY`; every invalid
   field fails with its typed error. A byte mismatch stops.
3. **Semantics and recovery.** Dominance/idempotency/lookup contract tests
   pass; truncated tails are ignored and counted; bad complete frames/records
   fail with path, offset, cause and remedy; replay derives the same live/dead
   set after load; no panic-like site outside tests. A silent drop or wrong
   lookup stops.
4. **Compaction.** Every live fact survives with identical `get` results; dead
   records drop; canonical bytes are deterministic and sorted; empty compacts
   to header only; temp files are removed on success/error and stale ones do
   not affect load; a failed compaction leaves the old file whole.
5. **No regression.** No product path calls the store: no bench reading, no
   ledger row, no warm factor; existing one-thread golden and proof tests pass.
   `make test-full` green before closure.
6. **Closure.** `report2.md` opens with the owner summary and maps each gate
   to evidence; measurement README, `architecture.md`, history and dashboard
   updated.

**Stop rule.** A gate 1 change, a format contradiction or a byte mismatch
stops and reports; no gate is weakened.

## Owner questions

None. Module split, `Fact`, API names, error variants and test strategy are
Detail and recorded; the owner may veto.

## Risks

A search import would break the layer map (`Fact`, bridge in B4); fault
injection belongs to B3; a load that drops bad records would hide corruption;
an unstable sort would break deterministic compaction; format drift from
`design.md` is forbidden. No store entry is a claim; no `.pvr`, checker,
search, bench row or default changes.
