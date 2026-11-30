# Plan 2 — C3: the crate name true to the repository

**Item:** C3 ([`initiative.md`](initiative.md)). **Session:** plan → execution.
**Status:** executed 2026-11-30; goal met, no bench row. **Report:** [`report2.md`](report2.md).

## Goal

Rename the three workspace packages so the crate name is the repository string
verbatim behind a one-word prefix
([`PD15`](../../decisions.md#pd15--crate-naming)): `atomic-470m1` (prover),
`atomic-470m1-check` (checker), `atomic-470m1-app` (root, the `470MI` binary).
Leave rules, search, proof bytes, counters, CLI text, output and every user
command unchanged. This is a name change, not a code change; it books no bench
row.

## Probes (read-only, 2026-11-30, HEAD `9fa2eae`)

- Cargo refuses a leading digit (tested):
  `error: invalid character '4' in package name: ... cannot start with a digit`.
  `atomic-470m1` is legal: letter first, digits and `-` after. Cargo derives the
  lib target `atomic_470m1` / `atomic_470m1_check` by replacing `-` with `_`,
  so `use` sites read `atomic_470m1::dfpn`, not `atomic-470m1::`.
- Occurrences: 47 lines — 13 in `src`, 8 in `crates`, 22 in `tests`, 4 in
  `Cargo.toml`; none in `bench`, `scripts` or `Makefile`. Live docs: 5 in
  [`architecture.md`](../../architecture.md), 30 path references in
  [`PROVENANCE.md`](../../../PROVENANCE.md), and the `AGENTS.md` layout. 41
  historical files under `docs/plans`, `docs/audits`, `docs/notes` are not
  rewritten (`MD4`).
- Two guards hardcode the name: `crates/atomic470mi-check/tests/independence.rs`
  (`["atomic470mi", "atomic_movegen"]`) and `tests/errors.rs`
  (`crates/atomic470mi/src`, `crates/atomic470mi-check/src`). Both must name
  the new crate, or the guard silently stops biting.
- `scripts/licence.sh` keys on `cargo metadata`'s `resolve.root`, not a name:
  unchanged. `--version` prints `470MI {CARGO_PKG_VERSION}` from the binary
  (`src/app/mod.rs`); `CARGO_BIN_EXE_470MI`, `target/release/470MI` and all
  flags stay. No user-visible string carries a crate name.
- Refactor fixture: the three `guard-identical` cells of `guided` plan 1
  reproduce from the current tree or the plan stops; the rename does not own a
  tree change.

## Shape

| Package (new) | Path (new) | Lib target | Owns |
| --- | --- | --- | --- |
| `atomic-470m1-app` | root `Cargo.toml`, `src/`, `tests/` | — (bin `470MI`) | CLI, config, logging, errors, writes, bench |
| `atomic-470m1` | `crates/atomic-470m1/` | `atomic_470m1` | rules, search, proof, walk |
| `atomic-470m1-check` | `crates/atomic-470m1-check/` | `atomic_470m1_check` | shakmaty checker |

Edits are mechanical and exhaustive: package names, workspace `members`, path
dependencies, dev-dependency paths, every `use` and doc-comment crate name,
`Cargo.lock` (regenerated, names only), the two guards, and the live docs that
name the crate boundary (`architecture.md`, `AGENTS.md` layout, `PROVENANCE.md`
paths in place — a move is not a re-copy, so no new row; the report records it).
The `470MI` binary, `target/` layout and release profile stay as they are;
`AGENTS.md` keeps its 8 KiB budget: paths only.

## Steps

1. Baseline: `git archive HEAD` to `/tmp/470M1-base-plan2`, release build,
   sha256; the three guard cells' counters and `.pvr` sha256. They must match
   the fixture below; a mismatch stops the plan and goes in the report.
2. Packages and directories: rename the two crate trees, the three
   `Cargo.toml`s and the member/path entries; regenerate `Cargo.lock`;
   `cargo check --workspace` to flush every import site.
3. Remaining sites: `use` lines, doc comments, `tests/`, the two guards; then
   `grep -r atomic470mi src crates tests` must be empty (historical docs aside).
4. Guards proven live: point the independence test at a checker file that
   names `atomic_470m1`, confirm it fails, revert; walk the source guard over
   both new trees.
5. Docs: architecture crate-boundary paragraph and as-built row, `AGENTS.md`
   layout, `PROVENANCE.md` paths. No historical plan, report, audit or
   measurement is rewritten.
6. `make test-full`, the guard cells, `measurements/plan2/`, `report2.md`.

Steps 2–3 each end with `cargo test --workspace` and the three cells.

## Tests (pre-registered)

- `cargo test --workspace`, `make test`, `make test-full`, `make doc` clean;
  licence gate green.
- `cargo metadata` root is `atomic-470m1-app`; no member, dependency or lock
  entry named `atomic470mi` remains.
- `470MI --version`, `470MI --help` and the CLI/log snapshots in
  `tests/{config,logging,errors}.rs` unchanged; differential 0/0; model parity
  bit-exact; both checkers accept the three guard `.pvr`.
- Independence guard forbids `atomic_470m1` and `atomic_movegen` and its
  manifest still lists exactly shakmaty, serde_json, zstd; the gap in step 4
  proves it bites.
- No new panic-like site, no `Result<_, String>`; file sizes and `pub` surface
  unchanged.
- The independence test and the source guard read paths that exist; a missing
  directory fails loudly instead of walking an empty tree.

## Gates (pre-registered; correctness first)

1. **Correctness.** `make test-full` green: fast and ignored tests,
   `unsafe-feature`, veto 9/9 accepted and control rejected, differential 0/0,
   model parity bit-exact. A disagreement vetoes.
2. **Refactor (`PD14`): counters and proof bytes.** `--threads 1`,
   `bench/sets/guard.json`, identical `mate / nodes / child_evals /
   expansions` and `.pvr` sha256 to the baseline:

   | Cell | mate | nodes | child_evals | expansions | `.pvr` sha256 |
   | --- | ---: | ---: | ---: | ---: | --- |
   | `core` | 14 | 350430 | 3896430 | 191557 | `714723211c7a024663881606b621b250234c83b92df9290ab3311396e0cb54b3` |
   | `1eb80b92f92c` | 18 | 68692 | 904368 | 53237 | `32ffb30d96ccb172d406faeee0c8f1c33c31b4bb2944bb463ca9ba89b9918684` |
   | `db6a741c723f` | 20 | 3553009 | 44828946 | 2487550 | `50f062de2a67b1dd1191a1a12d4064ee9d143441f17ee94819ee34138aafd5d0` |

   No `instructions:u` gate: no codegen input changes beyond paths, so a
   callgrind `core` reading is a diagnostic only. Guard wall is a diagnostic.
3. **Structure.** One prefix and one verbatim string everywhere; the guards
   bite (step 4); no `unwrap`/`expect`/`panic!` growth; no file over budget;
   `pub` surface unchanged.
4. **Measurement.** No `bench.md` row is appended and no ledger entry changes:
   a rename proves nothing. At most one diagnostic guard row under
   `measurements/plan2/guard/` with `--baseline-bin` the step-1 binary, its
   geomean labelled diagnostic.
5. **Scope.** Diffs are names, paths, doc references and a regenerated
   `Cargo.lock` (package names only: no version, no new dependency, no edge
   change). No code, flag, default, output, rule, ordering, proof byte, bench
   set or Makefile target changes. Historical docs untouched.

## Non-goals and risks

Out: role names (`atomic-prover`/`atomic-check`), the `store` crate, any speed
work, reopening `foundation`.

- **A site is missed** → `cargo check --workspace`, an empty
  `grep -r atomic470mi src crates tests`, and the two guards. A stale doc path
  is caught by the source guard's missing-tree check.
- **A guard is edited until it passes** → step 4 proves it bites before the
  gate is read; a guard that cannot fail is a finding, not a green test.
- **`atomic-470m1-check` reads as a third-party `check` crate** → the
  architecture crate-boundary paragraph names all three packages and the
  derivation.
- **`Cargo.lock` churn hides an edge change** → review the lock diff as
  names-only; any dependency change blocks.
- **Historical docs get rewritten** → the scope gate lists the only live docs
  that may change.
- **The tree has moved since plan 1** → step 1 stops before the rename; the
  cause is reported, not absorbed.

**Session:** ~1 h.
