# Report 5 — B5: `db` commands and export

**Plan:** [plan5](plan5.md). **Session:** execution, 2026-12-15.
**Elapsed time:** ~55 min (preflight 5, CLI/config 10, stats/verify/compact 12,
export 12, evidence 10, docs 6). **Status:** executed; gates 1–6 pass.

## Owner summary

1. **Did it work?** Yes. The proof database now has stats, verify, compact and
   export commands; four exported proofs were accepted by both checkers.
2. **Where are we?** Headline **0.735x** provari's time on one thread
   (previous 0.735x, target below 1.0x, met), goal **0.235x** all cores
   (target 0.5x or less, met here), guard **0.940x** (target 1.05x or less,
   met). The plan books no score.
3. **Surprise.** A mate-in-one exports with zero stored facts because the
   proof walk settles it without asking for a move; the longer guard and
   strong exports used their stored facts (300–4,772 distinct).
4. **Needed from you.** Nothing. Command shape, config tables, path checks,
   text lines and module split were Detail and recorded; you may veto.
5. **Next.** Plan 6 adds the separate warm and cold readings.

## Goal and readback

Goal: add the B1 §4 commands `db stats`, `db verify`, `db export` and
`db compact` with typed config/TOML, `--json` effective config, typed errors
and exit codes; guard 3 plus a strong cell export `.pvr`s accepted by the
walk and both checkers; an entry is never a claim; read commands leave the
database unchanged and failed export/compact change neither the `.pvr` nor
the database; no prove/search/format/checker/rules/default change. **Met.**

Readback: goal the fastest win prover, twice provari at its best; headline
**0.7345x** one thread (host `0aa5dec9aa8f`), goal **0.2354x** all cores,
guard **0.9396x**. No default, score or ledger row moved.

## Results

Evidence: [`measurements/plan5/`](measurements/plan5/README.md), host probe
[`env.json`](measurements/plan5/env.json), plain build
[`build-plain.json`](measurements/plan5/build-plain.json), export
[`results.json`](measurements/plan5/results.json) and
[`proofs/`](measurements/plan5/proofs/), identity
[`identity.json`](measurements/plan5/identity.json). Preflight: clean tree at
`a2e62ec`; `make test`, `make doc` and `make oracle` green; plain bundled
release `fdec2a30…1c866b3`.

**Surface (Detail).** `db` gains `stats PATH`, `verify PATH`, `export PATH
FEN --proofs OUT [--attacker white|black]` and `compact PATH`, each with
`--json`; `[db.stats]`, `[db.verify]`, `[db.compact]` take `json`,
`[db.export]` takes `json`, `proofs` and `attacker`, with `deny_unknown_fields`
and default < table < flag. `PATH` must be an existing regular file: missing,
directory or other non-file is the new typed `Error::DbPath` exit 2 before
store work; corrupt or unreadable bytes are `store::Error` exit 3 with path,
offset, cause and remedy. Bad FEN, bad attacker and missing `--proofs` are
exit 2; `write::check_target` checks `--proofs` before the walk. JSON config
carries `json`, `log`, `path` and the export options; text is one line; errors
go to stderr.

