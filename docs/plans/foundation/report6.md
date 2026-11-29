# Report 6 — F5b: the `moves` and `format` trees

**Item:** F5, second half. **Plan:** [`plan6.md`](plan6.md) (2026-11-29).
**Session:** execution, 2026-11-29. **Status:** complete, owner commits.

## Goal and verdict

Split `src/moves.rs` (36,229 B; 26,219 B non-test) and `src/format.rs`
(32,240 B; 22,085 B non-test) into trees whose non-test files are each under
~10 KB, with public paths, rules, proof bytes, counters and both checkers
unchanged, and cumulative `core` `Ir` within +0.5%. No search, rules or
format change; F5 is complete.

**Met.** The `moves` tree is 9 files, the largest non-test file 6,361 B
(`threat.rs`); the `format` tree is 9 files, the largest non-test file
8,881 B (`walk.rs`). At `--threads 1` every guard search has the plan 5
counters, the three guard `.pvr` are byte-identical to plan 5 and accepted by
`470MI check` and `provari check`, the final guard row reads geomean
**1.0092** with 3/3 coverage (gate `<= 1.01`), and cumulative `core`
cachegrind `Ir` is **−0.0000040%** (gate `<= +0.5%`). `make test-full`
passed (veto 9/9, control rejected). No regressing step needed an
`#[inline]` hint.

## What was built

Both old files are gone; `mod moves;` and `mod format;` resolve to
directories, so every `crate::moves::…` and `crate::format::…` path is
unchanged.

`src/moves/mod.rs` keeps the theory `//!`, `Mover` and its fields, `new`,
`check_squares` and the free-function re-exports. Sibling modules reach the
private fields; helpers stay private unless a sibling uses them, then they are
`pub(super)`, which stops at `moves`. The cut, non-test bytes:

| Module | Bytes | Owns |
| --- | ---: | --- |
| `mod.rs` | 6,086 | theory, `Mover`, fields, `new`, `check_squares` |
| `rules.rs` | 2,299 | `effect`, `legal`, `quiet`, `our_king_after`, `ours_after` |
| `check.rs` | 2,916 | `gives_check` |
| `exposure.rs` | 3,387 | `exposes`, `ep_threat`, `ep_exposes` |
| `threat.rs` | 6,361 | `connectable`, `plain`, `blasted_cheaply`, `threats` |
| `explosion.rs` | 2,551 | `explodes_them`, `exploding_capture`, `exploding_en_passant`, `ep_explodes` |
| `material.rs` | 3,363 | `might_end_material`, `cannot_win`, `replies`, `has_legal_move` |
| `map.rs` | 2,356 | `piece_value`, `blockers`, `attack_map` |

`src/format/mod.rs` keeps the module docs, `Header`, `Strategy`, the format
version and the public re-exports. The cut, non-test bytes:

| Module | Bytes | Owns |
| --- | ---: | --- |
| `mod.rs` | 1,633 | docs, `Header`, `Strategy`, `VERSION`, re-exports |
| `error.rs` | 1,700 | `Error`, `Display`, `std::error::Error` |
| `source.rs` | 2,990 | `ProofSource`, `Closure`, `FromSearch`, `FromFile` |
| `order.rs` | 2,467 | `State`, `judge`, `won_at_once`, `number`, `is_capture` |
| `walk.rs` | 8,881 | `Chooser`, `Walk`, `walk_source`, `walk`, `strategy` |
| `encode.rs` | 2,566 | `encode`, `encode_source`, `file`, `header_line`, `LEVEL` |
| `decode.rs` | 2,826 | `read`, `decode` |
| `jsonl.rs` | 1,906 | `encode_jsonl` |

`moves/tests.rs` (9,426 B) and `format/tests.rs` (9,576 B) are the moved
test modules, otherwise unedited. `format::tests::{SMALL, small_defended}`
stay reachable from `check` and `lines`; the `format` tests still import the
order and source names from `super`, now private re-exports.

**Privacy.** `Mover`'s fields stay private in `moves/mod.rs`, so child modules
see them and no field needed `pub(super)`. The helpers `quiet`,
`our_king_after`, `ours_after`, `ep_explodes`, `blockers`, `attack_map` and
`piece_value` became `pub(super)` because a sibling calls them. In `format`,
`Closure`, `FromSearch`, `FromFile`, `Chooser`, `State` and the order
functions became `pub(super)`; `pub(crate)` was not added. Each `mod.rs` says
why. No public item was added or removed: `Error`, `Header`, `Strategy`,
`ProofSource`, `encode`, `encode_source`, `walk`, `walk_source`, `file`,
`read`, `decode`, `encode_jsonl` and `strategy` keep their paths.

## Steps and measurement

Each step ended with `cargo test`, the three guard cells at 10 s / 192 MB, the
`.pvr` byte comparison and one cachegrind `core` reading
(`measurements/plan6/step*.json`):

| Step | `Ir` Δ | Counters | Proofs |
| --- | ---: | --- | --- |
| 1 baseline `5a7507b` | — | plan 5 | plan 5 |
| 2 `moves/mod.rs` + `tests.rs` | +0.0000320% | same | identical |
| 3 `map.rs`, `explosion.rs`, `material.rs` | +0.0000294% | same | identical |
| 4 `rules.rs`, `check.rs`, `exposure.rs`, `threat.rs` | +0.0000318% | same | identical |
| 5 `format/mod.rs` + `tests.rs` | +0.0000321% | same | identical |
| 6 `error.rs`, `source.rs`, `order.rs`, `walk.rs` | +0.0000306% | same | identical |
| 7 `encode.rs`, `decode.rs`, `jsonl.rs` | −0.0000040% | same | identical |

