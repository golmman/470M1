# Plan 5 — B5: `db` commands and export

**Item:** B5 ([initiative](initiative.md)).
**Session:** plan 2026-12-15. **Status:** planned.
**Report:** [`report5.md`](report5.md); evidence in `measurements/plan5/`.

## Goal

Add the B1 §4 commands: `db stats PATH`, `db verify PATH`, `db export PATH
FEN --proofs OUT [--attacker white|black]`, `db compact PATH`, with typed
config/TOML, `--json` effective config, typed errors, exit codes. Guard 3
and at least one strong cell export `.pvr`s accepted by the walk and both
checkers; an entry is never a claim. Read commands leave the database
unchanged; failed export/compact changes neither `.pvr` nor database. No
prove/search/format/checker/rules/default change; B6/B7 out.

**Readback.** Fastest win prover, twice provari at its best; headline
**0.7345x** one thread (host `0aa5dec9aa8f`), goal **0.2354x** all cores,
guard **0.9396x**; no default, score or ledger row moves.

**Expected.** No headline gain; likely positive for `proof-db`: facts become
inspectable, compactable and exportable through `ProofSource`. Risk: an
export claiming a wrong fact; both checkers and negative tests decide.

## Probes (read-only, 2026-12-15)

| Fact | Value |
| --- | --- |
| Store | `Store::{open, get, compact, stats}`, `CompactReport`, `Stats`; `open` validates bytes, opens a missing path empty without creating it |
| Trap | `Coordinator::open` spawns a writer and auto-compacts; read/export use `Store::open` only |
| Seam | `format::encode_source(root, attacker, impl ProofSource)`; warm lookup `Store::get(pos.hash(), pos.halfmoves())` |
| App | `prove`, `bench`, `check`, `line`, `version`; per-command `deny_unknown_fields` config tables; `Error::Output` exit 2, `Error::Store`/`Proof` exit 3; `write::{check_target, atomic}`; plan 4 exports 4/4 accepted; guard 3 + strong `4445f150cfad` |

## Scope (Detail)

- **CLI/config.** Add `db` subcommands `stats`, `verify`, `export`, `compact`:
  all take `PATH` and `--json`; `export` adds `FEN`, required `--proofs OUT`,
  `--attacker white|black`. Config tables `[db.<subcommand>]` (`json`;
  export `proofs`, `attacker`), `deny_unknown_fields`, default < table < flag;
  unknown/bad values exit 2. `PATH` must be an existing regular file:
  missing/directory is typed exit 2 before work, never an empty database;
  corrupt/unreadable bytes are typed exit 3 with path, offset, cause, remedy.
  Export bad FEN/attacker/missing proofs exit 2; `--proofs` checked by
  `write::check_target` before walking. `--json` config carries `json`, `log`,
  `path`, subcommand options; text is one line; errors on stderr.
- **`db stats` / `verify`.** Read-only `Store::open`, bytes unchanged. `stats`
  JSON is B1 §4 (`version`, counts, ranges,
  `health{status,ignored_tail_bytes}`, `config`; null ranges when empty),
  one-line text. `verify` full scan JSON is B1 §4 (`ok:true`, counts,
  `bytes`, `ignored_tail_bytes`, `checks{magic,version,frames,records,checksums}`
  all true, `config`); corruption typed at offset exit 3; torn tail recovered
  and counted.
- **`db compact`.** `Store::open` then `Store::compact`; JSON adds B1 §4
  `compacted:true`, `entries`, `records_before/after`, `dead_dropped`,
  `bytes_before/after`, `config`. Header-only works; live facts survive with
  identical lookups/export bytes; failure typed, target whole.
- **`db export`.** Read-only `Store::open`; read-only `ProofSource` over
  `Store::get` (no coordinator/writes); attacker is the FEN side to move
  unless overridden; `format::encode_source` walks all defences; missing or
  wrong moves are typed `format::Error` exit 3; `entries_used` counts distinct
  returned facts. Atomic write only after a complete walk: JSON
  `written:true`, `path`, `header{root,attacker,tablebases,moves,positions}`,
  `entries_used`, `config`. Failure leaves `OUT` absent or byte-identical and
  the database unchanged. Never claims (`PD6`).
