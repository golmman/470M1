# Plan 7 — F6: the checker crate and `check` tree

**Item:** F6 ([`initiative.md`](initiative.md)). **Session:** plan → execution.
**Status:** proposed (2026-11-29). **Successor:** [`report7.md`](report7.md).

## Goal

Make the target crate boundary a compile-time fact: a workspace with
`atomic470mi` (prover), `atomic470mi-check` (checker, shakmaty only) and the
`470MI` binary (app, depends on both); split `check.rs` into files under
~10 KB non-test; leave rules, search, proof bytes, counters, verdicts and CLI
behaviour unchanged. Argument parsing is already in `app` (plan 2).

## Probes (read-only, 2026-11-29)

- Base is HEAD `f23c789` (audit1, visibility only). `src/check.rs` is 57,128 B:
  37,046 B non-test, 20,082 B tests. Public surface: `CheckOptions`,
  `check_paths`, `check_proof`, `Error`, `Rejection`; consumers are `app` and
  the integration tests.
- Its tests reach private `Checker` fields, `Limits`, `check`, `check_bytes`
  and `parse`; a flat split needs `pub(crate)`, never new `pub`.
- Two checker tests build proofs through `crate::format::tests::{SMALL,
  small_defended}`. Static fixtures replace them; the checker gains no prover
  dependency, not even a dev-dependency.
- `dfpn/tests.rs` calls the checker twice. The prover may take a **dev**-dep;
  the checker has no path back, so the normal graph stays app → both.
- The source guard walks `src/`; the independence test forbids `crate::`.
  Both change: `crate::` is legitimate in the checker crate, while
  `atomic470mi`/`atomic_movegen` imports and a prover dep are not.
- `make test`/`clippy`/`doc` need `--workspace`; release profiles stay at the
  root and `target/release/470MI` stays.

## Shape

| Package | Path | Owns |
| --- | --- | --- |
| `atomic470mi-app` | root `Cargo.toml`, `src/main.rs`, `src/app/`, `tests/` | CLI, config, logging, exits, writes; `470MI` |
| `atomic470mi` | `crates/atomic470mi/` | rules, search, proof, walk |
| `atomic470mi-check` | `crates/atomic470mi-check/` | shakmaty checker |

App → both libraries, `clap`, `toml`, `serde`, `serde_json`. Prover:
`atomic-movegen`, `serde_json`, `zstd`; dev-dep checker for two `dfpn` tests.
Checker: `shakmaty`, `serde_json`, `zstd`; no prover dep. App dev-deps:
`atomic-movegen`, `shakmaty` for `tests/differential.rs`. No new external
crate or version; `Cargo.lock` changes only package/edge placement.

Checker surface stays `atomic470mi_check::{CheckOptions, check_paths,
check_proof, Error, Rejection}`. `check.rs` disappears; the crate's `lib.rs`
is the old module root. Cut (final bytes may move with imports):

| `atomic470mi-check/src/` | Owns |
| --- | --- |
| `lib.rs` | docs, module declarations, re-exports, constants |
| `error.rs` | `Error`, `Rejection`, `Display`, `std::error::Error` |
| `limits.rs` | `Limits`, `within`, `STACK`/`MOST_*`/`LAST` |
| `run.rs` | entry: options, paths, proof, verdict, file/bytes |
| `compact.rs` | header, `check_compact`, `read_moves`, `number` |
| `jsonl.rs` | JSON-lines `check` |
| `rules.rs` | `parse`, `fen`, `legal`, `place`, `Place` |
| `checker.rs` | JSON-lines `Checker`, `cycle` |
| `walk/mod.rs` | `State`, `Walker`, id/judge/root/attacker walk |
| `walk/prove.rs` | `prove`, `wins_in_two`, `capture_wins`, defence, `through` |
| `tests.rs` | today's tests, imports/fixtures only |

`walk.rs` alone is ~9.6 KB before imports, hence the child. Visibility is
private unless a sibling or the test module needs it, then `pub(crate)`,
justified in `lib.rs`. No new `pub`.

**Fixtures.** Before deleting `check.rs`, write
`atomic470mi-check/tests/fixtures/{small.jsonl,small.pvr,small-defended.pvr}`
from `format::tests::{SMALL, small_defended}`; checker tests use
`include_str!`/`include_bytes!`; note them in `PROVENANCE.md`.

**Guards.** The root source guard walks all three `src/` trees. The checker
independence test walks its `src`, allows `crate::`/`super::`, forbids
`atomic470mi`/`atomic_movegen`, and reads its manifest for the three allowed
dependencies.

