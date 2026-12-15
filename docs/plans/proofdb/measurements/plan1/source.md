# Source read — `atomic_solver` at `14abcf2`

Read-only, 2026-12-15, from `/tmp/atomic-solver`, commit
`14abcf27ae34ec71f46d8bc82f300d44e02f5f57` (HEAD), outside the repository.
Licence: MIT, Copyright (c) 2026 golmman (`LICENSE` sha256
`19b8a9310d3f54aabb638c1c977a1f7d1a16b237776cbf4fb20f22393887b566`).
No product code or fixture was copied by plan 1; therefore there is no new
`PROVENANCE.md` row. Any later copied fragment must keep the MIT copyright and
licence notice, carry a `Provenance:` line, and get its own
`PROVENANCE.md` row.

Files read (sha256):

| File | sha256 |
| --- | --- |
| `src/proof_event.rs` | `361857525df164440654b375060ea5ff60340a615522c9790f57affc55e13135` |
| `src/proof_tree/mod.rs` | `43eb7d9927e11fbf11e762028759a1d45cc1a0e2a6c4040c5e2ba099eb44a5fb` |
| `src/proof_tree/node.rs` | `2f61eb4044baa4908fff06ed279ca5840479e8e479603b4675be615f510eb023` |
| `src/proof_tree/binary.rs` | `0e215d16de98f236488498d1d59676d5acb8871a4f56a6c267f226f779bd40b7` |
| `src/proof_tree/worker.rs` | `f20df66625db8b216d8198fadc516e61c9e816de9df67c48be0b82b92cb8abd8` |
| `src/proof_tree/validate.rs` | `19e5994436d3812b8a5e35b540842fbf95f7decd969a243ca4b52ea2e094857f` |
| `src/proof_tree/export.rs` | `5e105e68e7ff42d698fd44240bbad68e497a25aa85a64100a6f3e953f934a3fc` |
| `src/tt_snapshot/mod.rs` | (compact snapshot header/record conventions; read for layout) |
| `docs/spec/proof_tree_dump.md` | `c571f4adb914a6e9ae1903c09f915bdf89d0e2fe573216c00983d41ed28b0d6e` |
| `docs/spec/global_proof_store.md` | `ba9868095871867e1d9f55ff694462ee01cea88878d6b06615d905a1e915b047` |
| `examples/proofdb/schema.rs` | (SQLite schema v2; read for the global-store shape) |

## What the source does

- **Proof events** (`ProofEvent` / `NodeProven`, `src/proof_event.rs`): the
  solver sends `NodeProven { path: Vec<Move>, mv, hash, outcome, depth }`
  over an mpsc channel for every proven `Win`/`Loss` node. The stream is
  monotone (no resets) and path-addressed from the root.
- **Finalize** (`ProofTreeWorker::finalize_tree`, `reconcile_children`,
  `build_expanded_index`; `ProofTreeWorkerHandle::finalize` in
  `worker.rs`): drains the event channel, keeps one canonical expanded node
  per `(hash, outcome)` (preferring consistent, shorter, more-complete, first
  created), copies its subtree onto unexpanded transpositions, skips
  unrealized dummy ancestors, guards cycles on full hashes, recomputes depths,
  and rebuilds the child index. The final tree is not installed/exported
  until the walk is complete (`reconstruct/walker.rs`).
- **Validation** (`validate_proof_tree`, `validate.rs`): replays every
  root-to-node path on a real position and checks outcome domain, Win has
  exactly one legal Loss child, Loss covers every legal reply with a legal
  Win child, depth-0 terminal outcome matches static state, bottom-up depths,
  optional node hash (skipped when 0, as after a binary load), and no cycle
  on a path. Returns a list of `TreeDefect`s, never mutates.
- **Compact binary export and layout** (`binary.rs`,
  `docs/spec/proof_tree_dump.md`): little-endian throughout;
  `proof_tree.bin` = 8-byte magic `ATOMTREE`, version byte `1`,
  newline-terminated root FEN, root outcome byte (0 Draw, 1 Win, 2 Loss),
  `u32` root depth, then 6-byte records (`u32 parent_id` with `0xFFFFFFFF`
  root, `u16 move_code`), node id = record index, root first, parent < child.
  Outcome/depth/terminal/UCI are derived, not stored; no checksum. The reader
  rejects wrong magic, unknown version, bad root record, `parent_id >= i`,
  bad move code, non-6-byte tail, and root-depth mismatch.
- **Exporter** (`write_provari_jsonl`, `export.rs`): validates the tree first,
  refuses a non-Win root/malformed tree, writes root FEN JSON line then one
  `{"fen","move"}` line per non-terminal attacker Win node, with Loss nodes
  emitting nothing (the checker generates defences), using an explicit DFS
  stack; returns line count and never writes on a validation failure.
