# Report 5 — F5a: the `dfpn` tree and its three seams

**Item:** F5, first half. **Plan:** [`plan5.md`](plan5.md) (2026-11-29).
**Session:** execution, 2026-11-29. **Status:** complete, owner commits.

## Goal and verdict

Split `src/dfpn.rs` (81,008 B) into a `dfpn/` tree whose non-test files are
each under ~10 KB, and land the `Guide`, `Budget` and `ProofSource` seams in
the same move, with counters, `.pvr` bytes and both checkers unchanged, and
cumulative `core` `Ir` within +0.5%. No search change.

**Met.** The tree is 15 files, the largest non-test file 9,956 B (`mod.rs`),
and the three seams are in. At `--threads 1` every guard search in every step
has the plan 4 counters, the three guard `.pvr` are byte-identical to plan 4
and accepted by `470MI check` and `provari check`, the final guard row reads
geomean **0.9967** with 3/3 coverage (gate `<= 1.01`), and cumulative `core`
cachegrind `Ir` is **+0.1693%** (gate `<= +0.5%`). `make test-full` passed
(veto 9/9, control rejected). One regressing step was named (the guide seam,
step 4) and stayed inside the gate, so no `#[inline]` hint was needed.

## What was built

`src/dfpn/mod.rs` keeps the theory, `Dfpn<G: Guide = Hand, O: Observer =
Noop>`, its fields, `try_new`, `set_seed`, `winning_move` and `proofs_full`;
`[cfg(test)] mod tests;` points at `tests.rs`. The cut, non-test bytes:

| Module | Bytes | Owns |
| --- | ---: | --- |
| `mod.rs` | 9,956 | theory, `Dfpn`, fields, construction, proof read-back, history index |
| `numbers.rs` | 8,872 | `Numbers`, `Value`, thresholds, `combine`, `scale`, `share`, `widen`, `tie` |
| `memory.rs` | 8,105 | `key`/`seen`/`remaining`/`settle`, lookup, store, filter, prefetch, `split`, `proofs_needed` |
| `simulate.rs` | 7,654 | repetition, Kawano's simulation of a sibling's proof |
| `mid.rs` | 7,450 | the descent |
| `evaluate.rs` | 6,637 | what is known about one child before searching it |
| `record.rs` | 6,523 | proof recording, `keep_attacker`, `add_proof`, `drop_mates` |
| `expand.rs` | 5,682 | `children`, `last_children`, the delayed plain-move group |
| `mates.rs` | 5,132 | exposed positions, recomputation, mates, explosions |
| `budget.rs` | 4,944 | the `Budget` seam and its setters |
| `replay.rs` | 4,326 | the null-threat replay |
| `guide.rs` | 4,260 | the `Guide` trait, `Hand`, `NoGuide` |
| `solve.rs` | 3,403 | `solve`, `shorten`, `Shortening` |
| `tick.rs` | 1,792 | the clock tick and the progress snapshot |

`tests.rs` (9,456 B) is the moved test module, plus the new seam tests. Each
file has a `//!` responsibility line and a `Provenance:` line; `PROVENANCE.md`
row 28 now points at `src/dfpn/` and gains the plan 5 split row.

**`Guide`.** A trait, `fn step(&self, pos, mover, attacker) -> Option<f32>`;
`Hand` is `eval::evaluate` + the three-way band, `NoGuide` is `None` always.
`Dfpn` is generic over it (monomorphised, no `dyn`) and keeps a zero-sized
`guide` field. The app's two arms now differ in type, so `prove::run` only
matches and `prove_with<G: Guide>` holds the body: no enum dispatch, no
duplicated `run`, and the `prove.rs` proof call site is unchanged.

