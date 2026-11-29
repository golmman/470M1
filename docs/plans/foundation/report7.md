# Report 7 — F6: the checker crate and the workspace

**Item:** F6. **Plan:** [`plan7.md`](plan7.md) (2026-11-29).
**Session:** execution, 2026-11-29. **Status:** complete, owner commits.

## Goal and verdict

Make the target crate boundary a compile-time fact: `atomic470mi` (prover),
`atomic470mi-check` (checker, shakmaty only) and `atomic470mi-app` (the
`470MI` binary, depends on both); split `check.rs` into files under ~10 KB
non-test; leave rules, search, proof bytes, counters, verdicts and CLI
behaviour unchanged.

**Met.** The workspace builds as three packages; `check.rs` is gone and the
checker is 10 non-test files, the largest 7,125 B (`compact.rs`). Every guard
search has the plan 6 counters; the three guard `.pvr` are byte-identical to
plan 6 and accepted by both checkers; the final guard row's allowed rerun
reads geomean **0.9461** with 3/3 coverage (gate `<= 1.01`); the cumulative
`core` cachegrind `Ir` change is **+0.0000690%** (gate `<= +0.5%`).
`make test-full` passed (veto 9/9, control rejected, differential 0/0). No
search, rules, format or checker-rule change; no `#[inline]` hint.

## What was built

Root `Cargo.toml` is `atomic470mi-app` (`src/main.rs`, `src/app/`,
`tests/`); `crates/atomic470mi/` holds the library moved whole from `src/`;
`crates/atomic470mi-check/` holds the checker. Root profiles and
`target/release/470MI` are unchanged in meaning. `Cargo.lock` gains only the
two member packages and the dependency edges; no external crate or version
changed.

| Package | Depends on | Owns |
| --- | --- | --- |
| `atomic470mi-app` | `atomic470mi`, `atomic470mi-check`, `clap`, `toml`, `serde`, `serde_json`; dev `atomic-movegen`, `shakmaty` | CLI, config, logging, exits, writes, integration tests |
| `atomic470mi` | `atomic-movegen`, `serde_json`, `zstd`; dev `atomic470mi-check` | rules, search, proof, walk |
| `atomic470mi-check` | `shakmaty`, `serde_json`, `zstd`; no dev-deps | the independent checker |

The old `src/check.rs` became this tree (non-test bytes after `cargo fmt`):

| File | Bytes | Owns |
| --- | ---: | --- |
| `lib.rs` | 3,325 | docs, modules, public surface, `VERSION`, `FIELDS` |
| `error.rs` | 1,638 | `Error`, `Rejection`, `Display`, `std::error::Error` |
| `limits.rs` | 2,158 | `Limits`, `within`, `STACK`, `MOST_*`, `LAST` |
| `run.rs` | 5,904 | `CheckOptions`, `check_paths`, `check_proof`, verdict, file/bytes |
| `compact.rs` | 7,125 | header, `check_compact`, `read_moves`, `number` |
| `jsonl.rs` | 1,981 | the JSON-lines `check` |
| `rules.rs` | 2,007 | `parse`, `fen`, `legal`, `place`, `Place` |
| `checker.rs` | 6,569 | JSON-lines `Checker`, `cycle` |
| `walk/mod.rs` | 5,754 | `State`, `Walker`, id/judge/root/attacker walk |
| `walk/prove.rs` | 5,392 | `prove`, `wins_in_two`, `capture_wins`, defence, `through` |
| `tests.rs` | 12,684 | the old tests, fixture-backed (test file, not counted) |

**Surface and privacy.** The crate exposes only `CheckOptions`,
`check_paths`, `check_proof`, `Error` and `Rejection`. `pub(crate)` is used
only where a sibling or the test module needs it (`Checker`, `Walker`,
`Place`, `Shown`, the three `MOST_*` constants and the test-only re-exports
in `lib.rs`). No new `pub`. `Walker::new` and `Checker::new` were added so
that sibling modules construct them without exposing every field; fields a
sibling reads (`next`, `places`, `edges`, `won`) are `pub(crate)`.

**Fixtures.** Before deleting `check.rs`, `small.jsonl`, `small.pvr` and
`small-defended.pvr` were written from `format::tests::{SMALL,
small_defended}` into `crates/atomic470mi-check/tests/fixtures/`; the checker
tests use `include_str!`/`include_bytes!` and no prover dev-dependency. Their
sha256 are in `PROVENANCE.md`'s independent-material note.

**Guards.** `tests/errors.rs` now walks `src/`, `crates/atomic470mi/src/` and
`crates/atomic470mi-check/src/` for `String` errors and bare panic-like
calls. `crates/atomic470mi-check/tests/independence.rs` walks the checker's
source (forbidding `atomic470mi`/`atomic_movegen`) and reads its manifest
(only `serde_json`, `shakmaty`, `zstd`; no dev-dependency). `make
test`/`clippy`/`doc` and the test targets use `--workspace`/`--all`.

## Steps and measurement

Each step ended with `cargo test --workspace`, the three guard cells at
10 s / 192 MB, the `.pvr` comparison and one cachegrind `core` reading
(`measurements/plan7/step*.json`):

| Step | `Ir` Δ | Counters | Proofs |
| --- | ---: | --- | --- |
| 1 baseline `f23c789` | — | plan 6 | plan 6 |
| 2 workspace + prover move | +0.0000463% | same | identical |
| 3 checker crate (whole file + fixtures) | +0.0000670% | same | identical |
| 4 `error`, `limits`, `run` | +0.0000675% | same | identical |
| 5 `rules`, `compact`, `jsonl`, `checker` | +0.0000698% | same | identical |
| 6 `walk/mod` + `walk/prove` | +0.0000690% | same | identical |

