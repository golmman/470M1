# Proof database — exact design fixed by B1

This file holds the Detail decisions B2–B6 implement; `report1.md` carries the
short form. Nothing here changes product code in plan 1.

## 1. File format (`proofdb`, version 1)

All integers are little-endian. A file is:

```
header (12 bytes)
frame*  (zero or more, appended in commit order)
```

### Header

| Offset | Size | Field | Value / rule |
| ---: | ---: | --- | --- |
| 0 | 8 | magic | ASCII `470M1PDB` (`34 37 30 4D 31 50 44 42`) |
| 8 | 2 | file version | `1`; any other value is `UnsupportedFileVersion` |
| 10 | 2 | reserved | `0`; nonzero is `InvalidHeader` |

A file shorter than 12 bytes, empty, or with bad magic is a typed error
(not an empty database). An absent path is a new empty database; it gets its
header and first frame on the first commit.

### Record (fixed 20 bytes)

Each record is one `ProofTable` proof fact.

| Offset | Size | Field | Rule |
| ---: | ---: | --- | --- |
| 0 | 8 | key | full 64-bit position identity (`Position::hash`: board, side, castling, legal en passant; no clocks); no key value reserved |
| 8 | 2 | move | `Move::proof_bits` (`from | to<<6 | kind<<12`); `0` for a defender position / no winning move |
| 10 | 2 | length | attacker moves, `0..=1023` (`Proof.length`; 0 valid for a terminal defender fact) |
| 12 | 1 | limit | highest 50-move counter, `0..=99`; `255` means ANY (`u32::MAX`); `100..=254` invalid |
| 13 | 1 | record version | `1`; any other value is `UnsupportedRecordVersion` |
| 14 | 2 | reserved | `0`; nonzero is `InvalidRecord` |
| 16 | 4 | checksum | CRC-32C of bytes `0..16`, stored LE |

CRC-32C (Castagnoli): reflected polynomial `0x82F63B78`, init `0xFFFFFFFF`,
xorout `0xFFFFFFFF`, check value `0xE3069283` for `"123456789"`. The same
CRC covers frame checksums. Field rules are checked after the record checksum;
invalid move bits/length/limit/reserved/version are typed errors at the
record's file offset.

### Frame (appended commit unit)

| Offset | Size | Field | Rule |
| ---: | ---: | --- | --- |
| 0 | 4 | entry count `n` | `1..=1_048_576` (a commit has at least one record) |
| 4 | 4 | payload bytes | must equal `n * 20` and `<= 20_971_520`; else `BadFrameLength` |
| 8 | `n * 20` | records | the fixed 20-byte records in commit order |
| 8 + payload | 4 | frame checksum | CRC-32C of bytes `0..8+payload`, stored LE |

A commit writes the whole frame with one logical append, then `sync_data` (or
`sync_all`) before reporting success. A failed write/sync is a typed I/O error;
earlier frames stay intact.

### Load / recovery

Read from offset 0 after the 12-byte header, frame by frame:

- Fewer than 12 bytes remain: incomplete tail, ignore those bytes, return the
  earlier entries (record `ignored_tail_bytes`).
- A complete 12-byte frame header with `payload_bytes != n*20` or bounds
  violated: `BadFrameLength` at the frame offset (never silently dropped).
- Complete header but fewer than `12 + payload_bytes` bytes remain (payload or
  frame checksum cut short): incomplete/truncated tail, ignore that frame and
  all bytes from its offset, earlier frames intact.
- A complete frame whose CRC-32C fails: `FrameChecksum` at its offset.
- A complete frame whose record CRC-32C, record version, reserved field, move,
  length or limit fails: typed error at the record offset (`record offset =
  frame offset + 8 + index*20`).
- A complete frame with bad bytes after it: the next read point is treated by
  the same rules; trailing garbage shorter than a header is an ignored tail
  only at EOF.

Every error names the path, byte offset, cause and remedy, e.g.
`proofdb <path>: frame checksum mismatch at offset 1234 (expected 0x..., got 0x...):
restore the file from a backup or re-run compaction from an intact copy` and
`proofdb <path>: record version 2 at offset 1250 (supported: 1): upgrade 470MI
or use a version-1 database`. Errors are typed (`store::Error`, one enum,
`Display + Error`), mapped to exit 3 by the binary; never `String` errors or
panics. No complete frame is silently dropped.

## 2. Semantics: add, lookup, dominance, compaction

- `add(key, Proof { m, length, limit })` is idempotent and matches
  `Proofs::add`: ignore the new fact if a stored fact for the key has
  `length <= new.length && limit >= new.limit`; drop any stored fact with
  `length >= new.length && limit <= new.limit` (mark its record dead); keep
  both when one is shorter and the other holds farther. A dropped record stays
  on disk until compaction. `limit == u32::MAX` encodes as `255`.
- `get(key, counter)` returns the shortest stored fact for `key` with
  `limit >= counter` (or `ANY`), matching `Proofs::get`; `Proof.m` is the
  stored move or `None` for a defender fact.
- Live entries are the surviving facts (one per `(key, length, limit, move)`);
  records = live + dead (superseded).
- Compaction rewrites a temporary file in the same directory named
  `.<name>.<pid>.<counter>.tmp`: header, then one or more frames (chunks of up
  to `1_048_576` records; live entries sorted by `(key, length, limit, move)`
  for deterministic bytes), `sync_all` temp, `rename` over the target, then
  `fsync` the directory. On any error remove the temp and leave the target
  untouched; a crash leaves either the old whole file or the new whole file.
  Stale temp files are ignored by load and removed best-effort on the next
  compaction. Compaction runs only through `db compact` or automatically at
  `prove --db` open when `dead_records >= live_entries && dead_records >= 4096`.