## Steps

Each of 2–6 ends with `cargo test --workspace`, the three guard cells at
10 s / 192 MB, the `.pvr` comparison and one cachegrind `core` reading.

1. Baseline: `git archive HEAD` (`f23c789`) to `/tmp/470M1-base-plan7`,
   release build and sha256, guard counters, plan6 guard `.pvr`, `core` `Ir`.
2. Workspace: root becomes `atomic470mi-app`; move the library to
   `crates/atomic470mi/src`; add `[workspace]`, member manifests, root
   profiles and `--workspace` Makefile targets. Keep `check.rs` in the prover
   this step; imports unchanged.
3. Checker crate: create `atomic470mi-check` with `check.rs` whole; move its
   tests to `tests.rs`; add the fixtures; app/tests/`dfpn` imports switch to
   `atomic470mi_check`; prover `pub mod check` and `src/check.rs` go.
4. Split `error.rs`, `limits.rs`, `run.rs`; re-export test-reachable names.
5. Split `rules.rs`, `compact.rs`, `jsonl.rs`, `checker.rs`.
6. Split `walk/mod.rs` + `walk/prove.rs`; all checker files under ~10 KB.
7. Docs/evidence: architecture map, `AGENTS.md` layout, `PROVENANCE.md`
   paths/split/fixture rows, Makefile/scripts, guard row,
   `measurements/plan7/`, `report7.md`, gates.

If the split is not reached by 2.5 h, stop after step 3 and report the split
continuing; no gate is relaxed.

## Tests (pre-registered)

- **Workspace:** `cargo test --workspace`, `make test`, `make doc` clean;
  `470MI` builds in debug and release; dependencies match the table; licence
  gate passes.
- **Checker:** every old unit test passes with identical assertions; nine
  fixtures accepted and the control rejected by both checkers;
  `tests/errors.rs` snapshots unchanged; independence guard green.
- **Prover:** `dfpn` round-trip tests still call the checker; differential
  0/0; imports compile with only the crate-name change. No new panic-like
  site or `Result<_, String>`; no verdict/message/flag/format change.

## Gates (pre-registered; correctness first)

1. **Correctness.** `make test-full` passes: fast and ignored tests,
   `unsafe-feature`, veto 9/9 accepted and control rejected, differential
   0/0. The three guard `.pvr` are byte-identical to
   `measurements/plan6/guard/proofs/candidate/*.pvr` and accepted by both
   checkers. A disagreement vetoes.
2. **Counters and determinism at `--threads 1`.** Every guard search keeps
   the plan 6 product: `core` 14 / 350,430 / 3,896,430 / 191,557;
   `1eb80b92f92c` 18 / 68,692 / 904,368 / 53,237; `db6a741c723f` 20 /
   3,553,009 / 44,828,946 / 2,487,550 (`mate/nodes/child_evals/expansions`);
   `mismatches: []`.
3. **Tests and structure.** `make test`/`make doc` clean; source guard covers
   all crates; checker independence proves shakmaty-only; every non-test file
   `<= ~10 KB`; no new panic-like site or `String` error.
4. **Measurement.** `core` cachegrind `Ir` per step, cumulative `<= +0.5%`;
   `#[inline]` only on a regressed function named in the report, else revert.
   Final guard row (`bench/sets/guard.json`, `--baseline-bin` the step-1
   binary, 5 interleaved repeats, 10 s, 192 MB, 1 thread, one fresh directory)
   passes at geomean `<= 1.01`; one rerun if it misses, a second blocks.
   Report coverage, per-cell spread, startup and mate-in-1 diagnostics.
5. **Scope.** `Cargo.toml`/`Cargo.lock` changes are limited to the three
   packages, dependency placement and workspace metadata; no external crate
   or version change. Diffs are moves of code, tests, fixtures, provenance,
   architecture, docs and measurements. No rule, search, evaluation, ordering,
   guide, budget, table policy, proof encoding, checker rule, verdict string,
   CLI flag, default or driver change.

## Non-goals and risks

Out: F7, the proof-db store, threads, any speed-up; moving app modules out of
the root package.

- **Cargo silently skips members.** Every `make` target gets `--workspace`.
- **A checker test grows a prover dependency.** Static fixtures replace
  `format::tests`; the independence test reads the manifest.
- **`crate::` is no longer a prover signal.** The guard tests imports and
  dependencies, not path syntax.
- **Provenance paths drift.** One path-row update and one checker split row;
  no re-copy.

**Session:** ~4 h.
