# Plan 4 — B4: prove integration

**Item:** B4 ([initiative](initiative.md)).
**Session:** plan 2026-12-15. **Status:** planned.
**Report:** [`report4.md`](report4.md); evidence in `measurements/plan4/`.

## Goal

Wire the store into `prove`: opt-in `--db PATH` / `[prove] db`, cold adds
through one coordinator in batched frames, warm reads for root/inner lookups
and export, typed errors and `--json` counters; without a database the
current path, counters and bytes are unchanged. No `db` commands/export CLI
(B5), warm/cold readings (B6), or format/checker/rules/default change.

**Readback.** Goal: fastest win prover, twice provari at its best. Headline
**0.7345x** provari's time on one thread (host `0aa5dec9aa8f`), goal
**0.2354x** all cores, guard **0.9396x**. No default path uses the database;
no score moves, speed claim or ledger row.

**Expected.** No headline gain; integration for `proof-db`. Cold adds and
warm reads work with no-db counters/bytes unchanged; I/O and coordinator
timing are untested assumptions, recorded not guessed.

## Probes (read-only, 2026-12-15)

| Fact | Value |
| --- | --- |
| Store | `Store::{open/get/add/commit/compact/stats}`, v1, crash safety; no product caller |
| Proofs | `add` returns `true` for dominated/equal facts too; only `insert` sees a write; keys 0/`u64::MAX` remapped |
| Search | `proof_at` gated by table filter (`may_hold`, in-memory keys); `winning_move`/export go through it |
| App | `prove` builds `Dfpn`, encodes via `winning_move`; no `db` config; exit 2/3 mapped only in `src/app/error.rs`; design in [B1](measurements/plan1/design.md) §3 |

## Scope (Detail)

- **CLI/config/results.** Add `--db PATH` and `[prove] db`; default `None`,
  flag beats file. Before search: missing parent/directory path is exit 2;
  corrupt existing file is typed `store::Error` exit 3; missing path is an
  empty database created on first commit. App gains `Error::Store` (exit 3).
  `--json` always has `config.db` (path or `null`); with `--db`, `db` has
  `path, entries_loaded, entries_added, entries_used, lookups, hits,
  root_lookups, root_hits, inner_lookups, inner_hits, ignored_tail_bytes,
  compacted` (`db: null` absent). Text adds `db=<path>` when set; effective
  config in every result (FR1).
- **Sink and coordinator.** A narrow generic/default-no-op `ProofSink` in
  search receives only facts actually written by `Proofs::insert` (raw hash,
  `Proof`), never dominated/equal facts. One writer thread owns the `Store`
  and drains a channel: commits in frames of at most 4096 records or 100 ms
  after the first pending entry, drained/flushed at search end before root
  proof encode/result. Entries commit as proven, before the root finishes. Auto-compaction at open uses the B1 trigger (`dead >= live &&
  dead >= 4096`); `compacted` reports it. The first store error stops search
  and returns exit 3, no result and no new/changed `.pvr`; earlier frames
  stay intact.
- **Warm reads.** After open/compaction, an immutable snapshot of loaded live
  facts (`entries_loaded`), installed only when non-empty; raw-hash `get(hash,
  counter)` matches Store/Proofs. At a `proof_at` miss, bypassing the
  in-memory-key filter, consult it read-only; a hit returns the fact like a
  table fact, without writing `Proofs`/store or changing capacity/fill.
  `winning_move`/export see it through the same path. At `--threads 1`, empty
  or no-hit database gives identical counters/`.pvr` bytes to no database.
  Pre-search root lookup is `root_*`; all later lookups, including search's
  root lookup, are `inner_*`; `lookups = root+inner`, `hits =
  root_hits+inner_hits`; `entries_added` counts live facts newly accepted;
  `entries_used` distinct stored facts returned and used. A corrupted or
  mismatched entry never yields an accepted proof.
- **Threads/files.** One owner serialises writes; threaded runs may vary fact
  order, every claim is checked and repeated. No-db compiles to no-op sink
  and no warm source. Modules ≤ ~10 KB; no dependency, `String` error,
  `unwrap`/`expect`/panic outside tests, or `dyn` on the node path.

