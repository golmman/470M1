# Plan 1 — B1: the overlap census and the store format

**Item:** B1 ([initiative](initiative.md)).
**Session:** plan 2026-12-15. **Status:** planned.
**Report:** [`report1.md`](report1.md); evidence in `measurements/plan1/`.

## Goal

Measure, read-only, how much corpus proofs share proven positions; read
`atomic_solver`'s database shape at its pinned commit and record the
take-list with provenance; fix (Detail) the on-disk record, commit and
compaction protocol, warm/cold workloads and command surface. No product
code.

**Readback.** Goal: the fastest win prover, twice provari at its best.
Headline **0.7345x** provari's time on one thread (host `0aa5dec9aa8f`), goal
**0.2354x** all cores, guard **0.9396x**. This plan does not move them;
it decides whether the store is also a warm speed lever and fixes B2–B6.

**Expected.** No gain. The census share is unknown; ideas §3 pre-registers
20% shared as the warm-lever floor. High confidence on no headline move and
the milestone staying a product capability.

## Probes (read-only, 2026-12-15)

| Fact | Value |
| --- | --- |
| Sets | `best-v1` 29 (24 strong, 5 held-out), including `goal-v1` 25 and guard 3 |
| Corpus | `corpus-v1` 21 (6 in `best-v1`); `high200` 200 |
| Seams | `Proofs` 12-byte full-key entries; `format::encode_source` writes `.pvr` from any `ProofSource` |
| Store absent | no `store` module; no `prove --db`; commands `prove`, `check`, `line`, `bench` |
| Source | `atomic_solver` `14abcf2` (MIT) is not in the tree; read from `/tmp` |

## Design (Detail, recorded)

1. **Census.** Corpus = the 29 `best-v1` cells (strong + held-out). Generate
   one proof per cell with the `make release` binary (`bundled-data`),
   `--threads 1`, cap 10 s, 192 MB, seed 0; record cells unproved at the cap.
   Every proof must pass `470MI check` and `provari check`. A proof's **positions** are every attacker and
   defender position its walk visits, keyed by full identity (board, side,
   castling, legal en passant; no clocks). Primary share = occurrences of
   keys seen in at least two distinct proofs over total occurrences; also
   report distinct, within-proof repeats and the attacker-only export
   subset. One-off census under `measurements/plan1/` (scratch hook in
   `format::walk` on a `/tmp` worktree; no tool walks proofs for positions).
2. **Verdict rule.** Cross-proof shared share `>= 20%` makes warm reuse a
   speed candidate for B6; below 20%, record product/data capability only and
   claim no warm speed lever. Milestone and cold rows unchanged.
3. **Source read.** Read `atomic_solver` at `14abcf2` (MIT, outside repo):
   proof events, `finalize`, validation, compact binary export and layout.
   Record the take-list in `measurements/plan1/source.md`: file or function,
   take or reject, licence notice. Any fragment copied later gets an upstream
   notice, `Provenance:` line and `PROVENANCE.md` row; B1 copies no product
   code.
4. **On-disk record.** A `proofdb` file is a magic + version header then
   checksummed records. Each record holds one `ProofTable` proof fact:
   64-bit full key (identity, no clocks), winning-move bits (0 for a
   defender position), proof length in attacker moves, highest 50-move
   counter, record version and checksum. Unknown versions and failed
   checksums are typed errors. `add` is idempotent; dominance matches
   `Proofs::add`: shorter wins, dropping one that holds no higher counter.
5. **Commit and compaction.** A commit appends one frame: entry count,
   records and frame checksum; written whole, then synced. Recovery reads
   frames from the start: an incomplete or truncated tail frame is ignored,
   earlier frames intact; a failed checksum or bad length before the tail is
   a typed error at its offset naming cause and remedy, never a silent drop.
   Compaction writes all live entries to a temporary file in the same
   directory, syncs, renames over the old file and syncs the directory; a
   crash leaves the old or new file whole. Writes serialize through one
   coordinator or lock; entries commit as proven, before the root finishes.
