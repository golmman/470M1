# Plan 5 — F5a: the `dfpn` tree and its three seams

**Item:** F5, first half ([`initiative.md`](initiative.md)). **Session:**
plan → execution. **Status:** proposed (2026-11-29). **Successor:**
[`report5.md`](report5.md).

## Goal

Split `src/dfpn.rs` (81,005 B, 71,716 B non-test) into a `dfpn/` tree whose
non-test files are each under ~10 KB, and land the `Guide`, `Budget` and
`ProofSource` seams in the same move, with counters, `.pvr` bytes and both
checkers unchanged, and cumulative `core` `instructions:u` (cachegrind `Ir`)
within +0.5%, recorded after every step. **No search change.**

**Why now.** `guided`, `parallel` and `proof-db` plug into these seams;
splitting first, under identical counters, is cheaper than rewriting the
search per initiative (`PD4`).

**Regrouping (plan 5).** **F5a** is `dfpn` + the seams (this plan); **F5b**
is `moves` (36 KB) and `format` (28 KB) later. `main.rs` already conforms.

## Probes (read-only, 2026-11-29)

- Base `c22644f`; release is `codegen-units = 1` with `lto = "fat"`, so a
  boundary inside one crate is no inlining barrier — the split should read
  `Ir`-neutral, and measurement decides.
- `Dfpn` has ~40 private fields; sibling-module impls need `pub(super)`,
  never `pub(crate)`. `src/search.rs` is the copied provari baseline owning
  `Key`, so the descent module is `dfpn/mid.rs`.
- `Guide` is one branch in `step`; `Budget` is `deadline`/`limit`/`eval_limit`/
  `most`/`stopped` with the limits tested before the 1024-node wall branch;
  `format::walk` already takes `impl FnMut(&Position) -> Option<Move>`.
- 9 `Dfpn::try_new` call sites (6 unit, app, 2 integration); `dfpn.rs` is
  adapted from provari `v0.1.0` and `PROVENANCE.md` row 28 says "kept whole".

## Shape

`dfpn/mod.rs` keeps the theory `//!`, `Dfpn<G, O>`, its fields, `try_new`,
the setters, `winning_move`, `proofs_full`. The cut follows ~10 KB; contents
are indicative, the invariants are not.

| Module | Owns |
| --- | --- |
| `numbers.rs` | `Numbers`, `Value`, `WON`/`LOST`, thresholds, `combine`, `scale`, `share`, `capped`, `widen`, `round`, `tie` |
| `guide.rs` / `budget.rs` / `tick.rs` | the seams and `tick`/`progress` |
| `solve.rs` / `mid.rs` / `expand.rs` | `solve`+`shorten`; the descent; `children`, `last_children`, `open_group`, `evaluate` |
| `simulate.rs` / `mates.rs` | simulation and repetition; mates, proof recording, `drop_mates` |
| `memory.rs` | `lookup`, `store`, filter and prefetch, `key`/`seen`/`remaining`/`settle`, `split`, `proofs_needed` |
| `tests.rs` | today's `mod tests`, unchanged |

**`Guide`.** `trait Guide { fn step(&self, pos, mover, attacker: Color) ->
Option<f32> }`; `Hand` is `eval::evaluate` + `band(HAND_DECISIVE, attacker)`,
`NoGuide` returns `None`. `Dfpn<G: Guide = Hand, O: Observer = Noop>`. The
app's two arms differ in type, so `prove` factors its body into `fn
prove_with<G: Guide>(...)` called from the match: no enum dispatch in the
search, no duplicated `run`.

**`Budget`.** A value, not a trait: the seam is the stop policy, later a
shared flag. It holds deadline, limits, `most`, `stopped`, with `spent(nodes,
evals)` (same order and short-circuit as today), `passed(now)`, `stop()`.
`set_limit`/`set_eval_limit`/`set_most` and `pub stopped` become delegations
and a `stopped()` accessor; `nodes`/`evals` stay on the search.

**`ProofSource`.** `trait ProofSource { fn winning_move(&mut self, pos:
&Position) -> Option<Move> }` in `format`, blanket-implemented for the
existing closure, with `walk`/`encode`/`FromSearch` generic over it; the
`prove.rs` call site does not change. The store impl arrives with `proof-db`.

**Fields and tests.** Fields shared by siblings become `pub(super)` (only
inside `dfpn`; `mod.rs` says why). Today's tests move to `dfpn/tests.rs`
unchanged.

## Steps

Each of 2–7 ends with `cargo test`, the guard counters, and one cachegrind
`Ir` reading of `core` against the step-1 baseline.

1. Baseline: `git archive c22644f` to `/tmp/470M1-base-plan5`, release build,
   sha256, guard counters and `.pvr`, `core` `Ir`.
2. Skeleton: `dfpn/mod.rs` + `dfpn/tests.rs`, `pub(super)` fields, per-file
   `//!` headers with a `Provenance:` line.
