# Report 2 — B2: the store core

**Plan:** [plan2](plan2.md). **Session:** execution, 2026-12-15.
**Elapsed time:** ~20 min (preflight 5, codec/store 8, compaction/tests 4,
docs 3). **Status:** executed; gates 1–6 pass; no product path uses the store.

## Owner summary

1. **Did it work?** Yes. The proof database core now reads and writes the
   fixed on-disk format, keeps live proof facts with the shortest-lookup
   rules, commits and compacts safely, and every gate is green.
2. **Where are we?** Headline **0.735x** provari's time on one thread
   (previous 0.735x, target below 1.0x, met), goal **0.235x** all cores
   (target 0.5x or less, met here), guard **0.940x** (target 1.05x or less,
   met). This plan moves no score.
3. **Surprise.** None. The fixed byte layout matched on the first pinned
   golden test; no format change was needed.
4. **Needed from you.** Nothing. Module split, API names, error variants,
   `Fact` and test strategy were Detail and recorded; you may veto them.
5. **Next.** Plan 3 builds crash safety on this core: kill, truncation and
   bitflip tests, with earlier entries and written proofs kept intact.

## Goal and readback

Goal: implement the `store` layer core fixed by B1 — the proofdb v1 header,
frame, record and CRC-32C codec; load and recovery; the live fact map with
idempotent `add`, `get`, dominance and `ANY`; deterministic compaction; stats
and typed `store::Error` naming path, offset, cause and remedy. **Met.** No
app, CLI, search, proof, checker or existing test changed.

Readback: goal the fastest win prover, twice provari at its best; headline
**0.7345x** one thread (host `0aa5dec9aa8f`), goal **0.2354x** all cores,
guard **0.9396x**. This plan cannot move them; it wires no product path,
claims no speed and adds no ledger row.

## Results

Evidence: [`measurements/plan2/`](measurements/plan2/README.md), host probe
[`env.json`](measurements/plan2/env.json). Preflight: clean tree at `11c62e7`;
no `store` and no new dependency; `make test` green (95 prover lib tests).

**Module and layer.** Added `crates/atomic-470m1/src/store/`: `mod.rs` (API,
live map, stats), `error.rs` (one typed enum, `Display` + `Error`), `crc.rs`
(CRC-32C), `record.rs` (20-byte record), `frame.rs` (header, frames, load,
commit), `compact.rs` and `tests.rs`; `lib.rs` adds only `pub mod store`.
Non-test files are ≤ 10 KB. `store::Fact { m: Option<Move>, length, limit }`
has the same fields as `Proofs::Proof` and depends only on rules
(`board::Move`), not search. Public surface: `Store::{open, path, get, add,
commit, compact, stats}`, `Fact`, `Stats`, `CompactReport`, `Health`,
`Error`, `IoOp`, constants `VERSION`, `MAX_LENGTH`, `MAX_LIMIT`, `ANY`.
No product path calls the store.

**Codec and fixed bytes.** Header is magic `470M1PDB`, version 1, reserved 0
(12 bytes); record is key, move proof bits (0 = no move), length, limit byte
(255 = `ANY`), version 1, reserved 0, CRC-32C of bytes `0..16` (20 bytes);
frame is count, payload bytes, records, CRC-32C of header plus records.
CRC-32C (Castagnoli) pins `"123456789" -> 0xE3069283`. Tests pin the 12-byte
header, the 20-byte record and a one-record frame as exact hex. Validation
happens after the record checksum; bad version, reserved, move bits (kind
outside 0..=6 or from == to), length > 1023 and limit 100..=254 fail with
their typed error at the record's exact file offset. `add` validates length
≤ 1023, limit 0..=99 or `ANY`, and rejects an unencodable move typed.

**Load, commit and recovery.** Missing path opens as empty without creating a
file; first commit writes header and first frame. Load checks the header,
then reads frames from offset 0: a tail shorter than the 12-byte frame
overhead is ignored and counted; a complete bad frame length, bad frame
checksum, bad record checksum or bad record field is a typed error at its
offset, never a silent drop; a truncated valid frame is ignored from its
offset and counted. Replay in file order applies dominance and derives live
facts, dead records, frames and counts. `commit` drains pending records as
one frame, syncs, and updates state only after success; on failure earlier
frames stay intact and pending records remain for retry. A loaded ignored
tail is dropped before the next append so the repaired file loads whole.
The store is single-owner (`&mut self`).

