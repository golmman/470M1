# Initiative: `proofdb` — a durable proof database

**Serves:** the `proof-db` milestone: a durable proof database à la
`atomic_solver`, where runs add to it, it survives restarts and crashes, it
exports checkable `.pvr`, and warm and cold runs are reported apart
([`product.md`](../../product.md#milestones)).
**Opened:** 2026-12-15. **Status:** closed 2026-12-16 **met**; plans 1–7, B7 closure ([report8](report8.md)); cold/root-hit 20/20 both.
**Naming:** the initiative is `proofdb` (owner), not `proof-db`; the product
milestone keeps its `product.md` name.

## Goal

Build a durable, crash-safe proof database in the `store` layer: runs add
their proven positions to it, it survives restarts and crashes without
corrupting earlier entries or written proofs, it answers warm-run lookups and
exports `.pvr` proof files that both checkers accept, with warm and cold runs
reported apart.

**What the store holds.** One entry per proven position: its full key, the
winning move where the attacker is to move, its proof length in attacker
moves, the highest 50-move counter it holds at, a format version and a
checksum. A run adds entries as positions are proven, before its root is
finished. Entries are proof facts, not a run history, a complete `.pvr` or
unsolved search state: an export walks them and the rules regenerate the
defences, and an entry is never a claim. It cannot resume an interrupted
search; `nf3-d6` and `start` are outcome milestones, not store capabilities,
and checkpoint/resume stays with the openings initiative.

## Evidence at opening

- The milestone and the growth path already name the shape
  ([`architecture.md`](../../architecture.md#growth-paths)): `store`
  persists `ProofTable` entries (full keys, limits, lengths), commits
  atomically, compacts, serves `ProofSource` and exports `.pvr`; warm runs
  are a separate measurement.
- The seams exist: `ProofTable` and `ProofSource` are in place, and
  `format::encode_source`/`walk_source` already accept any source. Today the
  proofs live only in the in-memory `Proofs` table and die with the process.
- provari `v0.8.0` adds no proof store: `.pvr` v2 keeps JSON + zstd + LEB128
  and only changes the walk (one legal move and budgeted repeats omitted;
  default tablebase lines played out); its memory proof table is unchanged
  since `v0.5.0`.
- [`ideas.md`](../../notes/ideas.md) §3 records `atomic_solver`'s shape
  (proof events, `finalize()`, validation, compact binary export) and the
  value: batch/corpus throughput, proof reuse, a proof corpus and training
  data. The speed case is unknown until an overlap census shows how many
  proof positions are shared across corpus proofs; the milestone is a product
  capability either way.
- A store entry is not a claim (`PD6`); warm is not cold
  ([`gotchas.md`](../../gotchas.md#product-growth-prd-2026-11-24)). The
  overlap census only tells whether warm reuse is also a speed lever.

## Done definition

All readings: one host and session, cap 10 s, 192 MB; every claimed proof is
accepted by `470MI check` and `provari check`.

1. **Durable and crash-safe.** A database survives process restarts and
   contains every committed entry. A kill during a commit, a truncated tail
   and a damaged record leave earlier committed entries intact or fail with a
   typed error naming the cause and remedy; they never corrupt a `proofdb`
   file or a written `.pvr` (FR2). Compaction preserves every live entry.
2. **Runs add and warm runs read.** `prove` can add its proven positions to
   a named database and can read a populated one for a warm run. The command
   surface adds its own `db` commands (at least inspect/stats and export),
   with typed configuration and `--json` carrying the effective values
   (FR1, FR4).
3. **Exports checkable.** Every exported `.pvr` passes the existing walk and
   both checkers. A store entry alone is never a claim; a corrupted, stale or
   mismatched entry cannot yield an accepted proof. The guard cells and at
   least one strong cell are exported this way.
4. **Warm and cold reported apart.** Cold (empty database) and warm
   (populated database) runs each report their database state, entries added
   or used, wall, work counters where a search runs, and checker verdicts.
   No geomean mixes warm and cold, and no warm run is compared with a cold
   run or a cold provari run as a speed factor.
5. **Regression guard.** Without a database, the program is the current one:
   `tree-v2` 48/48, one-thread counters and `.pvr` bytes identical, and the
   single-thread, goal and guard lines unchanged. A prefilled database never
   changes a cold run. `make test-full` is green.
6. **Licence and provenance.** Any copied fragment keeps its upstream notice,
   a `Provenance:` line and a [`PROVENANCE.md`](../../../PROVENANCE.md) row;
   the licence gate stays green.
7. **Closure.** A closing report, the three audits, the status line and the
   warm/cold evidence.

## Non-goals

Resumable long search and periodic in-search checkpoints for `nf3-d6`/`start`
(the openings initiative); training-data export; a shared or networked
database; changing `.pvr`/JSONL, the checker, the rules or the search
defaults; a ruler, set or cap change; a warm-cache ledger factor; a fork or
path dependency of `atomic-movegen` (asks go in a `wishlistN.md`, `M7`).

## Items

| # | Item | Content |
| --- | --- | --- |
| B1 | **Probe and format** | plan 1: read-only overlap census of corpus proofs (total positions against distinct across proofs); read `atomic_solver`'s database shape and take-list with provenance rows; define the on-disk record (key, move, length, limit, version, checksum), commit and compaction protocol, warm/cold workloads and command surface; no product code |
| B2 | **Store core** | persist full-key proof entries, lookup by key and required counter, idempotent add, compaction, typed errors; round-trip, limit and compaction contract tests |
| B3 | **Crash safety** | atomic commits and recovery from torn, truncated or corrupt tails; kill, truncation and bitflip tests; a failed write leaves earlier entries and `.pvr` files untouched |
| B4 | **Prove integration** | opt-in database flag/config; cold run adds entries; warm run reads stored proofs; thread-safe coordinator writes; database absent keeps today's path unchanged |
| B5 | **Commands and export** | `db` commands for stats, verification and `.pvr` export through `ProofSource`; every export checked by both checkers; store entries are never claims |
| B6 | **Warm and cold readings** | separate warm and cold workloads on one host; evidence under `measurements/`, reported apart, with cold product rows re-read unchanged |
| B7 | **Closure** | audits, docs, architecture/status, evidence |

## Risks

| Risk | Mitigation |
| --- | --- |
| A crash tears the file and corrupts earlier proofs | atomic commit, checksummed records, recovery tests with `kill -9`, truncation and bitflips |
| A bad entry yields a wrong or rejected export | export walks the stored proof and both checkers decide; an entry is never a claim; validation on load and export |
| Warm runs inflate the headline | warm and cold reported apart; no mixed geomean; no warm ledger factor |
| I/O or a populated store moves the default search | database opt-in; absent database runs the current path; `tree-v2` and `.pvr` bytes gate |
| Concurrent threads corrupt commits | one coordinator or locked commit; stress test with threaded proofs |
| The file grows without bound or loads slowly | compaction, size reporting, measured load time in the readings |
| Scope drifts into resumed searches | resumable search and checkpoints stay with the openings initiative |

## History

| Date | Session | Result |
| --- | --- | --- |
| 2026-12-15 | opening | opened on the owner's request; named `proofdb`; plan 1 next |
| 2026-12-15 | clarification | recorded what the store holds and its boundary with openings/checkpoints |
| 2026-12-15 | provari check | `v0.8.0` has no proof database; only `.pvr` v2 walk/format changes, no store benefit |
| 2026-12-15 | plan 1 | 27/29 proofs; overlap 38.8%; format fixed ([report1](report1.md)) |
| 2026-12-15 | plan 2 | store core done; 27 tests; gates green ([report2](report2.md)) |
| 2026-12-15 | plan 3 | crash safety done; cut/bitflip matrix, kill harness, first-create dir sync; gates green ([report3](report3.md)) |
| 2026-12-15 | plan 4 | prove --db cold adds, warm reads, coordinator; no-db A/B 1.001, identity 48/48; gates green ([report4](report4.md)) |
| 2026-12-15 | plan 5 | db stats/verify/compact/export commands; guard 3 + strong exports 4/4 both checkers; identity 48/48; gates green ([report5](report5.md)) |
| 2026-12-16 | plan 6 | warm/cold readings; cold 20/20 defaults, 18/20 one thread; prefill 3,085,165 live entries, double compact byte-identical; held-out 5/5 both; root-hit 18/20 each config (bar 20/20, recorded); no factor ([report6](report6.md)) |
| 2026-12-16 | plan 7 | probe found per-fact sink channel cost; batched sink facts before one send; B6 re-read cold 20/20 both configs, prefill 3,110,837 live, root-hit 20/20 both, held-out 5/5; gates green ([report7](report7.md)) |
| 2026-12-16 | plan 8 | B7 closure: audits 15–17, closing report, status and warm/cold evidence; done definition 1–7 met; 90/90 evidence proofs rechecked; no product/score change ([report8](report8.md)) |