- **Boundary.** App only: `src/app/**`, `tests/**`, docs,
  `measurements/plan5/`; no `crates/**` change (`Store::get` is public); no
  format/checker/rules/search-default/dependency/`Cargo.lock` change. Modules
  ≤ ~10 KB; no `unwrap`/`expect`/panic outside tests; no `String` errors.

## Steps

0. **Preflight (15 min).** Clean tree; `measurements/plan5/env.json` (`PD19`);
   `make test`, `make doc`, `make oracle`.
1. **CLI/config (55 min).** Subcommands, `[db.*]` tables, attacker value,
   effective configs, errors; tests for every flag/key and error path.
2. **Stats/verify/compact (60 min).** Existence check, read-only open,
   serializers, compact; tests on empty, multi-frame/dead/ANY/limits/tail
   fixtures and every corruption kind.
3. **Export (60 min).** Read-only source over `Store::get`, attacker,
   `entries_used`, atomic write/cleanup; tests for roots, override,
   wrong/stale entries, corrupt database and failed walks.
4. **Evidence (55 min).** Plain release; cold `prove --db` fresh databases for
   guard 3 + a strong cell; `db export` each root; every `.pvr` checked by
   `470MI check` and `provari check`; record headers, `entries_used`,
   verdicts, DB bytes; identity/no-db regression. Check `bench/`/`scripts/`
   first (`PD22`); a one-off driver says why no tool fits. Commit driver,
   results, `env.json`, proofs, README; never transcripts, oracle artifacts
   or `__pycache__`.
5. **Docs/report (35 min).** Measurement README, `architecture.md`
   map/growth path, `report5.md` last, initiative history/dashboard (plan 5
   done, plan 6 next).

**Effort** ~4.5 h. Overrun: cut extra cells/trials, never a gate.

## Gates (pre-registered, in order)

1. **Boundary.** Only `src/app/**`, `tests/**`, docs and
   `measurements/plan5/` change; no `crates/**`, format, checker, rules,
   search-default, dependency or `Cargo.lock` change; `make test`, `make doc`
   and licence gate green.
2. **Surface/errors.** Every flag/key tested incl error paths; default <
   `[db.<subcommand>]` < flag; bad key/value exit 2; missing/dir `PATH` exit
   2 typed; corrupt database exit 3 typed (path/offset/cause/remedy); bad
   FEN/attacker/missing proofs exit 2; `--proofs` checked before walk;
   `--json` carries effective config and fields; one-line text; no panic.
3. **Read-only and compact.** `stats`/`verify` exact fields on fixtures with
   bytes unchanged; `verify` rejects header, version, frame-length,
   frame/record checksum and bad record fields at exact offsets, counts a
   torn tail; `compact` preserves every live fact (identical lookups/export
   bytes), drops dead, counts/bytes add up, handles empty header-only, failed
   compact leaves target whole.
4. **Export correctness.** Guard 3 + a strong cell: cold `prove --db`, then
   `db export`; every `.pvr` accepted by `470MI check` and `provari check`,
   header matches root/database, `entries_used` positive and distinct;
   `--attacker` override; export leaves database bytes unchanged;
   wrong/stale/mismatched entry gives walk error or checker rejection, never
   accepted; failed walk leaves `OUT` absent or byte-identical; corrupt
   database exits 3 typed and writes no `OUT`; entry alone is never a claim.
5. **No regression.** `make test-full` green; no-db one-thread counters and
   `.pvr` bytes unchanged (existing golden tests and
   `bench/identity.py --expect bench/golden/tree-v2.json --cpu 4` 48/48); no
   score/ledger/default or dependency change.
6. **Closure.** `report5.md` opens with the owner summary, maps gates to
   evidence; measurement README/env/results/proofs complete; architecture
   map/growth path, initiative history/status, dashboard updated (plan 5
   done, plan 6 next).

**Stop rule.** A wrong accepted proof, untyped failure, read-only command or
failed export/compact changing the database or written `.pvr`, missing
CLI/config error path or boundary breach stops; no gate is weakened.

## Owner questions

None. Subcommand shape, config tables, `db PATH` existence, text lines,
module split and driver are Detail; the owner may veto.

## Risks

Read-only commands could auto-compact or create a missing file: `Store::open`
only, existence check, byte-identity gates. Export could claim a wrong fact:
no claim, both checkers, wrong/stale tests.
