# Report 1 — B1: overlap census and store format

**Plan:** [plan1](plan1.md). **Session:** execution, 2026-12-15.
**Elapsed time:** ~20 min (preflight 5, proofs 6, census 4, source/design/
report 5). **Status:** executed; gates 1–6 pass; no product code.

## Owner summary

1. **Did it work?** Yes. We proved 27 of 29 corpus positions and both
   checkers accepted every proof; shared positions are above the 20% line, so
   warm reuse is a speed candidate to test, and the database format is fixed.
2. **Where are we?** Headline **0.735x** provari's time on one thread (target
   below 1.0x, met), goal **0.235x** all cores (target 0.5x or less, met here),
   guard **0.940x** (target 1.05x or less, met). This plan moves no score.
3. **Surprise.** Shared positions are common: 38.8% of all visited position
   occurrences appear in at least two proofs, well above the 20% line.
4. **Needed from you.** Nothing. Every choice was Detail and recorded; you
   may veto the format or the warm/cold workloads.
5. **Next.** Plan 2 builds the store core: on-disk records and frames,
   idempotent add and dominance, compaction, typed errors; no search change.

## Goal and readback

Goal: measure, read-only, how much corpus proofs share proven positions;
read `atomic_solver`'s database shape at `14abcf2` with a take-list; and fix
the Detail record, commit/compaction protocol, warm/cold workloads and
command surface. **Met.** Readback: goal the fastest win prover, twice
provari's best; headline 0.7345x one thread (host `0aa5dec9aa8f`), goal
0.2354x all cores, guard 0.9396x. This plan was not expected to move them
and did not.

## Results

Evidence: [`measurements/plan1/`](measurements/plan1/README.md), host probe
[`env.json`](measurements/plan1/env.json). Preflight: clean tree; `make test`
green; `make release` reproduces `4a5d7e5b…c198fcc1`; oracle built at
`/tmp/470M1-oracle` (`provari 0.5.0`, `b87d179`); data digests unchanged;
`atomic_solver` `14abcf2` cloned read-only under `/tmp`.

**Proofs (input).** 29 `best-v1` cells (strong 24 + held-out 5), release
`bundled-data` binary, `--threads 1` on CPU 4, cap 10 s, 192 MB, seed 0.
**27 proved; all 27 accepted by `470MI check` and `provari check`; 2 unproved
at the cap (`3004d09cef79`, `d5fc1d4aa522`).** `results.json` records wall,
counters, header and both verdicts; `.pvr` files and `summary.json` are under
[`proofs/`](measurements/plan1/proofs/).

**Census.** Scratch hook in `format::walk` on a `/tmp` worktree
([`census.patch`](measurements/plan1/census.patch)); key = full 64-bit
`Position::hash` (board, side, castling, legal ep; no clocks). One-off
`census.py`; no repository tool walks proofs for positions.

| Subset | Occurrences | Distinct | Within-proof repeats | Keys in >=2 | Shared occ. | Share |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| All visited (primary) | 1,824,912 | 1,201,795 | 334,783 | 286,079 | 707,682 | **38.779%** |
| Attacker-only | 1,620,239 | 1,043,409 | 320,326 | 254,433 | 641,106 | **39.569%** |
| Written attacker (`header.positions`) | 204,673 | 164,569 | 6,259 | 33,622 | 68,537 | **33.486%** |

Per-cell sizes are in the measurement README and `overlap.json`. Checks:
every proof has >=1 position; two independent walks gave byte-identical raw
TSVs and identical totals ([`census-repro.json`](measurements/plan1/census-repro.json));
written attacker occurrences 204,673 equal the headers' `positions` 204,673.
**Rule verdict:** 27 accepted proofs (>=15); primary share 38.779% >= 20%, so
**warm reuse is a speed candidate for B6**; the milestone stays a product/data
capability. No warm factor, row or geomean was claimed.

**Source and design.** [`source.md`](measurements/plan1/source.md) records the
`atomic_solver` read (MIT, Copyright (c) 2026 golmman, no copy, no new
`PROVENANCE.md` row) and the take/reject list. [`design.md`](measurements/plan1/design.md)
fixes every Detail for B2–B6; the report's design section records the exact
record, protocol, workloads and command surface.

## Fixed design (short form; exact bytes in `design.md`)

- **File v1.** Header: magic `470M1PDB` (8 B), file version `u16` = 1, reserved
  `u16` = 0. Frame: `u32` entry count, `u32` payload bytes (`= n*20`), fixed
  20-byte records, `u32` frame CRC-32C over header+records.
- **Record (20 B).** `u64` full key (identity, no clocks), `u16` move
  (`Move::proof_bits`, 0 for defender), `u16` length (0..=1023 attacker moves),
  `u8` highest 50-move counter (0..=99, 255 = ANY), `u8` record version = 1,
  `u16` reserved = 0, `u32` CRC-32C of bytes 0..16. CRC-32C = Castagnoli,
  reflected `0x82F63B78`, init/xorout all ones (check `0xE3069283`). Unknown
  file/record versions, bad magic/header/reserved/fields and failed checksums
  are typed `store::Error`s with path, offset, cause and remedy; exit 3.