**`Budget`.** A value: deadline, node and evaluation limits, the move limit
and the `stopped` flag, with `spent(nodes, evals)` keeping the old order and
short-circuit, `passed(now)` and `stop()`. `set_limit`, `set_eval_limit` and
`set_most` are delegations in `budget.rs`; the public `stopped` field became
`stopped()`. `nodes`/`evals` stay on the search, so the counters still repeat
exactly.

**`ProofSource`.** A trait with a blanket impl for `FnMut(&Position) ->
Option<Move>`, and `FromSearch<S: ProofSource>`; a table-backed source and a
closure give the same indices, an exhausted source is `Error::Walk`, an
illegal move `Error::Move`. Rust cannot infer a closure's signature through a
blanket impl, so `walk`/`encode` keep their closure parameters and hand the
walk a `Closure<F>`; `walk_source`/`encode_source` take any source. Every
existing call site is textually unchanged.

## Steps and measurement

Each of steps 2–7 ended with `cargo test`, the three guard cells at 10 s /
192 MB, the `.pvr` byte comparison and one cachegrind `core` reading
(`measurements/plan5/step*.json`):

| Step | `Ir` Δ | Counters | Proofs |
| --- | ---: | --- | --- |
| 1 baseline `c22644f` | — | plan 4 | plan 4 |
| 2 `mod.rs` + `tests.rs` | +0.000001% | same | identical |
| 3 `numbers.rs` | +0.000001% | same | identical |
| 4 `guide.rs` + `Dfpn<G, O>` | +0.1681% | same | identical |
| 5 `budget.rs` | +0.1693% | same | identical |
| 6 `ProofSource` | +0.1693% | same | identical |
| 7 the rest of the tree | +0.1693% | same | identical |

The split itself, `Budget` and `ProofSource` are `Ir`-neutral; only the
guide seam's generic `step` moved the count, and that step is named here as
the regressing step. It was not "absorbed": +0.168% is measured, not hidden,
and no `#[inline]` was added because the cumulative stayed at a third of the
gate. Same-binary `Ir` runs differ by ~100 instructions in 6e9 (2e-8).

## Gates

1. **Correctness — passed.** `make test-full` passed (fast and ignored tests,
   `unsafe-feature`, veto: 9/9 fixtures accepted, control rejected;
   `measurements/plan5/test-full.txt`). The three guard `.pvr` are
   byte-identical to `measurements/plan4/guard/proofs/candidate/*.pvr`
   (`proofs/cmp.txt`) and accepted by both checkers (`proofs/claims.json`).
   No disagreement.
2. **Counters and determinism — passed.** Every step and all three guard rows
   have `core` 14 / 350,430 / 3,896,430 / 191,557; `1eb80b92f92c` 18 /
   68,692 / 904,368 / 53,237; `db6a741c723f` 20 / 3,553,009 / 44,828,946 /
   2,487,550 (`mate/nodes/child_evals/expansions`); no mismatch.
3. **Tests — passed.** `make test` and `make doc` clean; the source guard
   passes; no new non-test `unwrap`/`expect`/`panic!`; every seam has a
   contract suite (below). File sizes: every non-test file `<= 9,956 B`.
4. **Measurement — passed.** `core` `Ir` **+0.1693%** (gate `<= +0.5%`) with
   identical counters. Guard row, final binary, 5 interleaved repeats, 10 s,
   192 MB, 1 thread: coverage 3/3, geomean **0.9967** (gate `<= 1.01`),
   every claim accepted by both checkers. The easy cell is the ~0.1 s
   instrument: its base spread was 16.7% in the deciding row, but 20.8% and
   21.1% in the two earlier rows, which therefore booked no factor for it and
   read 1.0041 and 1.0059. All three rows pass; the final-binary row decides.
   Diagnostics: mate-in-1 `Ir` +0.00025%; median of 20 startup walls 14.440 →
   13.790 ms (ratio 0.955) with 75%/52% per-side spread, so the ratio is
   noise.