## Steps

0. **Preflight (15 min).** Clean tree; `measurements/plan4/env.json` (`PD19`);
   `make test`, `make doc`; release digest, `make oracle`.
1. **Surface (50 min).** CLI/config/error/result changes and tests:
   precedence, bad keys/values, path checks, corrupt file, absent path
   untouched, JSON/text fields.
2. **Sink and warm seam (70 min).** `ProofSink`, inserted-only acceptance,
   snapshot lookup with filter bypass, root/inner counters, export fallback;
   tests: raw keys 0/`u64::MAX`, no-hit identity, mismatched entry rejection.
3. **Coordinator (70 min).** Writer thread, 4096/100 ms batching (injected
   clock in tests), drain before output, open compaction, failure stop/exit 3,
   thread-safety stress.
4. **Prove wiring/tests (75 min).** Validate before search, cold adds into a
   fresh file, warm prove and `--proofs` export, counters and checker
   evidence; a failed write leaves `.pvr` and earlier frames intact.
5. **Docs/report (35 min).** Measurement README, `architecture.md` store/app
   map, `report4.md` last, initiative history and dashboard.

**Effort** ~5 h. Overrun: cut stress trials, never a gate.

## Gates (pre-registered, in order)

1. **Boundary.** Only `store/**`, `proofs/**`, `dfpn/**` (sink/warm seam),
   app CLI/config/error/prove/tests, docs and `measurements/plan4/` change;
   no format/checker/rules/search-default/dependency/`Cargo.lock` change;
   `make test` and `make doc` green.
2. **Surface/errors.** Each new flag/key has CLI tests including error paths;
   precedence default < file < flag; bad key/value exit 2; missing
   parent/directory exit 2 before search; corrupt database exit 3 typed with
   path/offset/cause/remedy; absent `--db` writes nothing and leaves an
   existing file untouched; JSON/text effective config.
3. **Cold adds.** A winning cold run commits accepted facts before the
   result; reopening loads the same live facts/stats; no-win creates no file;
   batching flushes at 4096 or the injected 100 ms timer and at drain; auto
   compaction matches the trigger; counters add up. Batch/count checks are
   deterministic or injected, never wall-dependent.
4. **Warm reads/no-hit identity.** Warm run on a prefilled database reports
   root/inner hits and `entries_used`, finds the win, and its `--proofs`
   export passes both checkers on the guard cells and at least one strong
   cell; empty or unrelated prefill gives counters and `.pvr` bytes identical
   to no database at `--threads 1`; a wrong/stale entry yields a walk error or
   checker rejection, never an accepted proof.
5. **Concurrency/failure.** `--threads 4` stress leaves a valid database with
   every accepted fact preserved and every claim accepted by both checkers; a
   simulated commit failure returns exit 3, no result line, no new/changed
   `.pvr`, earlier frames intact; no panic.
6. **No regression.** `make test-full` green; `tree-v2` 48/48 at one thread;
   one-thread counters/`.pvr` bytes identical without `--db`; no-db long-band
   A/B with shared profile `<= 1.01` (counters/bytes equal), no booked row or
   score change.
7. **Closure.** `report4.md` opens with the owner summary, maps gates to
   evidence; measurement README, `architecture.md`, initiative history and
   dashboard updated (plan 4 done, plan 5 next).

**Stop rule.** A format/search-default change, a no-db counter/byte
difference, a wrong accepted proof, a lost/corrupted entry or untyped failure
stops and is fixed before continuing; no gate is weakened.

## Owner questions

None. Coordinator shape, warm snapshot placement, counters, `db: null`
absence and tests are Detail; the owner may veto.

## Risks

Warm lookups could bloat the hot path: opt-in only, installed only when
non-empty, no-hit identity gated. Seeding into `Proofs` would change
capacity/fill, so hits are read-only. Commits could race output: one owner,
drain before encode/print, failure stops without writing. Power loss stays
B3's blind spot; multi-process writers are out of scope. No entry is a
claim; no speed factor, row or default change.
