# Plan 6 — F5b: the `moves` and `format` trees

**Item:** F5, second half ([`initiative.md`](initiative.md)). **Session:**
plan → execution. **Status:** proposed (2026-11-29). **Successor:**
[`report6.md`](report6.md).

## Goal

Split `src/moves.rs` (36,229 B; 26,219 B non-test) and `src/format.rs`
(32,240 B; 22,085 B non-test) into trees whose non-test files are each under
~10 KB, with public paths, rules, proof bytes, counters and both checkers
unchanged, and cumulative `core` `instructions:u` (cachegrind `Ir`) within
+0.5%, recorded after every step. **No search, rules or format change.**
This completes F5 (`dfpn`: plan 5; `main`: conforming).

**Why now.** These are the last over-size prover modules before F6 moves
`check.rs` into its own crate. Splitting them under identical counters is
cheaper than doing it inside `proof-db` or `parallel` (`PD4`).

## Probes (read-only, 2026-11-29)

- Base is HEAD `5a7507b` (plan 5 final). Release is `codegen-units = 1` +
  fat LTO, so in-crate boundaries are no inlining barrier; `Ir` decides.
- `moves` public surface: `Mover` and `new`, `effect`, `legal`,
  `explodes_them`, `gives_check`, `exposes`, `connectable`, `plain`,
  `blasted_cheaply`, `threats`, `might_end_material`; free
  `exploding_capture`, `cannot_win`, `replies`, `has_legal_move`. Consumers
  are `dfpn`, `eval`, `lib`, `format` and `tests/differential.rs`, so the
  paths must stay `crate::moves::...`.
