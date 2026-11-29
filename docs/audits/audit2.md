# Audit 2 — `foundation` code and architecture

**Date:** 2026-11-29. **Type:** code / architecture. **Scope:** the whole
workspace after plan 7 (`F6`), i.e. the three crates and the app; audit1's
visibility items are re-checked, not reopened. **Session:** audit; implements
nothing. Fixes approved here are documentation-only and recorded separately.

## Method

Read-only census: `cargo metadata --no-deps`, `cargo tree`, a Python scan of
every `pub(super)`/`pub(crate)` declaration for non-test call sites, byte
counts split at the first `#[cfg(test)]`, `rg` for panics, `String` errors and
`unsafe`, and `cargo test --workspace`; `make test` and `make test-full` were
then run as read-only gates (`make test-full`: veto 9/9 accepted, control
rejected).

## Census

| Check | Result |
| --- | --- |
| Crate graph | app -> `atomic470mi` + `atomic470mi-check`; prover -> `atomic-movegen`, `serde_json`, `zstd`; checker -> `shakmaty`, `serde_json`, `zstd`; no cycle, no prover path into the checker |
| Checker independence | `crates/atomic470mi-check/tests/independence.rs` passes (source import guard and manifest guard) |
| Non-test file size | four files over the ~10 KB target (C1); `dfpn/mod.rs` 9,952 B is the closest below it |
| `pub(super)` surface | 79 in `dfpn`, 8 in `moves`, 13 in `format`; all have a sibling caller or a sibling tuple-struct construction; no item escapes its tree |
| `pub(crate)` | the checker's `Shown`, `check_file`, `read_moves`, `Place.ep` and `wins_by_capture` are same-file or test-only; `app::log::progress_message` is test-only; no crate escape |
| Panic-like non-test | 11, all `expect("invariant: ...")`: `board` 3, `moves` 6 (`threat` 4, `check` 2), checker `compact` 1, `app/commands/bench` 1; no `unwrap`, `panic!`, `unreachable!` |
| `String` errors | 0 outside tests; the three remaining helpers are test code |
| `unsafe` | 7 sites (2 wasm/linux extern declarations, 1 raw slice, 1 aarch64 asm, 1 x86 prefetch, 1 madvise); every call has a `SAFETY:` reason; `make unsafe-feature` passes |
| Seam tests | `Guide` (3 tests in `guide.rs`), `Budget` (5 in `budget.rs` + deadline/move-limit in `dfpn/tests`), `Observer` (sampling, tick and `Noop` tests), `ProofSource` (closure vs table contract in `format/tests`); `ProofTable` is still a concrete type, as `architecture.md` says |
| Dependencies | licence gate passes; newest adds are clap 4.6.8 (2026-11-16) and toml 1.2.1 (2026-11-06), both older than seven days; `atomic-movegen`, `zstd` and `shakmaty` are `=x.y.z` |

## Findings

### C1 — Medium: four legacy files exceed the ~10 KB non-test target and their size note has expired

| File | Non-test bytes | Header claim |
| --- | ---: | --- |
| `crates/atomic470mi/src/board.rs` | 16,595 | kept whole by plan1 |
| `crates/atomic470mi/src/lines.rs` | 14,986 | kept whole by plan1 |
| `crates/atomic470mi/src/table.rs` | 13,387 | kept whole by plan2 |
| `crates/atomic470mi/src/proofs.rs` | 10,396 | kept whole by plan2 |

Each file has the one-line size note that `guidelines.md` requires, so the
done definition's letter holds. The note's reason does not: “copied upstream,
kept whole” is explicitly not a reason past the next code audit, and this is
that audit. The code is correct and covered; the debt is layout, not
behaviour. The splits were outside F5 (`dfpn`, `moves`, `format`) by plan.

**Owner action:** new backlog item for the next architecture-touching plan:
split `board`, `lines`, `table`, `proofs` (or record an accepted exception as
a decision). No counter or proof-byte change is implied.

### C2 — Low: `serde_json` is floating although it writes proof bytes

`serde_json = "1"` is a semver range in all three manifests. It serialises
the JSON-lines proof format, so `guidelines.md`'s pin rule (pinned when a
dependency touches rules, search or proof bytes) applies to it. The compact
`.pvr` path is pinned through `zstd = "=0.13.3"`, and the rules/search pins are
correct. `Cargo.lock` presently selects 1.0.154.

**Owner action:** pin `serde_json` in the next dependency-touching plan, or
record why JSONL is outside the pin rule. No re-lock in this closure.

### C3 — Info: two module docs were stale after the plan-7 crate move

`crates/atomic470mi/src/lib.rs` still said the prover crate supplies “the
independent checker”, and `src/main.rs` still said the search commands were
“stubs or reference-side only”. Both are documentation drift, not API or
behaviour defects; fixed under audit 3 (D4).

### Passes

- **P1 layers and crates:** the target dependency direction is a compile-time
  fact; the checker has no path to the prover, and the app is the only crate
  that depends on both.
- **P2 visibility:** audit1 F1/F2/F5 are resolved (the 11 over-wide
  `pub(super)` markers are private), and the current surface is
  sibling-driven. The `Closure` tuple field is visible because `walk` and
  `encode` construct it; a constructor would narrow it but is not needed.
- **P3 errors and panics:** every layer has its own error enum; the remaining
  panic-like sites are written invariants, not user-triggerable paths.
- **P4 seams:** every built seam has a contract test; the future store-backed
  `ProofSource` has the same test to meet.
- **P5 unsafe and licence:** every `unsafe` call is justified and guarded by
  `make unsafe-feature`; the licence gate is green.

## Verdict

The architecture and correctness rules hold; layer, crate and visibility
boundaries conform. **C1** is layout debt carried to the backlog, **C2** is a
pin exception, and **C3** is fixed as documentation. No code behaviour
changed in this audit.