6. **Warm and cold workloads (for B6).** Cold: empty database, `goal-v1`
   strong 20, defaults and `--threads 1`, cap 10 s, 192 MB. Warm: same host
   and session, `best-v1` held-out 5 queried against a database prefilled
   from `goal-v1` strong 20, plus a root-hit pass on the 20. Report root and
   inner hits, entries added or used, wall, work counters where a search runs
   and checker verdicts. Report cold and warm apart; no mixed geomean or
   warm-vs-cold/provari factor.
7. **Command surface.** `prove` gains optional `--db PATH` / `[prove] db`;
   absent keeps today's path and a prefilled file untouched; cold adds
   entries, warm reads. `470MI db stats PATH [--json]` reports version,
   entries, bytes, length/limit summary and health. `470MI db verify PATH
   [--json]` scans checksums and structure, naming bad offsets and remedy.
   `470MI db export PATH FEN --proofs OUT [--json]` writes `.pvr` via
   `ProofSource` (attacker side to move, `--attacker` overrides); it never
   claims, checkers decide. Commands take typed config/TOML keys and show
   effective config in `--json` (FR1, FR4).

## Steps

0. **Preflight (20 min).** `env.json` (`PD19`); clean tree; `make test`;
   release digest, `make oracle`, data digests; fetch `atomic_solver`
   `14abcf2` to `/tmp` read-only.
1. **Proofs (70 min).** Design 1: prove the 29 cells; write `.pvr`s and
   results under `measurements/plan1/proofs/`; check each with both
   checkers; record coverage and unproved cells.
2. **Census (50 min).** Designs 1–2: scratch walker; `overlap.json` and
   `README.md` with totals, distinct, cross-proof share, per-cell sizes and
   attacker-only subset; verdict per rule.
3. **Source read (45 min).** Design 3: `source.md`; any copied fixture gets
   its MIT notice and `PROVENANCE.md` row.
4. **Design record (30 min).** Verify Designs 4–7 against the source and
   seams; record corrections in the report.
5. **Report (35 min).** `report1.md`, measurement README, history and
   dashboard status (`proofdb` plan 1 done, plan 2 next).

**Effort** ~4 h. Overrun: cut detail, never a gate.

## Gates (pre-registered, in order)

1. **No product change.** `git status`: only `docs/` and
   `measurements/plan1/` (and `PROVENANCE.md` for a copied fragment);
   `make test` green; no source, checker, format, rules or search change.
   A difference stops.
2. **Proofs and census.** Every proof accepted by both checkers; coverage
   and unproved cells recorded; at least one position per proof; rerunning
   the census on the same `.pvr`s gives identical totals; written
   attacker-position counts agree with the headers' `positions`. A mismatch
   stops.
3. **Verdict.** With `>= 15` accepted proofs, report cross-proof, total and
   attacker-only shares; design 2's rule names warm reuse a speed candidate
   or not. Below 15: inconclusive, no speed claim.
4. **Format defined.** The report has record fields, file version and
   checksum, commit/compaction/recovery, warm/cold workloads and the
   `db`/`prove --db` surface, with no Detail choice left to B2.
5. **Licence.** `scripts/licence.sh` green; any copy has its notice,
   `Provenance:` line and `PROVENANCE.md` row; pinned source stays outside.
6. **Closure.** `report1.md` opens with the owner summary and states the
   verdict; measurement README, history and dashboard updated.

**Stop rule.** Gate 1, a census mismatch or an undefined format stops.
A share below 20% records product-only and still hands B2 the format.

## Owner questions

None. All choices are Detail: corpus, 20% rule, record and commit design,
workloads and command names; the owner may veto.

## Risks and non-goals

The initiative's, plus: the census counts final proof-walk positions, not
every position the search table retained (warm could hit more); one host,
one thread, one seed, 29 cells, unproved excluded. The key is the full
64-bit key the proof table trusts; a collision can fail a walk or checker,
never make a claim. No store code, `.pvr`/checker/rules/search change,
ledger row, warm factor, checkpoint/resume or movegen fork.
