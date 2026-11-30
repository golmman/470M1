# Report 2 — `C3`: the crate name true to the repository

**Plan:** [`plan2.md`](plan2.md) (`C3`). **Session:** execution, 2026-11-30.
**Elapsed time:** ~10 min (first archive 16:31 UTC, last check 16:40 UTC).
**Status:** met. The three packages are renamed; code, counters, proof bytes,
CLI text and every user command are unchanged, and no bench row is booked.

## Goal and verdict

The plan asked to rename the workspace packages to `atomic-470m1` (prover),
`atomic-470m1-check` (checker) and `atomic-470m1-app` (root, `470MI` binary):
the repository string verbatim behind `atomic-` (`PD15`). The rename is
mechanical and exhaustive: package names, member and path entries, `use`
sites, doc comments, the two name guards, `Cargo.lock` names and the live doc
references.

**Met.** `cargo metadata` reports root `atomic-470m1-app` and workspace members
`atomic-470m1`, `atomic-470m1-app`, `atomic-470m1-check`. No member,
dependency or lock entry named `atomic470mi` remains, and
`grep -r atomic470mi src crates tests` is empty. The binary is still
`target/release/470MI`, `--version` still prints `470MI 0.1.0`, and the CLI
snapshots are unchanged.

## Evidence

| Check | Result |
| --- | --- |
| Baseline (`git archive`, `/tmp/470M1-base-plan2`) | commit `69c4771`; binary sha256 `4a740d95…ee4d92`, the plan1 candidate |
| Guard cells 3/3 | `mate / nodes / child_evals / expansions` identical to the baseline; `.pvr` sha256 identical |
| Both checkers | every candidate guard proof accepted by `470MI check` and `provari check` (exit 0) |
| Diagnostic guard row | 3/3, counters_identical `true`, geomean **1.0127**; wall only, labelled diagnostic, not a ledger factor |
| `cargo metadata` | root `atomic-470m1-app`; no stale member or lock package |
| Name grep | empty over `src`, `crates`, `tests`, `Cargo.toml`, `Cargo.lock` |
| Guards | independence guard fails on a temporary `atomic_470m1` probe (reverted); source guard walks both new trees and fails loudly on a missing root |

Evidence is under [`measurements/plan2/`](measurements/plan2/README.md):
`baseline/env.json`, `guard/` (driver row), `guard/guard-identical.json` and
`guard/proofs/`. The candidate binary sha256 is `dd99f0f2…5065b`; the digest
moves with source paths, not with behaviour.

## Gates

1. **Correctness.** `make test-full` is green: `fmt`, `clippy -D warnings`,
   licence gate, fast and ignored tests, `unsafe-feature`,
   veto 9/9 accepted and the control rejected, differential 0/0 and model
   parity bit-exact. No disagreement.
2. **Refactor (`PD14`).** On `bench/sets/guard.json` at `--threads 1`, the
   three cells give exactly the pre-registered counters and `.pvr` sha256
   (`714723…54b3`, `32ffb3…8684`, `50f062…d5d0`). No `instructions:u` gate
   was required because no codegen input changed beyond paths; guard wall is
   the diagnostic above.
3. **Structure.** One prefix and one verbatim string everywhere; the
   independence guard forbids `atomic_470m1` and `atomic_movegen` and its
   manifest still lists exactly `serde_json`, `shakmaty`, `zstd`. The source
   guard reads `crates/atomic-470m1/src` and `crates/atomic-470m1-check/src`
   and fails on a missing tree. No panic-like growth; `pub` surface and file
   sizes are unchanged apart from the names.
4. **Measurement.** No `bench.md` row and no ledger entry was added. The one
   `--baseline-bin` row under `measurements/plan2/guard/` is a diagnostic.
5. **Scope.** The diff is names, paths, doc references, one import-order fix
   and a regenerated `Cargo.lock`. The lock's dependency edges are unchanged;
   package order and names follow the new lexicographic names. No code, flag,
   default, output, rule, ordering, proof byte, bench set or `Makefile` target
   changed. Historical plans, reports, audits, measurements and `PD15`'s
   explanation of the old spelling are untouched.

## Scope changes and problems

- `cargo fmt` reordered one import block in `tests/differential.rs`:
  `atomic_470m1` now sorts before `atomic_movegen`. This is the only
  non-name formatting effect of the rename.
- `Cargo.lock` moved the `atomic-movegen` package block after the renamed
  packages; versions, checksums and dependency edges are identical.
- `PROVENANCE.md` paths were updated in place. A move is not a re-copy, so no
  row was added; the plan is recorded here.

## Open parts and next steps

- No open part in `C3`. The `guided` initiative remains open on its own
  goal; plan2 does not change its status, gates or ledger.
- The next `guided` work is the L1/L2 lever from `report1.md`, with its own
  plan, guard and held-out reading.