5. **Scope — passed.** No `Cargo.toml`/`Cargo.lock` change. Diffs are moves
   of `dfpn` code, the three seams, tests and docs; no search decision,
   evaluation, ordering, budget value, table policy, proof encoding, checker
   rule or default changed; no driver change (`scope.txt`).

## Problems and findings

- **Closure inference breaks through a blanket impl.** `impl<F: FnMut(..)>
  ProofSource for F` compiles, but a caller passing `|pos| ...` to
  `walk(impl ProofSource)` cannot infer the closure's argument type. The
  resolution is `Closure<F>` + `walk_source`/`encode_source`: the plan's
  "call sites unchanged" holds, and the store uses the source-taking entry
  point. This is a Rust limitation, not a seam cost.
- **`pub(super)` belongs on cross-module helpers, not fields.** `Dfpn` is
  declared in `dfpn/mod.rs`, so its private fields are visible to every child
  module; leaving them private is narrower than `pub(super)` (which at depth 1
  means the whole crate). The rule is private unless a sibling uses it; then
  `pub(super)` stops at `dfpn`. Audit 1 found this split had over-widened
  seven methods and four constants, since narrowed; `mod.rs`'s header states
  the rule.
- **Two extra modules and one merge.** `evaluate` and `record` were split
  from `expand`/`mates` to keep every file under 10 KB, and `replay` sits
  apart from `simulate`; the plan called its module table indicative. The
  `SIMULATION` budget constant went with `simulate`, `GROUP` with `memory`.
- **The source guard now skips `tests.rs` by name.** A `tests.rs` beside its
  module is test-only by construction, and `src/dfpn/tests.rs` has no
  `#[cfg(test)]` marker of its own. Every non-test file is still covered.
- **The easy guard cell is the recurring instrument limit.** Its base spread
  was 20.8%, 21.1% and 16.7% in the three rows; plans 2–4 recorded the same.
  A future row should state coverage and spread beside the geomean.
- **Startup is noise at 13 ms.** The ratio flipped from 1.075 to 0.836
  between two sessions of the same code with only comments changed; the
  spread (84%) is the honest reading.
- **A comment-only edit changed the binary's sha256** (`5c78cb13…` →
  `ccecfe45…` → `9a0af48b…`) with identical `Ir`, counters and proof bytes.
  Each rebuild was verified that way and the row re-run, so `env.json` names
  the tree that was measured; the earlier rows are kept.

## Tests

Seam and split tests, all in `cargo test`:

- `guide::tests`: `NoGuide` is `None` everywhere; `Hand` is `Some` in
  `{0, 1, 2}`; a clear win reads 2 and its colour mirror 0; a balanced
  position reads 1 whoever moves.
- `budget::tests`: unlimited never stops; each limit stops exactly at its
  value; a passed deadline is reported; `most` defaults to `None`; `stop()`.
- `format::tests`: a closure and a table-backed `ProofSource` give the same
  indices and header; an exhausted source is `Error::Walk`; an illegal move
  is `Error::Move`.
- `dfpn::tests`: the pinned 100,000-node core tree, seed determinism and
  proof acceptance, repetition, the 50-move limit, progress cadence and
  `Noop`, live-root reset, a passed deadline stopping at the wall tick, the
  move limit on a mate in one — every existing test unchanged apart from the
  guide *type* at its `try_new` call site.
- `errors.rs::the_source_guard_holds` covers the new files.

## Open parts and next steps

- `F5b` (`moves` 36 KB, `format` 28 KB) and `F6` (checker crate) are open.
- `format.rs` still holds the walk, its chooser and encoding; the plan-5
  proof seam is the piece `proof-db` needs.
- `Shortening`, `split` and `proofs_needed` keep their `dfpn::` paths through
  re-exports; no consumer changed.
- The `Observer`/`Progress` seam is unchanged from plan 4; `Budget` is the
  value a shared stop flag will wrap for `parallel`.

Evidence: `measurements/plan5/` (`README.md` indexes it).
