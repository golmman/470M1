# Audit 9 — `solo` code and architecture

**Date:** 2026-12-09. **Type:** code / architecture. **Scope:** the 19
files `solo` changed (`5b1fb53..c6935a0`): `dfpn/{model_guide,
model_guide/features,guide,tick,together}.rs`, `guide/nnue/{format,
weights,shared,stacks,rows,update,mod}.rs`, `src/app/data.rs`, and the
bench tools (`profile.py`, `run_bench.py`, `decompose.py`, both test
files). **Session:** audit inside plan 5's closure; implements nothing.

## Method

Byte counts of non-test code (up to the file's last `#[cfg(test)]`), with
and without comments, at `5b1fb53` and `HEAD`. A scan of non-test code in
both crates and `src/` for `unwrap`/`expect`/`panic!`/`unreachable!` and
`unsafe`. The `pub` items of `nnue/weights.rs`. The copy path read line by
line. `PROVENANCE.md` rows against each `Provenance:` line. The
`Cargo.toml`/`Cargo.lock` diff (none). `make test-full`, green this
session (57 Python tests included).

## Census

| Check | Result |
| --- | --- |
| Layers and crates | `dfpn` reaches the network only through the new `Guide::wall_tick` seam (a no-op default for `Hand` and `NoGuide`) and `Network::copy_tables`, both downward; `app/data.rs` calls `Network::from_static`; checker crate untouched; no dependency change |
| File sizes (non-test, with comments / code only) | `model_guide.rs` 11,049 → **8,473** / 5,388 (split: `features.rs` 4,327); `format.rs` 7,366 → **8,428** / 6,399; `weights.rs` 2,407; every touched file under ~10 KB. The 18.3 KB and 15.2 KB totals are mostly tests |
| Panic-like sites outside tests | **18**, all `expect("invariant: …")`, same files and counts as the architecture map; `solo` added none |
| `unsafe` | one new site, `format.rs` `as_i8` (`&[u8]` read as `&[i8]`), with a `// SAFETY:` line: same size, alignment 1, every bit pattern valid, same lifetime. Sound |
| `pub` surface of `nnue/weights` | `Weights` and its `new`/`get`/`settle` are `pub(super)`; `Network::copy_tables` is `pub(crate)`; the two query methods are `#[cfg(test)]` |
| Copy path | no panic: `try_reserve_exact` (a refused allocation leaves the table borrowed), `OnceLock::set` with its result ignored, an `AtomicBool` swap so only one caller copies; readers see the borrowed table until the `OnceLock` publishes the copy |
| Provenance | `features.rs` is in row 62 with `model_guide.rs` and `grade.rs`; `format.rs` row 44 stands; `weights.rs` is new code |

## Findings

### C1 — Medium: the shipped build's data path is in no make target

The product binary is a `bundled-data` build, and only that build calls
`from_static` from `app/data.rs`. The tests behind
`#[cfg(feature = "bundled-data")]` (`tests/model_guide.rs`, e.g.
`bundled_data_needs_no_files_and_moves_nothing`) run only by hand:
plans 2–4 ran `cargo test --workspace --features bundled-data` as a plan
step, and plan 5 did not. `make test-full` builds the file-loading shape.
The bench's `tree-v1` and both-checker claims cover the bundled binary,
but only when a plan runs them. **Owner action:** backlog item: `make
test-full` also runs `cargo test --workspace --features bundled-data`
when `data/` is present.

### C2 — Low: the search-level copy tests pass silently without `data/`

`the_table_copy_keeps_the_counters` and
`threads_prove_a_win_while_the_tables_copy` return early when
`data/network.nnue` is missing, and still count as passed. This follows
the file's older `network()` pattern, and `cargo test` must not need data.
The network-level contract (`format.rs`: borrowed and owned parse alike,
a copy keeps the evaluations, a second copy and an owned table are no-ops)
uses a synthetic network and always runs. **Owner action:** none now;
fold into C1's backlog item (with `data/` present the early return is
dead).

### C3 — Low: `COPY_TABLES_AFTER` is `pub`

`dfpn/model_guide.rs` declares `pub const COPY_TABLES_AFTER`, used only in
that file and not re-exported. `guidelines.md` asks for `pub(crate)` by
default; this is the same class as audit 5 C3. **Owner action:** fix in
the next plan that touches the file.

### C4 — Low: `settle` under a refused allocation is untested

Reports 3 and 4 carried it. The branch keeps the table borrowed by
construction (`return` before any write), so the failure mode is the
small-page cost, never wrong bytes. A test needs an allocator hook the
crate does not have. **Owner action:** none; recorded.

### C5 — Info: two tool gaps carried, no new one

`ab.py` still cannot run the defaults (audit 5 C5): plan 5's equal-threads
reading named `--threads 8` again. `run_bench.py`'s unstable flag reads
(max − min) / median, so one slow run trips it (report 4 next step 2).
`profile.py` (557 lines, 11 tests) tests its callgrind path on synthetic
files only (report 1). **Owner action:** the two backlog items stand; no
new one.

## Passes

- **Seam.** The wall tick reaches the guide through a trait method with a
  default, so `Hand` and `NoGuide` are untouched and monomorphised as
  before.
- **Trajectory.** The copy holds the same bytes; a unit test pins the
  one-thread counters with the copy at 0 and never. `tree-v1` 48/48 and
  the guard repeats are identical on `close` (plan 5).
- **Threaded copy.** A unit test proves a checked win on two threads
  while one copies, and plan 5's stress run covers all 29 `best-v1` cells.
- **Size debt paid.** `model_guide.rs` was over budget at `solo`'s opening
  (audit 5 C1) and was split by the plan that changed it.

## Verdict

`solo` added one small module, one seam method and one justified `unsafe`,
with no new panic site or dependency. The gap is in the gate, not the
code: the shipped `bundled-data` shape is tested by plans, not by a make
target (C1).
