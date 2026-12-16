# Audit 15 — `proofdb` code / architecture

**Date:** 2026-12-16. **Type:** code / architecture. **Scope:** the product
code, tests and bench tool added or changed by `proofdb` plans 1–7
(`2f9d44c..be41c51`): `store/**`, the `ProofSink` seam in `proofs/**` and
`dfpn/**`, app `cli`/`config`/`dbconfig`/`error`/`commands/{prove,db}`,
`tests/{proofdb,db_commands}.rs` and `bench/{proofdb.py,test_tools.py}`.
**Session:** audit inside plan 8's closure; implements nothing.

## Method

Read the diff `2f9d44c..be41c51`, module headers and layer imports, the
non-test byte counts (up to each file's test module), `pub` items of
`store`, panic-like sites and `String` errors in new non-test code, the
`ProofSink` and store contract tests, `Cargo.toml`/`Cargo.lock`, and
`PROVENANCE.md` against the proofdb copies. Re-ran `make test-full` and
`make doc` on the closure tree: 241 fast Rust tests, 5 ignored tests, 86
Python tests, `unsafe-feature` gate, veto (9 fixtures accepted, control
rejected); 90/90 plan 7 evidence proofs rechecked by both checkers.

## Findings

### C1 — Low: three non-test files sit over the ~10 KB size guideline

`crates/atomic-470m1/src/store/error.rs` is 10,349 B (new in plan 2, grew
with `Worker`), `src/app/commands/prove.rs` grew 8,403 → 10,416 B in plans
4–5, and `src/app/config.rs` grew 13,549 → 13,814 B total (10,472 B
non-test) when plan 4 added `[prove] db`. None has the one-line size reason
`guidelines.md` asks for; plan 4's measurement README records the
`error.rs` exception, not the file. No correctness or performance risk, but
the rule is "split by the first plan that changes it". **Owner action:** fix
in the next plan that touches each file — split error display from the enum,
extract the db/result helpers from `prove.rs`, and split the config tables
from `config.rs`.

### C2 — Low: the batching window has two implementations

The app's `Pending` (`src/app/commands/prove/db.rs`) and the store's `Batch`
(`store/batch.rs`) both implement "4096 accepted facts or 100 ms after the
first" and both have injected-clock tests. They share the constants
`BATCH_RECORDS`/`BATCH_WAIT`, so they agree today; a policy change must
edit two state machines. **Owner action:** fix in the next plan that touches
batching — keep one implementation (or one shared state type) and delete
the other path, keeping the deterministic tests.

### C3 — Low: `bench/proofdb.py` copies `runs.prove` and reads a private helper

`proofdb.py::run_prove` repeats `runs.prove`'s argv, `taskset`, rusage
before/after, JSON parsing and proof digest handling, and calls the private
`runs._rusage`; it adds only the `db` field and a testable argv builder.
This is the copy PD22 asks tools not to make. **Owner action:** fix in the
next bench-tool plan — let `runs.prove` return the extra fields (or accept
an extra-field hook) and call it from `proofdb.py`; keep the stub tests.

### C4 — Low: four public store items have no product caller

After plan 7 moved the app to `add_batch`, `Coordinator::add`,
`Coordinator::failed`, `Store::path` and `Snapshot::entries` are used only
by tests (or not at all). `guidelines.md` asks for `pub(crate)` by default;
the single-fact coordinator path is still worth a contract test, but the
surface is wider than the binary uses. **Owner action:** fix in the next
plan that touches `store` — narrow or remove them and keep the tests on the
remaining path.

### C5 — Info: the committed profile is stale after proofdb plans 4–5

The committed `pgo/aarch64.profdata` predates the proofdb search-seam and
app changes (report 6 records 49 mismatch warnings; plan 7's A/B carried 12
in db-only functions). Evidence used the plain bundled release; no proofdb
correctness or search-tree effect. **Owner action:** none here; the drafted
`speed` plan 8 owns the refresh decision.

## Checklist

| Question | Answer |
| --- | --- |
| Layer and crate dependencies | pass: `store` imports only `board::Move` (rules) and std; `ProofSink` lives in `proofs` with a default no-op; `dfpn` depends on `proofs`, not `store`; app wires `store` to the sink; no cycle or upward call |
| File sizes | **C1**: `store/error.rs` 10,349, `prove.rs` 10,416 and `config.rs` 10,472 non-test bytes; every other touched non-test file is under ~10 KB (`prove/db.rs` 9,025 non-test) |
| `pub` surface | **C4**: store API otherwise narrow and documented; `BATCH_*` exported only for the app sink; no `dyn` on the node path |
| `unwrap`/`expect`/`panic!` count | pass: 18 `expect("invariant: ...")` sites, same files/counts as the architecture map; proofdb added none outside tests; new non-test code has no bare unwrap/expect/panic |
| `String` errors | pass: one typed `store::Error` with path/offset/cause/remedy and `IoOp`; app maps it to exit 3; no new `Result<_, String>` |
| Duplicated logic | **C2**: batching window in app `Pending` and store `Batch`; **C3**: `bench/proofdb.py` duplicates `runs.prove` |
| Seams have contract tests | pass: `ProofSink` tests cover NoSink, recording sink, inserted-only facts, warm hit/miss and stop flag; store codec/dominance/recovery/compaction contract tests; app CLI/TOML/error tests |
| `unsafe` sites | pass: none added; existing `unsafe` count unchanged; `make unsafe-feature` green |
| Dependency licences, ages and pins | pass: `Cargo.toml`/`Cargo.lock` unchanged in proofdb; licence gate green; no copied fragment, so no new `PROVENANCE.md` row |
| Tool rule (`PD22`) | pass with **C3**: one-offs stated why; `bench/proofdb.py` is a reusable tool with stub tests and README row, but copied one run helper |
| Correctness and regression | pass: `make test-full` green; 90/90 plan 7 evidence proofs accepted by both checkers; plan 7 identity 48/48 and fresh-db counters/bytes equal no-db |

## Passes

- **Correctness first.** Every proofdb claim was decided by both checkers;
  `make test-full` includes the slow kill/compaction tests, `unsafe-feature`
  and the veto.
- **Format and recovery.** Header/record/frame bytes are pinned; dominance,
  idempotency, `ANY`, truncation, bitflip and killed-process matrices pass;
  compaction is deterministic and preserves every live lookup.
- **Seams stay narrow.** `ProofSink` is monomorphised with a default no-op,
  so the no-db path compiles it out; plan 7's batched sink kept the format,
  sync contract and search trajectory.
- **Evidence is reproducible.** `bench/proofdb.py` refuses thread mismatch,
  non-header unions and checker disagreement, and emits no factor/geomean.

## Verdict

`proofdb` added a durable store, a clean opt-in seam and checked exports
with no layer, licence, panic, `unsafe` or dependency defect. The debt is
local and named: size exceptions the next touching plans must pay (C1), two
duplicated state machines/helpers (C2, C3) and an over-wide store surface
(C4). The stale committed profile is already tracked by `speed` plan 8 (C5).