- **Global store** (`docs/spec/global_proof_store.md`, `examples/proofdb/`):
  SQLite schema v2, a partial AND/OR proof tree rooted at startpos, **node
  identity is the move path**, storing `outcome` (`win`/`loss`/null) and
  `depth_bound`/`depth_status`, provenance shard rows, a `censor` work ledger
  and `drawn` marks. Shards are `<tag>.bin` + `<tag>.meta.json` sidecars; the
  sidecar is the commit marker; the DB grows by incremental folds and is
  verified by whole-tree replay. No position-keyed transposition facts, no
  per-record checksum, and no 50-move counter or winning-move field.
- **TT snapshot** (`tt_snapshot/mod.rs`): same layout family (8-byte magic
  `ATOMTTSN`, version, flags, newline FEN, `u32`/`u64` counts, packed LE
  records). Strict: counts authoritative, no trailing bytes, reject unknown
  versions/flags/truncation. It is a whole-file rewrite, not an append log.

## Take-list for `proofdb`

| Source (file / function) | Take | Reject | Licence notice |
| --- | --- | --- | --- |
| `proof_event.rs` `ProofEvent` / `NodeProven` | Monotone proof-fact stream (only proven nodes, no reset); decouple search from the store with a channel to one coordinator | Path vector and root-relative tree as identity; `outcome`/`depth` only; no move/length/limit/checksum | MIT, Copyright (c) 2026 golmman; no copy |
| `worker.rs` `finalize_tree`, `build_expanded_index` | Finalize only after a complete proof/validation gate; one writer owns state; canonical twin preference (consistent, shorter) matches our `Proofs::add` shorter-wins/limit trade-off | Dummy ancestors, whole-tree rebuild on finalize, `std::process::exit` in a library, skipping an unexpanded internal node | MIT, Copyright (c) 2026 golmman; no copy |
| `validate.rs` `validate_proof_tree` | Replay every played move through the rules before claiming/exporting; check legal replies and terminal outcome; validation is a gate, not a mutation | Full AND/OR tree defect taxonomy, path-addressed nodes, skipping hash when 0; our store unit is one ProofTable fact, not a tree | MIT, Copyright (c) 2026 golmman; no copy |
| `binary.rs` `write_proof_tree` / `read_proof_tree`; `proof_tree_dump.md` | 8-byte magic + version byte, little-endian fixed records, strict wrong-magic/unknown-version/truncated/trailing rejection | FEN header + derived outcome/depth, 6-byte adjacency records, path/node-id identity, no checksum, no per-record version/full key/limit | MIT, Copyright (c) 2026 golmman; no copy |
| `tt_snapshot/mod.rs` header/record conventions | Magic/version header, authoritative counts, rejected truncation/trailing data | Whole-file rewrite instead of append frames; packed outcome/depth records; no checksum | MIT, Copyright (c) 2026 golmman; no copy |
| `export.rs` `write_provari_jsonl` | Validate before writing; attacker-only move output; explicit walk/atomic file | JSONL target format and full-tree in-memory export; our export is `.pvr` v1 via `format::encode_source`/`ProofSource` | MIT, Copyright (c) 2026 golmman; no copy |
| `global_proof_store.md`, `examples/proofdb/schema.rs` | Sidecar-as-commit-marker discipline (write bytes, then commit marker; orphan transport is harmless); provenance/backup mindset | SQLite dependency/format, path-as-identity, outcome/depth without move/limit, shard folds, scheduling tables; our store is keyed by full position identity and checksummed frames | MIT, Copyright (c) 2026 golmman; no copy |

## Corrections recorded against plan 1's design

- The source tree is path-addressed with `outcome`/`depth`; `470MI`'s
  `ProofTable` fact is `(full key, move option, length, highest counter)`.
  The take is the **event/coordinator and validation discipline**, not the
  tree model.
- `ProofTreeWorker::finalize` is a whole-tree canonicalization; our store
  keeps individual facts with `Proofs::add` dominance and has no finalize.
  A commit is the durability boundary; a proof export is a separate walk
  gated by checkers.
- `proof_tree.bin` has magic/version but no checksum and can only reject
  structural errors, not silent byte damage; plan 1's record and frame
  CRC-32C checksums are therefore new, not copied.
- `Proofs::add` accepts lengths `< 1024`, limits `0..=99` or `u32::MAX`
  (ANY), and maps key 0/`u64::MAX` away from its table sentinels; the store
  record layout in `design.md` encodes these exact facts (length `u16` with
  `<= 1023`, limit `u8` `0..=99` or `255 = ANY`, move `u16` proof bits with
  `0 = none` for defender).