- `format` public surface: `Error`, `Header`, `Strategy`, `ProofSource`,
  `encode`, `encode_source`, `walk`, `walk_source`, `file`, `encode_jsonl`,
  `read`, `decode`, `strategy`. Consumers are `app::{prove,line}`, `lines`,
  `check`'s tests and the integration tests. `format::tests::{SMALL,
  small_defended}` are used by `check` and `lines`, so they stay reachable.
- `format` owns a write/read walk; top-level `walk.rs` is the measure-only
  walk, so submodule names must not confuse them.
- Test modules are 10,010 B (`moves`) and 10,155 B (`format`); they move to
  `tests.rs`, which the source guard skips.
- No Cargo/driver change; `PROVENANCE.md` rows 34–35 become split rows.

## Shape

The cut follows ~10 KB; contents are indicative, the invariants are not.
`moves/mod.rs` keeps `Mover`, its fields, `new`, `check_squares` and the
re-exports. `format/mod.rs` keeps the public surface and re-exports.

| `moves/` | Owns |
| --- | --- |
| `mod.rs` | `Mover`, fields, `new`, `check_squares`, re-exports |
| `rules.rs` | `effect`, `legal`, `quiet`, `our_king_after`, `ours_after` |
| `check.rs` | `gives_check` |
| `exposure.rs` | `exposes`, `ep_threat`, `ep_exposes` |
| `threat.rs` | `connectable`, `plain`, `blasted_cheaply`, `threats` |
| `explosion.rs` | `explodes_them`, `exploding_capture`, `exploding_en_passant`, `ep_explodes` |
| `material.rs` | `might_end_material`, `cannot_win`, `replies`, `has_legal_move` |
| `map.rs` | `piece_value`, `blockers`, `attack_map` |
| `tests.rs` | today's tests, unedited |

| `format/` | Owns |
| --- | --- |
| `mod.rs` | docs, `Header`, `Strategy`, public wrappers, re-exports |
| `error.rs` | `Error`, `Display`, `std::error::Error` |
| `source.rs` | `ProofSource`, `Closure`, `FromSearch`, `FromFile` |
| `order.rs` | `State`, `judge`, `won_at_once`, `number`, `is_capture` |
| `walk.rs` | `Chooser`, `Walk`, `walk_source`, `walk`, `strategy` |
| `encode.rs` | `encode`, `encode_source`, `file`, `header_line` |
| `decode.rs` | `read`, `decode` |
| `jsonl.rs` | `encode_jsonl` |
| `tests.rs` | today's tests, unedited |

**Privacy.** Fields stay private in `mod.rs`; child modules see them. A
method or helper called by a sibling becomes `pub(super)`. No new `pub`;
`pub(crate)` only where the old item had it. Each `mod.rs` says why.

## Steps

Each of 2–7 ends with `cargo test`, the three guard cells at 10 s / 192 MB,
the `.pvr` byte comparison and one cachegrind `core` reading.

1. Baseline: `git archive HEAD` (`5a7507b`) to `/tmp/470M1-base-plan6`,
   release build, sha256, guard counters, plan 5 guard `.pvr`, `core` `Ir`.
2. `moves` skeleton: `moves/mod.rs` + `moves/tests.rs`, `#[cfg(test)] mod
   tests;`, public re-exports; tests unchanged.
3. `moves/map.rs`, `explosion.rs`, `material.rs`: cold helpers first.
4. `moves/rules.rs`, `check.rs`, `exposure.rs`, `threat.rs`; `mod.rs` under
   10 KB.
5. `format` skeleton: `format/mod.rs` + `format/tests.rs`, re-exports;
   `format::tests` still reachable.
6. `format/error.rs`, `source.rs`, `order.rs`, `walk.rs`.
7. `format/encode.rs`, `decode.rs`, `jsonl.rs`; the old files are gone.
8. Docs and evidence: architecture map, `PROVENANCE.md` split rows,
   `measurements/plan6/`, guard row, `report6.md`, gates.

If step 4 is not reached by 2.5 h, stop after it and report `moves` done and
`format` continuing; no gate is relaxed.

## Tests (pre-registered)

- **Split:** every non-test file under ~10 KB; `cargo doc` links resolve; the
  source guard covers the new files; the licence gate passes.
- **`moves`:** every existing unit test passes unedited; differential 0/0;
  the checker fixtures are unchanged; existing imports compile unchanged.
- **`format`:** every existing unit test passes unedited; `SMALL` and
  `small_defended` are still reachable from `check` and `lines`; a JSONL
  proof re-encodes to the same bytes; both checkers accept.
- **Hygiene:** no new `unwrap`/`expect`/`panic!` outside tests, no
  `Result<_, String>`, no semantics, move order, default or format change.

## Gates (pre-registered; correctness first)

1. **Correctness.** `make test-full` passes (fast and ignored tests,
   `unsafe-feature`, veto: 9/9 accepted, control rejected, differential
   0/0). The three guard `.pvr` are byte-identical to
   `measurements/plan5/guard/proofs/candidate/*.pvr` and accepted by
   `470MI check` and `provari check`. Disagreement vetoes.
2. **Counters and determinism at `--threads 1`.** Every completed guard
   search has the plan 5 product: `core` 14 / 350,430 / 3,896,430 / 191,557;
   `1eb80b92f92c` 18 / 68,692 / 904,368 / 53,237; `db6a741c723f` 20 /
   3,553,009 / 44,828,946 / 2,487,550
   (`mate/nodes/child_evals/expansions`); `mismatches: []`. A moved counter,
   mate or `.pvr` ends the session before any timing discussion.
3. **Tests.** `make test` and `make doc` clean; the source guard passes; no
   new panic-like site outside tests; every non-test file `<= ~10 KB`.
4. **Measurement.** `core` cachegrind `Ir`, one run per step, no
   `--seconds`, same counters; record step and cumulative deltas; pass if
   cumulative `<= +0.5%`. `#[inline]` only on a function whose step
   regressed, named in the report; otherwise revert. Guard row
   (`bench/sets/guard.json`, `--baseline-bin`, 5 interleaved repeats, 10 s,
   192 MB, 1 thread, both binaries in one fresh directory) passes at geomean
   `<= 1.01`; one same-session rerun if it misses, a second miss blocks.
   Report coverage and each cell's base spread; the ~0.1 s cell is the
   recurring instrument limit. Diagnostics: median of 20 startup walls,
   mate-in-1 `Ir`.
5. **Scope.** No `Cargo.toml`/`Cargo.lock` change. Diffs are moves of
   existing `moves`/`format` code, tests, provenance, architecture, docs and
   measurements. No rules, search, evaluation, ordering, guide formula,
   budget, table policy, proof encoding, checker rule or default change; no
   driver change.

## Non-goals and risks

Out: F6, F7, the proof-db store, threads, any speed-up.

- **Inlining moves.** `moves` is the hot rules layer; the per-step `Ir` is
  the evidence. A regressing step gets an `#[inline]` hint or is reverted,
  not "absorbed".
- **`pub(super)` widens the surface.** Bounded to each tree, justified in
  its `mod.rs`, counted in the F7 code audit.
- **Provenance can go stale.** Each file keeps the upstream notice and a
  `Provenance:` line; `PROVENANCE.md` gains split rows; the licence gate
  still passes.
- **Tests reach private items.** They stay children of their module; only a
  sibling's needs become `pub(super)`.
- **The short guard cell is a ~0.1 s instrument:** report medians and
  spread; a lone factor is not a finding.

**Session (~4 h):** baseline 20, `moves` 145, `format` 95, docs and
measurement 40.