- **Commit / recovery / compaction.** A commit appends one whole frame and
  syncs. Load reads frames from the start: an incomplete/truncated tail frame
  is ignored (earlier frames intact); a complete frame with bad
  checksum/length/record fields is a typed error at its offset, never a silent
  drop. `add` is idempotent and matches `Proofs::add` (shorter wins; a fact
  holding no higher counter is dropped; trade-offs both kept). Compaction
  writes live entries (sorted `(key,length,limit,move)`) to a temp file in the
  same directory, syncs, renames, syncs the directory; crash leaves old or new
  whole. Trigger: `db compact`, or at `prove --db` open when dead >= live and
  dead >= 4096.
- **Warm and cold (B6).** Same host/session, cap 10 s, 192 MB, seed 0, release
  binary; every claim checked by both checkers. Cold: `goal-v1` strong 20,
  fresh empty db per cell, defaults and `--threads 1`. Prefill: live entries of
  the 20 `--threads 1` cold runs, compacted. Warm: `best-v1` held-out 5
  against the prefill at both configurations, plus a root-hit pass on the 20
  at both. Report root/inner hits, entries added/used, wall, work counters and
  checker verdicts; cold and warm apart, no mixed geomean or warm-vs-cold/
  provari factor, no ledger row.
- **Surface.** `prove` gains `--db PATH` / `[prove] db`; absent writes nothing
  and leaves an existing file untouched; present validates/loads, adds proven
  facts through one coordinator in batches (4096 records or 100 ms; drained
  before root proof/result), and reads warm through `ProofTable`/`ProofSource`.
  Result JSON carries `config.db` and `db` counters (`entries_loaded/added/
  used`, `lookups/hits`, `root_lookups/hits`, `inner_lookups/hits`,
  `ignored_tail_bytes`, `compacted`). Commands: `db stats PATH [--json]`
  (version, entries/records/dead/live keys, frames, bytes, length/limit
  summary, health), `db verify PATH [--json]` (checksums/structure, bad offset
  + remedy), `db export PATH FEN --proofs OUT [--json] [--attacker white|black]`
  (walks via `ProofSource` to `.pvr`; never claims; checkers decide), and
  `db compact PATH [--json]`. Config keys `[prove] db`, `[db.stats] json`,
  `[db.verify] json`, `[db.export] json/proofs/attacker`, `[db.compact] json`;
  default < file < flag; `--json` carries effective `config` (FR1, FR4).
- **Corrections against the source/seams.** `atomic_solver`'s tree is
  path-addressed with `outcome`/`depth` and `proof_tree.bin` has no checksum;
  `470MI` stores full-key `(move, length, limit)` facts, so we take its
  monotone event/coordinator and validation discipline and reject its tree,
  path identity, derived metadata, SQLite format and checksum-free layout.
  `Proofs::Entry` packs key + 15/10/7-bit rest and maps two sentinel keys; the
  record uses explicit fields (limit 255 = ANY, store reserves no key).
  `ProofSource` supplies only attacker moves, so defender records carry move 0
  and export queries `get(hash, halfmoves)`; `db compact` was added as the
  explicit compaction entry point.

## Gates

| Gate | Result | Evidence |
| --- | --- | --- |
| 1 No product change | pass: only `docs/` changed; `make test` green | `git status`; measurements README |
| 2 Proofs and census | pass: 27/27 both checkers; 2 unproved recorded; every proof >=1; rerun identical; written = header 204,673 | `proofs/`, `overlap.json`, `census-repro.json` |
| 3 Verdict | pass: 27 >= 15; 38.779% >= 20% -> warm speed candidate for B6 | `overlap.json`, README |
| 4 Format defined | pass: records, version, checksum, commit/compaction/recovery, workloads, surface in `design.md` and above | `design.md` |
| 5 Licence | pass: `scripts/licence.sh` green; no copy; source outside repo | measurement README |
| 6 Closure | pass: report, measurement README, initiative history and dashboard updated | this report; `initiative.md`; `docs/plans/README.md` |

## Scope changes, problems, open parts

- **Scope changes:** none in product code. Added `db compact` and
  `[db.<subcommand>]` TOML tables to close compaction and FR1; recorded above.
- **Problems:** none blocking. Two cells unproved at the 10 s cap (expected
  coverage finding, recorded); the census keys are 64-bit hashes trusted by the
  proof table (a collision can fail a walk/checker, never make a claim).
- **Open parts:** none for B1. Warm/cold timing is deliberately not run here;
  B6 measures it. The test pyramid for store core belongs to B2/B3.

## Next steps

Plan 2 (B2, store core): implement the fixed record/frame/checksum format,
`get`/`add` dominance, compaction and typed errors, with round-trip, limit and
compaction contract tests. Then B3 crash safety, B4 prove integration, B5 `db`
commands/export, B6 warm/cold readings, B7 closure.