3. `numbers.rs`. 4. `guide.rs` (trait, impls, `Dfpn<G, O>`, app helper).
5. `budget.rs`. 6. `ProofSource` + tests.
7. `memory.rs`, `mates.rs`, `simulate.rs`, `expand.rs`, `mid.rs`, `solve.rs`,
   `tick.rs`; `mod.rs` under 10 KB non-test.
8. Seam tests; `PROVENANCE.md` split row; architecture as-built map;
   `report5.md` and `measurements/plan5/`; gates and guard row.

## Tests (pre-registered)

- **Split:** every non-test file under ~10 KB; `cargo doc` links resolve; the
  source guard (`tests/errors.rs`, already recursive) covers the new files.
- **`Guide`** on `Hand` and `NoGuide`: `NoGuide` is `None` everywhere;
  `Hand` is `Some` in `{0, 1, 2}`; a position the attacker clearly wins reads
  2 and its colour mirror 0; a balanced one 1; no turn dependence.
- **`Budget`:** each limit stops at exactly its value (existing counter
  fixtures keep pinning this); unlimited never stops; a passed deadline stops
  at the next 1024-node tick; `most` unchanged.
- **`ProofSource`:** a closure and a table-backed source give the same
  indices; an exhausted source is `Error::Walk`, an illegal move
  `Error::Move`.
- **Unchanged search:** every existing `dfpn` unit test passes unedited; the
  cadence and `Noop` tests still pass.

## Gates (pre-registered; correctness first)

1. **Correctness.** `make test-full` passes (fast and ignored tests,
   `unsafe-feature`, veto: 9/9 accepted, control rejected; differential 0/0).
   The three guard `.pvr` are byte-identical to
   `measurements/plan4/guard/proofs/candidate/*.pvr` and accepted by `470MI
   check` and `provari check`. Disagreement vetoes.
2. **Counters and determinism at `--threads 1`.** Every completed guard
   search has the plan 4 product: `core` 14 / 350,430 / 3,896,430 / 191,557;
   `1eb80b92f92c` 18 / 68,692 / 904,368 / 53,237; `db6a741c723f` 20 /
   3,553,009 / 44,828,946 / 2,487,550 (`mate/nodes/child_evals/expansions`);
   `mismatches: []`. A moved counter, mate or `.pvr` ends the session before
   any timing discussion.
3. **Tests.** `make test` and `make doc` clean; the source guard passes; no
   new `unwrap`/`expect`/`panic!` outside tests; each seam has a contract
   suite.
4. **Measurement.** `core` cachegrind `Ir`, one run per step, no `--seconds`,
   same counters; record the step and cumulative deltas; pass if cumulative
   `<= +0.5%`. `#[inline]` only on a function whose step regressed, named in
   the report. Guard row (`bench/sets/guard.json`, `--baseline-bin`, 5
   interleaved repeats, 10 s, 192 MB, 1 thread, both binaries copied into one
   fresh directory) passes at geomean `<= 1.01`; one same-session rerun if
   the first misses, a second miss blocks. Diagnostics: median of 20 startup
   walls, mate-in-1 `Ir`.
5. **Scope.** No `Cargo.toml`/`Cargo.lock` change. Diffs are moves of
   existing `dfpn` code, the three seams, tests and docs. No search decision,
   evaluation, ordering, guide formula, budget value, table policy, proof
   encoding, checker rule or default changes; no driver change.

## Non-goals and risks

Out of scope: F5b, F6, F7, a learned guide, threads, a store, no harness
change, no speed-up.

- **Inlining moves.** `codegen-units = 1` + fat LTO argues it will not; the
  per-step `Ir` is the evidence, and a regressing step gets an `#[inline]`
  hint or is reverted, not "absorbed".
- **`pub(super)` widens the private surface.** Bounded to `dfpn`, justified
  in `mod.rs`, counted in the F7 code audit.
- **Provenance can go stale.** Each file keeps the upstream notice and a
  `Provenance:` line; `PROVENANCE.md` gains a split row; the licence gate
  still passes.
- **The short guard cell is a ~0.1 s instrument** (plans 2–4): report medians
  and spread; a lone factor is not a finding.

**Session (~4 h):** baseline 20, skeleton 30, numbers 25, guide 40, budget
30, ProofSource 25, rest 60, tests 20, measurement 25, docs 15.
If step 7 is not reached by 2.5 h, stop after step 6, report the seams as
F5a-done and the rest as F5a-continues; no gate is relaxed.
