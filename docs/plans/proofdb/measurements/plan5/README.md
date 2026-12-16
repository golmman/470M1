# Plan 5 measurements — B5: `db` commands and export

Execution session, 2026-12-15, host `06a1b06b0f59` ([`env.json`](env.json)):
aarch64, 8 CPUs (CPU 4 pinned for identity), 16 KB pages, rustc 1.100.1,
LLVM 23.1.5. Preflight tree was clean at `a2e62ec`; `make test`, `make doc`
and `make oracle` were green. No ledger row, scoreboard change or timing
score is booked.

## Scope and build

Only `src/app/**` (`cli`, `config`, `error`, `dbconfig`, `commands/db/*`),
`tests/db_commands.rs`, docs and this directory changed. No `crates/**`,
format, checker, rules, search-default, dependency or `Cargo.lock` change.

| Artifact | Value | Evidence |
| --- | --- | --- |
| Plain bundled release | `fdec2a30…1c866b3`, 74,255,352 bytes, no PGO | [`build-plain.json`](build-plain.json) |
| Evidence binary | the plain bundled release above | [`results.json`](results.json) |
| Identity binary | the same plain bundled release | [`identity.json`](identity.json) |
| Oracle | provari `v0.5.0` `b87d179…` at `/tmp/470M1-oracle` | [`env.json`](env.json) |

## Gates and evidence

| Gate | Result | Evidence |
| --- | --- | --- |
| 1 Boundary | pass: only allowed paths; `make test`, `make doc` and licence gate green | `git status`; full test log |
| 2 Surface/errors | pass: every flag/key and error path; default < `[db.*]` < flag; missing/dir path exit 2 typed; corrupt exit 3 with path/offset/cause/remedy; bad FEN/attacker/missing proofs exit 2; `--proofs` checked before walking; JSON effective config; one-line text | `tests/db_commands.rs::{stats_and_verify_fields_text_and_read_only, config_tables_precedence_and_error_paths, db_path_errors_are_typed_exit_two_or_three}` |
| 3 Read-only and compact | pass: `stats`/`verify` exact fields, bytes unchanged; verify rejects magic/version/header-reserved/frame-length/frame and record checksum/bad record fields at exact offsets; torn tail counted; compact preserves every live lookup and export bytes, drops dead, header-only works, failed compact leaves target whole | `tests/db_commands.rs::{verify_rejects_every_corruption_at_its_offset, compact_preserves_every_live_fact_and_failure_leaves_target_whole, stats_and_verify_fields_text_and_read_only}` |
| 4 Export correctness | pass: guard 3 + strong `4445f150cfad` cold `prove --db` then `db export`; 4/4 `.pvr` accepted by our checker, the `line` walk and `provari check`; header/root matches; `entries_used` positive; DB bytes unchanged by export; compact keeps identical export bytes; wrong/stale entries fail typed; failures leave OUT and DB unchanged | [`results.json`](results.json), [`proofs/`](proofs/); `tests/db_commands.rs::{export_round_trips_and_leaves_database_unchanged, export_failures_leave_out_and_database_unchanged}` |
| 5 No regression | pass: `make test-full` green (including slow tests, unsafe-feature gate and veto); `bench/identity.py --expect bench/golden/tree-v2.json --cpu 4` 48/48; no default, score, ledger or dependency change | [`identity.json`](identity.json); full test log |
| 6 Closure | pass: this README, `report5.md`, `architecture.md`, initiative history/status and dashboard (plan 5 done, plan 6 next) | docs |

## Export evidence

`export.py` is a one-off functional driver (PD22: `bench/run_bench.py`,
`bench/runs.py` and `scripts/` have no `--db` or `db export` tool yet; B6
owns warm/cold readings). It ran the plain release with
`--guide hand --threads 1 --json`: a fresh empty database per cell, cold
`prove --db`, `db stats`, `db verify`, `db export` to `proofs/<id>.pvr`,
our `check`, `provari check`, `line`, then `db compact` and a second export
whose bytes must match the first.

| Cell | Role | Cold mate | Nodes | Entries added | DB frames | DB bytes | `entries_used` | Header moves/positions | `.pvr` sha256 | Our check | `provari check` | Walk `line` | Compact same bytes |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | --- | --- | --- | --- | ---: | --- |
| `core` | guard | 14 | 373,304 | 101,202 | 25 | 2,024,352 | 1,020 | 14 / 1,030 | `11252bc3…` | valid | valid | 0 | true |
| `1eb80b92f92c` | guard | 18 | 80,171 | 6,355 | 2 | 127,136 | 336 | 18 / 339 | `475af335…` | valid | valid | 0 | true |
| `db6a741c723f` | guard | 21 | 4,278,284 | 687,062 | 168 | 13,743,268 | 4,772 | 21 / 4,844 | `0e72e6a0…` | valid | valid | 0 | true |
| `4445f150cfad` | strong | 15 | 138,058 | 16,055 | 4 | 321,160 | 300 | 15 / 300 | `f7fc9dd6…` | valid | valid | 0 | true |

All four databases passed `db verify` (`ok: true`, all five checks true,
`ignored_tail_bytes: 0`), carried `attacker: null` (the side to move) in the
export header, and kept their bytes identical from after the cold prove
through the export (DB sha256s in `results.json`). The `compact` runs kept
`records_before = records_after = entries`, `dead_dropped = 0`, and every
second export was byte-identical to the first. Header/root/positions and
`entries_used` are in `results.json`; the `.pvr` files are in `proofs/`.

No timing factor is claimed: the export evidence is functional, not a
benchmark, and warm/cold readings belong to B6.

## No-db regression

`bench/identity.py --expect bench/golden/tree-v2.json --cpu 4` matched
**48/48** searches (`identity.json`, binary `fdec2a30…`). The full
`make test-full` run was green, including the existing one-thread golden and
`.pvr` byte tests, the slow tests, the unsafe-feature gate and the veto
(fixtures accepted, controls rejected). No search, format, checker or
default code changed.

## Blind spots

Process kill/power loss remains B3's recorded blind spot; multi-process
writers are out of scope. Export evidence is one guide/one thread on four
cells, not a timing measurement and not all strong cells. The walk evidence
is `line` exiting 0 after the independent checker accepted each `.pvr`.
