# Audit 5 — `parallel` code and architecture

**Date:** 2026-12-08. **Type:** code / architecture. **Scope:** the code
`parallel` added or changed (`86c003a..c344687`): `table/`, `proofs/`,
`dfpn/{store,together,spread,pause,mod,numbers,memory,model_guide}.rs`,
`src/app/{values,config}.rs`, and the bench tools it touched.
**Session:** audit inside plan 3's closure; implements nothing.

## Method

Byte counts per file, with the in-file test module and `mod tests;` lines
removed, both with and without comments, at `86c003a` (the opening) and
`HEAD`. `rg` over non-test code for `unwrap`/`expect`/`panic!`/`unsafe`,
`pub` items, `Result<_, String>`, locks and thread spawns. `PROVENANCE.md`
rows against each `Provenance:` line. `Cargo.toml`/`Cargo.lock` diff.
`make test-full` (green, this session).

## Census

| Check | Result |
| --- | --- |
| Layers and crates | `dfpn` uses `table` and `proofs` downward only; the app reaches `proofs::MAX_THREADS` only for the `Threads` range; the checker crate is untouched |
| Dependencies | no change to any `Cargo.toml` or `Cargo.lock`; licence gate green |
| Panic-like sites outside tests | 18 `expect("invariant: …")`, the same files and counts as at the opening; `parallel` added none |
| `unsafe` | new sites are the `Zeroed` impls for the atomic slots and `Send`/`Sync` for `Pages`, each with a `// SAFETY:` line; the `unsafe-feature` gate is green |
| `String` errors | none added |
| Locks | two `Mutex`es (`Store::settled`, `Pause`) and one `Condvar`, all poison-tolerant; no lock on the per-node path |
| Provenance | `table/`, `proofs/`, `pause.rs`, and `{store,together,spread,…}.rs` have rows 72–75 and matching lines |
| Seam contracts | the table and proofs contract suites run alone and shared, plus concurrent stress tests (`table/tests.rs`, `proofs/tests.rs`) |

**File sizes (bytes of non-test code; with comments / code only):**

| File | Opening | Now |
| --- | ---: | ---: |
| `dfpn/mod.rs` | 10,338 / 3,474 | **11,744** / 4,355 |
| `dfpn/numbers.rs` | 11,289 / 6,720 | **12,520** / 7,378 |
| `dfpn/model_guide.rs` | 10,178 / 7,182 | **11,049** / 7,900 |
| `src/app/config.rs` | 9,540 / 8,412 | **10,230** / 8,880 |
| `table/mod.rs` (was `table.rs`, 19,326) | — | 9,787 / 5,535 |
| `proofs/mod.rs` (was `proofs.rs`, 10,579) | — | under 9,300 |
| `lines.rs`, `board.rs` | 14,986, 16,595 | unchanged |

`table/tests.rs` is 10.6 KB, all test code. The budget counts non-test
code, so it **passes** (plan 3's open question, done definition 8).

## Findings

### C1 — Medium: four files `parallel` changed are over ~10 KB counting comments

`dfpn/mod.rs`, `numbers.rs` and `model_guide.rs` were already at or over
10 KB at the opening and grew by 0.7–1.4 KB; `config.rs` crossed it. All
four are under 9 KB of code without comments; `dfpn/mod.rs` is mostly its
`//!` map (4.4 KB of code). `guidelines.md` says "~10 KB of non-test code"
without saying whether comments count, and the rule "split by the first
plan that changes it" (`PD14`) was not applied. **Owner action:** decision
(Detail, recorded by the next documentation session): the budget counts
non-test lines including comments; then the next plan
that changes each file splits it (`numbers.rs` first: it holds two
concerns, the numbers and EF-PN's scaling).

### C2 — Low: `lines.rs` and `board.rs` stay over budget

15.0 and 16.6 KB of non-test code, untouched since guided plan 2, without
a header line saying why. Not a `parallel` regression. **Owner action:**
backlog item, split when next changed.

### C3 — Low: `pub` items in private modules

`dfpn::pause::Pause` and its methods, and the `table::filter` methods, are
`pub` inside private modules, so they are crate-visible in practice, but
`guidelines.md` asks for `pub(crate)` by default. `pause.rs` was copied
whole from provari. **Owner action:** fix in the next plan that touches
them; no behaviour change.

### C4 — Info: two copies of the poison-tolerant lock

`store::lock` and `Pause::lock` both do `lock().unwrap_or_else(
PoisonError::into_inner)`. One line each; merging would couple the copied
`pause.rs` to `store`. **Owner action:** none.

### C5 — Info: `ab.py` cannot run the defaults

A side naming no `--threads` gets `--threads 1`, so plan 3 named the
default's value (`--threads 8`). Correct for one-thread A/Bs, a trap for a
defaults reading on another host. **Owner action:** backlog item: an
explicit `--side-defaults NAME` that passes nothing and records the
effective threads, with a test.

## Passes

- The shared store is one `Arc<Store>`; the one-thread path keeps its
  counters on the worker, and `--threads 1` is byte-identical over three
  plans (`tree-v1` 48/48, guard `.pvr` sha256 equal).
- `Threads` keeps its rule beside the value (`values.rs`), with tests for
  1, 4, 64, 65, 1000 and a failed probe.
- The stretch-lock deadlock argument is written in `proofs/mod.rs`, and
  `Store::new` asserts its thread bound in debug builds.

## Verdict

The threading code fits the architecture: downward dependencies, no new
dependency, no new panic site, justified `unsafe`, contract-tested seams.
The debt is file size (C1, C2), mostly comments, and a budget rule that
does not say whether comments count.