Every step is within ~4,000 instructions in 6e9; the step-1 baseline
`6,007,176,239` differs from plan 6's final `6,007,178,098` by −1,859, inside
the instrument's jitter. The final pair's gate-4 `core` reading is
**+0.0000384%**; mate-in-1 is +0.0168%. Startup (median of 20 interleaved
mate-in-1 walls) is 11.275 → 11.445 ms, ratio 1.015, with wide per-side
spreads: noise at ~11 ms.

## Gates

1. **Correctness — passed.** `make test-full` passed (fast and ignored tests,
   `unsafe-feature`, veto: 9/9 fixtures accepted, control rejected;
   `measurements/plan7/test-full.txt`). The three gate `.pvr` are
   byte-identical to `measurements/plan6/guard/proofs/candidate/*.pvr`
   (`proofs/cmp.txt`) and accepted by `470MI check` and `provari check`
   (`proofs/claims.json`). Differential full is `mismatches: 0`
   (`differential.txt`). No disagreement.
2. **Counters and determinism — passed.** Every step and both guard rows have
   `core` 14 / 350,430 / 3,896,430 / 191,557; `1eb80b92f92c` 18 / 68,692 /
   904,368 / 53,237; `db6a741c723f` 20 / 3,553,009 / 44,828,946 / 2,487,550
   (`mate/nodes/child_evals/expansions`); no mismatch.
3. **Tests and structure — passed.** `make test` and `make doc` clean over the
   workspace; the root source guard covers all three trees; the independence
   tests pass; every non-test checker file is `<= 7,125 B`; no new panic-like
   site or `String` error. The checker's one non-test `expect` is the same
   invariant `number` had in `check.rs`.
4. **Measurement — passed on the allowed rerun.** `core` `Ir` +0.0000690%
   cumulative (gate `<= +0.5%`). Guard row, final binary, 5 interleaved
   repeats, 10 s, 192 MB, 1 thread, fresh directory: the first row read
   **1.0261** (3/3; `core` 1.0218, `db6a741c723f` 0.9966, the ~0.13 s cell
   1.0608 with 18% base spread) and missed `<= 1.01`; the plan's one
   same-session rerun in a second fresh directory read **0.9461** (0.8711 /
   0.9704 / 1.0018) and held. Every claim was accepted by both checkers. The
   ~0.13 s cell is the recurring instrument limit; the factor flip between
   runs means no lever is claimed. No `#[inline]` hint was needed.
5. **Scope — passed.** `Cargo.lock` changes are the two member packages and
   dependency edges only. Diffs are moves of code, tests, fixtures,
   provenance, architecture, docs and measurements; no rule, search,
   evaluation, ordering, guide, budget, table policy, proof encoding, checker
   rule, verdict string, CLI flag, default or driver change (`scope.txt`).

## Problems and findings

- **One checker test needed both sides.** `answers_damaged_proofs_as_the_reader_does`
  compares the checker with the prover's `format` reader, not just fixtures;
  the plan's probe counted only the two fixture-building tests. With the
  checker forbidden a prover dependency, the test moved to
  `crates/atomic470mi/src/format/tests.rs`, where the prover's dev-dependency
  on the checker is legal. Its assertions are preserved (`check_proof`'s
  `valid`/`error` replaces the private `check_bytes` result). The checker
  keeps 14 unit tests plus the two independence tests.
- **`make test` caught two mechanical misses before any timing.** A stale
  formatter run left `tests.rs` unformatted, and a `parts(&bytes)` borrow
  became needless after the fixture change from `Vec<u8>` to `&[u8]`. Both
  were fixed; no gate was relaxed.
- **Visibility stayed bounded.** The split needed `pub(crate)` for `Checker`,
  `Walker`, `Place`, `Shown` and the walker fields a sibling reads, plus
  test-only re-exports; it added no `pub`. Both `new` constructors are
  internal conveniences, not API.
- **The first guard row missed.** Its geomean was 1.0261, driven by the
  noisiest cell; the allowed rerun read 0.9461. Both rows, their spreads and
  both fresh directories are recorded; the report does not average them.
- **Documentation drift found and fixed.** `lib.rs` still said the checker
  "uses nothing from the rest of the crate (a test reads this file)"; it now
  states the crate boundary and the source/manifest independence test.

## Tests

Every old unit test passes after fixture construction was replaced with
`include_str!`/`include_bytes!`; the moved fuzz test still passes with its
assertions. `dfpn`'s two round-trip tests call the checker through the dev
dependency; the differential stays 0/0; `tests/errors.rs` snapshots are
unchanged; the checker fixtures are accepted and the control rejected by both
checkers. No `Result<_, String>`, no new `unwrap`/`expect`/`panic!` outside
tests, and no format, order or default change.

## Open parts and next steps

- `F7` closes `foundation`: the three audits, a closing report and the status
  line. `F5`/`F6` are done.
- The `atomic470mi-check` surface is unchanged from `check.rs` for the app and
  the integration tests; `walk`'s `ProofSource` and the store's future
  implementation are untouched.
- The next product work is the `guided` initiative after `F7`; this plan adds
  no seam and no speed-up.

Evidence: `measurements/plan7/` (`README.md` indexes it).