**Stats, verify, compact.** `src/app/commands/db/maintenance.rs` uses only
`Store::open` for `stats` and `verify`, then serializes the B1 §4 fields
(null ranges on an empty database, `health{status,ignored_tail_bytes}`, and
verify's `checks` all true). `compact` opens, runs `Store::compact`, and
serializes `compacted` with entries, records before/after, dead dropped and
bytes before/after. Read-only commands leave the file byte-identical;
compaction preserves every live lookup and export byte, drops dead records,
handles a header-only file, and a failed compact leaves the target whole.
`src/app/commands/db/mod.rs` owns path checking and dispatch.

**Export.** `src/app/commands/db/export.rs` implements a read-only
`ProofSource` over `Store::get(pos.hash(), pos.halfmoves())` with no
coordinator or writes, counts distinct returned facts, resolves the attacker
to the FEN side to move unless overridden, and calls
`format::encode_source` so every defence is walked. Only after a complete
walk does it write `OUT` with `write::atomic`. Missing moves and illegal moves
are typed `format::Error` exit 3; a walk failure leaves `OUT` absent or
byte-identical and the database unchanged. It never claims; entries remain
internal facts.

**Tests.** New `tests/db_commands.rs` (7 tests) covers every flag and TOML
key with precedence and error paths, missing/directory paths, every
corruption kind at its exact offset, torn tails, empty and multi-frame / dead
/ ANY / limit fixtures, `stats`/`verify` byte identity, compact lookup and
export-byte identity, compact failure, export round trip, `--attacker`,
wrong/stale entries and failed-walk output identity. `make test-full` is
green including the slow tests, unsafe-feature gate and veto.

**Evidence.** The one-off driver
[`export.py`](measurements/plan5/export.py) (PD22: no bench tool reads
`--db` or exports proofs yet) cold-proved fresh databases for the three guard
cells and strong `4445f150cfad`, then exported each root. All four `.pvr`
files passed our `check`, `line` (the walk) and `provari check`; headers
match the roots, `entries_used` is 1,020 / 336 / 4,772 / 300, database bytes
are unchanged by export and identical export bytes survive `db compact`.
`bench/identity.py` matched 48/48 on the plain binary; no default, score,
ledger or dependency changed.

## Gates

| Gate | Result | Evidence |
| --- | --- | --- |
| 1 Boundary | pass: only `src/app/**`, `tests/db_commands.rs`, docs and measurements changed; no `crates/**`, format, checker, rules, default, dependency or `Cargo.lock` change; `make test`, `make doc`, licence green | `git status`; measurement README; test log |
| 2 Surface/errors | pass: every flag/key incl. error paths; precedence; bad key/value exit 2; missing/dir `PATH` exit 2 typed; corrupt exit 3 with path/offset/cause/remedy; bad FEN/attacker/missing proofs exit 2; `--proofs` checked before walking; JSON config and fields; one-line text; no panic | `tests/db_commands.rs::{config_tables_precedence_and_error_paths, db_path_errors_are_typed_exit_two_or_three, verify_rejects_every_corruption_at_its_offset}` |
| 3 Read-only and compact | pass: `stats`/`verify` exact fields and byte identity on empty/multi-frame/dead/ANY/limit/tail fixtures; verify rejects magic, version, header reserved, frame length, frame/record checksum and bad record fields at exact offsets; torn tail counted; compact preserves lookups and export bytes, drops dead, counts/bytes add up, header-only works, failure leaves target whole | `tests/db_commands.rs::{stats_and_verify_fields_text_and_read_only, verify_rejects_every_corruption_at_its_offset, compact_preserves_every_live_fact_and_failure_leaves_target_whole}` |
| 4 Export correctness | pass: guard 3 + strong `4445f150cfad` cold `prove --db` then `db export`; 4/4 `.pvr` accepted by our `check`, `line` walk and `provari check`; headers match root/database; `entries_used` positive; `--attacker` covered; DB unchanged; wrong/stale entries fail typed never accepted; failed walk leaves OUT absent/identical; corrupt DB exits 3 typed and writes no OUT | [`results.json`](measurements/plan5/results.json), [`proofs/`](measurements/plan5/proofs/); `tests/db_commands.rs::{export_round_trips_and_leaves_database_unchanged, export_failures_leave_out_and_database_unchanged}` |
| 5 No regression | pass: `make test-full` green; identity `tree-v2` 48/48 at CPU 4; existing one-thread counters and `.pvr` byte tests unchanged; no score/ledger/default/dependency change | [`identity.json`](measurements/plan5/identity.json); full test log |
| 6 Closure | pass: report, measurement README/env/results/proofs/driver, architecture map/growth path, initiative history/status and dashboard updated (plan 5 done, plan 6 next) | this report; docs |

## Scope changes, problems, open parts

- **Scope changes:** none in product behavior. Detail files added:
  `src/app/dbconfig.rs`, `src/app/commands/db/{mod,maintenance,export}.rs`,
  `tests/db_commands.rs`; `Error::DbPath` added to the app error enum.
- **Problems:** none blocking. `make test-full` and the evidence driver were
  green; no fences needed.
- **Open parts:** none for B5. B6 warm/cold readings and B7 closure remain.

## Missing tests

B3's concern stays: power-loss reordering and multi-process writers are not
exercised here. The evidence is four cells at one guide/one thread, not a
timing row. A populated export with `--attacker` naming the defender side of
the FEN is not built by `prove`, which only stores side-to-move attacker
facts; the override is covered through config/flag resolution, an accepted
side-to-move override and a typed failing walk for the other side.

## Next steps

Plan 6 (B6): separate warm and cold readings on one host under the fixed
workloads (cold strong 20, prefill union, warm held-out 5, warm root-hit
pass on strong 20), reported apart with no mixed geomean, warm-vs-cold or
warm-vs-provari factor and no ledger row. Then B7 closure and audits.