**Facts, stats and compaction.** `add` mirrors `Proofs::add`: dominated new
facts queue nothing (equal facts idempotent), dominated live facts become
dead, trade-offs stay live; `get(key, counter)` returns the shortest live fact
holding at that counter (`ANY` holds everywhere); key 0 and `u64::MAX` are
usable and defender facts use move `None`. `Stats` exposes version, live
entries, records, dead records, live keys, frames, bytes, length/limit ranges,
`ANY` count, health, ignored tail and the reported (not enforced) compaction
trigger `dead >= entries && dead >= 4096`. Compaction writes live facts sorted
by `(key, length, limit, move)` to `.<name>.<pid>.<counter>.tmp`, frames of
at most 1,048,576 records, syncs, renames over the target and syncs the
directory; headers only for an empty live set; errors remove the temp and
leave the target whole; stale matching temps are ignored by load and removed
best-effort next compaction.

**Tests.** 27 new store tests pass in `make test` (122 prover lib tests,
up from 95); `make test` and `make doc` are green; `make test-full` is green
(ignored bench cells 19.24 s, differential 1.83 s, unsafe-feature gate, veto
accepts all fixtures and rejects all controls). Coverage: header/record/frame
goldens and CRC vector; round-trip corner values and all 28,224 valid
`proof_bits`; every invalid field and its typed error; header/frame/record
corruption at exact offsets with path/offset/cause/remedy text; all truncated
cuts of a second frame ignored and counted; tail repair by next commit;
missing path and first-commit bytes; dominance/idempotency/trade-offs/`ANY`/
boundaries through reload; live/dead stats and replay equality; invalid input
typed and non-mutating; commit batching and failed-commit retry; compaction
dropping dead records with every lookup identical, deterministic sorted bytes
across insertion orders, empty header-only file, multi-frame chunking, stale
temp handling, failed compaction keeping the target whole and cleaning temp,
and pending entries included then cleared.

## Gates

| Gate | Result | Evidence |
| --- | --- | --- |
| 1 Boundary | pass: only `store/**`, `lib.rs` (`pub mod store`), docs and `measurements/plan2/` change; no dependency or `Cargo.lock` change; `make test` and `make doc` green | `git status`; measurement README; full test log |
| 2 Bytes | pass: 12-byte header, 20-byte record and frame goldens pinned; CRC-32C check vector; round-trip covers key 0/`u64::MAX`, move 0 and all `proof_bits`, length 0/1023, limit 0/99/`ANY`; every invalid field typed | `header_and_wire_bytes_are_pinned`, `crc_has_the_castagnoli_check_vector`, `record_round_trips_*`, `record_decode_rejects_every_invalid_field_at_its_offset` |
| 3 Semantics and recovery | pass: dominance/idempotency/lookup contract; truncated tails ignored and counted; bad frames/records typed at exact offsets with path, offset, cause and remedy; replay derives equal live/dead counts; no panic-like site outside tests | store tests; `rg` check; `invalid_input_is_typed_and_changes_nothing` |
| 4 Compaction | pass: every live fact survives with identical `get`; dead drop; canonical sorted bytes deterministic; empty gives header only; temps removed on success/error and stale temps ignored/removed; failed rewrite leaves old file whole | `compaction_*`, `stale_temps_*`, `failed_compaction_*` |
| 5 No regression | pass: no product path calls the store; no bench/ledger/warm claim; existing one-thread golden and proof tests pass; `make test-full` green | `git status`; full test log; measurement README |
| 6 Closure | pass: report, measurement README, `architecture.md`, initiative history and dashboard updated | this report; `measurements/plan2/README.md`; `architecture.md`; `initiative.md`; `docs/plans/README.md` |

## Scope changes, problems, open parts

- **Scope changes:** none. Detail choices recorded here: `Fact`, API names,
  `CompactReport`, `Stats::compaction_due` (reported, not enforced), `IoOp`,
  and one typed error variant per invalid field; the owner may veto.
- **Problems:** none blocking. One prose slip in `design.md`: the load section
  says "12-byte frame header", while the frame table and offsets fix an
  8-byte frame header plus a 4-byte checksum (12 bytes overhead). Load follows
  the table: fewer than 12 remaining bytes is a tail, otherwise the 8-byte
  header is validated. Bytes are unchanged.
- **Open parts:** none for B2. Killed-process crash harness and bitflip fault
  injection belong to B3; `prove --db`, coordinator batching and warm reads
  to B4; `db` commands and export to B5; warm/cold readings to B6.

## Next steps

Plan 3 (B3, crash safety): kill during commit, truncation and bitflip tests,
atomic recovery and proof-file safety on top of the store core. Then B4
prove integration, B5 commands/export, B6 warm/cold readings, B7 closure.