The moves are `Ir`-neutral. Each step's change is at most ~2,000 instructions
in 6e9 (≈ 3e-7), the same order as the instrument's jitter; the final tree
reads −0.0000040%. The step-1 baseline is 424 instructions below plan 5's
recorded reading for the same binary (`9a0af48b…`), which bounds the
same-binary run-to-run difference at ≈ 7e-8 of 6e9.

## Gates

1. **Correctness — passed.** `make test-full` passed (fast and ignored tests,
   `unsafe-feature`, veto: 9/9 fixtures accepted, control rejected;
   `measurements/plan6/test-full.txt`). The three guard `.pvr` are
   byte-identical to `measurements/plan5/guard/proofs/candidate/*.pvr`
   (`proofs/cmp.txt`) and accepted by both checkers (`claims.json`). No
   disagreement.
2. **Counters and determinism — passed.** Every step and all three guard rows
   have `core` 14 / 350,430 / 3,896,430 / 191,557; `1eb80b92f92c` 18 /
   68,692 / 904,368 / 53,237; `db6a741c723f` 20 / 3,553,009 / 44,828,946 /
   2,487,550 (`mate/nodes/child_evals/expansions`); no mismatch.
3. **Tests — passed.** `make test` and `make doc` clean; the source guard
   passes over the new files; no new non-test `unwrap`/`expect`/`panic!`
   (the six invariant `expect`s are the same six); every non-test file is
   `<= 8,881 B`.
4. **Measurement — passed.** `core` `Ir` **−0.0000040%** (gate `<= +0.5%`)
   with identical counters. Guard row, final binary, 5 interleaved repeats,
   10 s, 192 MB, 1 thread: coverage 3/3, geomean **1.0092** (gate `<= 1.01`),
   every claim accepted by both checkers. The noisiest cell was `core`
   (factor 1.0404) despite neutral `Ir`: candidate spread 8.9%, base spread
   4.1%. `1eb80b92f92c` is the ~0.1 s instrument (base spread 16.1%).
   Diagnostics: mate-in-1 `Ir` −0.0163%; median of 20 startup walls 11.645 →
   14.090 ms (ratio 1.210) with 91%/57% per-side spread, so the ratio is
   noise.
5. **Scope — passed.** No `Cargo.toml`/`Cargo.lock` change. Diffs are moves
   of existing `moves`/`format` code, tests, provenance, architecture, docs
   and measurements; no rules, search, evaluation, ordering, guide formula,
   budget, table policy, proof encoding, checker rule or default changed; no
   driver change (`scope.txt`).

## Problems and findings

- **Private `use` is not a child module's import in non-test builds.** The
  `format` tests still say `use super::{State, is_capture, judge, number,
  won_at_once}`; a plain re-export in `mod.rs` is unused when the test module
  is absent, so that re-export is `#[cfg(test)]`. Test code is unchanged.
- **Source-order, not dependency order, set the cuts.** `ProofSource` and
  `Closure` sit above the walk in the old file while `FromSearch`/`FromFile`
  sit below it; `source.rs` therefore owns both halves and `walk.rs` imports
  the two choosers. No code moved between them.
- **`pub(super)` was used on cross-module helpers, not fields.** As in plan 5,
  fields declared in `moves/mod.rs` are visible to every child; the rule is
  private unless a sibling uses it, so only methods and free functions called
  across modules are `pub(super)`, and only to `moves` or `format`. Audit 1
  confirmed the plan-6 surface is clean.
- **The noisy cell moved.** In this row `core` (1.0404) was the outlier, not
  `1eb80b92f92c` (0.9896); the geomean still passes and `Ir` shows no cost.
  Report coverage and per-cell spread beside the geomean, as plan 5 did.
- **Startup is noise at ~12 ms.** Its ratio flipped above 1 after plans 2–5
  read below it; the 91%/57% spread is the honest reading.

## Tests

Every existing unit test passes unedited; the split adds no test. The
pre-registered checks are covered as follows:

- **Split:** every non-test file `<= 8,881 B`; `cargo doc` resolves the new
  module links; `tests/errors.rs::the_source_guard_holds` walks the new files;
  the licence gate passes.
- **`moves`:** the 5 unit tests, differential 0/0, the checker fixtures and
  every existing import are unchanged.
- **`format`:** the 5 unit tests; `SMALL` and `small_defended` are still
  reachable from `check` and `lines`; a JSONL proof re-encodes to the same
  bytes; both checkers accept.
- **Hygiene:** no new `unwrap`/`expect`/`panic!` outside tests, no
  `Result<_, String>`, no semantics, move order, default or format change.

## Open parts and next steps

- `F6` (checker crate `atomic470mi-check`, `check.rs` split, argument parsing
  in app) is next; `F7` closes the initiative with the three audits.
- `F5b` adds no seam; `ProofSource` already carries the store's future impl.
- `Shortening`, `split`, `proofs_needed` and every public `moves`/`format`
  path are unchanged.

Evidence: `measurements/plan6/` (`README.md` indexes it).