## 3. `prove --db` integration

- Surface: `--db PATH` flag and `[prove] db = "PATH"` key (flag wins; absent
  means no database read/write and any existing file untouched). A parent
  directory that is missing or the path being a directory is a usage/config
  error (exit 2) before search. Missing file: empty database, created on the
  first commit. Existing file: validated at open (typed error exit 3 on
  corruption), read for warm lookups, and appended by new facts.
- One coordinator owns the `Store` (single mutex or one writer thread):
  search proof-table insertions that are actually accepted send `(key, Proof)`
  to it; the coordinator batches into frames of up to 4096 records or 100 ms
  after the first pending entry, and drains/flushes at search end **before**
  the root proof is encoded and before the result is printed. Entries commit
  as proven, before the root finishes. A commit failure stops with exit 3 and
  leaves earlier frames intact. With `--db` absent the path, counters and
  `.pvr` bytes are today's.
- Warm reads: before/during search and during export, `get(key, counter)` is
  consulted through the `ProofTable`/`ProofSource` seam without changing the
  search trajectory at `--threads 1` (same counters as the corresponding run
  with no database when no stored fact is used; hits only replace known
  proofs where the search would have found the same fact).
- Result JSON adds `config.db` (path or `null`) and `db`:
  `{path, entries_loaded, entries_added, entries_used, lookups, hits,
  root_lookups, root_hits, inner_lookups, inner_hits, ignored_tail_bytes,
  compacted}`. `entries_used` counts distinct stored facts returned and used;
  `root_*` is the root-key lookup before search; `inner_*` is all other
  lookups. Text output includes `db=<path>` in the config line when set.

## 4. `db` command surface

All `db` commands take a typed config, resolve default < `[db.<subcommand>]`
file < flag, reject unknown keys/bad values (exit 2), and print `"config"` in
`--json` including `json`, `log`, `path` and the subcommand's options.
Errors are on stderr; result is one stdout line (text or JSON).

| Command | Arguments / options | Result |
| --- | --- | --- |
| `470MI db stats PATH [--json]` | keys `[db.stats] json` | JSON: `version`, `entries`, `records`, `dead_records`, `live_keys`, `frames`, `bytes`, `length: {min,max}`, `limit: {min,max,any}`, `health: {status:"ok", ignored_tail_bytes}`, `config`. Text: one summary line. |
| `470MI db verify PATH [--json]` | keys `[db.verify] json` | Scans header, frames, checksums, record structure, counts. JSON: `ok:true`, `version`, `entries`, `records`, `frames`, `bytes`, `ignored_tail_bytes`, `checks:{magic,version,frames,records,checksums}` all true, `config`. Any corruption is the typed error on stderr (offset + cause + remedy), exit 3. |
| `470MI db export PATH FEN --proofs OUT [--json] [--attacker white|black]` | keys `[db.export] json, proofs, attacker`; `--proofs` required after config resolution | Builds `ProofSource` from live facts, walks with `format::encode_source` (attacker = side to move at FEN unless `--attacker` overrides), writes `.pvr` atomically to OUT. JSON: `written:true`, `path`, `header:{root,attacker,tablebases,moves,positions}`, `entries_used`, `config`. Never claims or runs checkers; checkers decide. |
| `470MI db compact PATH [--json]` | keys `[db.compact] json` | Runs §2 compaction. JSON: `compacted:true`, `entries`, `records_before`, `records_after`, `dead_dropped`, `bytes_before`, `bytes_after`, `config`. |

`db export` uses `get(pos.hash(), pos.halfmoves())` (the FEN root's counter)
through `ProofSource`; a missing move is the existing `format::Error::Walk`
mapped to exit 3. A store entry is never a claim (`PD6`).

## 5. Warm and cold workloads fixed for B6

Same host and session, one process at a time, cap 10 s, 192 MB, seed 0,
release `bundled-data` binary. Every claimed proof is checked by `470MI
check` and `provari check`.

- **Cold:** `goal-v1` strong 20. Two separate rows: defaults (`plain
  defaults`, CPU 0-7) and `--threads 1` (CPU 4). Each cell runs against a
  **fresh empty database file** (`--db cold/<id>.proofdb`), so every cell is a
  cold empty-database run; record per-cell wall, counters where a search
  runs, db `entries_added/used`, root/inner hits, ignored tail, and checker
  verdicts. Report the cold product rows apart; a prefilled database never
  changes a cold run (its `--json` config has `db` absent/null).
- **Prefill:** union the live entries of the 20 cold `--threads 1` runs
  (deterministic; sorted by §2 compaction) into `warm/goal-strong-20.proofdb`,
  then compact it once.
- **Warm held-out 5:** `best-v1` held-out 5, each queried with `--db
  warm/goal-strong-20.proofdb`, at both defaults and `--threads 1`, same cap
  and memory. Report per-cell root and inner hits, entries added/used, wall,
  work counters where a search runs, and checker verdicts.
- **Warm root-hit pass on the 20:** run each `goal-v1` strong 20 root with
  `--db warm/goal-strong-20.proofdb`, both configurations; report root hits
  (expect 20/20), entries used, wall, and checker verdicts (exported `.pvr`
  checked by both).
- Report cold and warm **apart**: no mixed geomean, no warm-vs-cold factor,
  no warm-vs-provari factor, no ledger row. Warm runs are evidence of the
  store, not a speed claim.
