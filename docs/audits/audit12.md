# Audit 12 — `tune` code / architecture

**Date:** 2026-12-10. **Type:** code / architecture. **Scope:** plan 2's
product change (`dfpn/numbers.rs`, its test, `dfpn/tests.rs`,
`tests/logging.rs`), the re-trained profile, `bench/sweep_score.py` and the
`tree-v2` pin. **Session:** audit inside plan 3's closure; implements
nothing.

## Method

Read the diff `8e5134c..76c41b3`, the current `scale` and its three steps,
the size and `pub` surface of every touched file, the panic-like sites,
`Cargo.toml`/`Cargo.lock` and the licence gate, and the profile and golden
provenance. Re-ran the same-tree checks on the closure build (report 3,
gate 1).

## Findings

### C1 — Low: `dfpn/numbers.rs` is over the size guideline and grew

`numbers.rs` was 12,520 B at `8e5134c` (about 11.9 KB outside its test
module) and is 13,301 B now (about 12.7 KB outside it). The guideline is
"source files stay under ~10 KB of non-test code", and "an oversized file
is split by the first plan that changes it". Plan 2 changed it, added the
`EF_B` comment and a 27-line test, and did not split it; the header gives
no size reason. No correctness or performance risk, but the next change
pays more. **Owner action:** fix in the next plan that touches
`dfpn/numbers.rs` — split the EF-PN scaling (`scale`, `perturb_model_step`,
`exp10`) or the parameter block from the value arithmetic, keeping one
home per constant.

### C2 — Info: the value is pinned by the counters and `tree-v2`, not by the unit test

The new test calls `scale(..., Some(1.0))` on a fresh proof number 4 and
asserts `4 * (1 + EF_B)`. It pins the formula; it does not pin `EF_B`'s
value. Two tuples in `dfpn/tests.rs` (`seed_zero_keeps_the_core_tree_unchanged`,
`one_thread_repeats_exactly`) were re-pinned, and `bench/golden/tree-v2.json`
pins 48 searches. The golden is the real pin: a value edit fails it even
when the unit test still passes. **Owner action:** none; recorded.

### C3 — Info: the hand path shares `EF_B` by design

`scale` uses EF-PN's formula at steps 0 and 2 and the model formula
between them; `EF_B` is read in both. The fitted value therefore moved the
hand guide too (guard 0.8024 → 0.9205, report 2). The code says steps 0
and 2 are EF-PN's "as the hand guide uses it", but the shared constant is
easy to miss. **Owner action:** backlog — a separate hand-path `EF_B`
(plan 3's backlog table, `notes/ideas.md` §5b).

### C4 — Info: the profile names a dirty worktree, not a commit

`pgo/aarch64.json` records `source.commit 8e5134c`, `dirty 10`, the train
list's digest and the generating binary `25010186…`; the profile digest is
`146acf88…`. This is the same shape as `speed` plan 1 and is enough to
re-train, but the exact source is a worktree state. The closure rebuild
reproduced the booked binary `225d68bc…` from HEAD under rustc 1.100.0,
so the committed profile matches the committed tree. **Owner action:**
none; a re-train plan records its patch.

### C5 — Info: the progress test's new cell has no reason comment

`tests/logging.rs` replaced `DEEP` with `START` because at `EF_B` 16 the
hand guide proved `DEEP` in about 1 s, before the 1 s progress tick. The
constant is back at 8, and `START` is still a safe choice (no tuning will
prove it in 2 s), but the test does not say why the cell changed.
**Owner action:** fix in the next plan touching `tests/logging.rs` — one
comment line.

## Checklist

| Question | Answer |
| --- | --- |
| Layer and crate dependencies | pass: the change is inside `dfpn/` (search); the test module sits beside it; `tests/logging.rs` is an integration test; no upward call, no cycle |
| File sizes | **C1**: `numbers.rs` 13.3 KB total / ~12.7 KB non-test; every other touched file is under its guideline |
| `pub` surface | pass: `EF_B` stays private; the test uses private items; no new `pub` |
| `unwrap`/`expect`/`panic!` count | pass: 18 `expect("invariant: ...")` sites, unchanged and the same as `architecture.md`; the new test uses `assert_eq!` |
| `String` errors | pass: none added |
| Duplicated logic | pass with a note: `sweep_score.py` repeats plan 1's one-off `decide.py` statistic; `test_tools.py` pins equality on plan 1's two real sweeps, and the tool has a README row and blind spots |
| Seams have contract tests | pass: no seam changed |
| `unsafe` sites | pass: none added; `make unsafe-feature` green |
| Dependency licences, ages and pins | pass: `Cargo.toml` and `Cargo.lock` unchanged since `8e5134c`; `scripts/licence.sh` green |
| Tool rule (`PD22`) | pass: `sweep.py` serves a second plan unchanged; `sweep_score.py` is the promoted tool, with stub tests and a README row; no plan script was copied |
| Same-tree checks | pass: `tree-v1` 0/48, `tree-v2` 48/48; plan 3 re-ran 48/48 on `225d68bc` (rustc 1.100.0) and on the host's 1.100.1 build `f803b6aa`; guard repeats identical, proofs and counters unmoved |

## Passes

- **Correctness first.** `make test-full` green: 498 Rust and 82 Python
  tests, `unsafe-feature`, veto (fixtures accepted, controls rejected).
- **The change is one constant.** The diff is the `EF_B` value, its
  comment, one formula test, two re-pinned tuples and one logging cell;
  no algorithm, format or dependency moved.
- **The pin is the tree, not the source text.** `tree-v2` on two
  toolchains and both guard guides is what makes the value's adoption
  checkable.

## Verdict

Plan 2's product change is a one-constant tree change with no layer,
licence, panic or dependency defect. The debt is local and named: an
oversized `numbers.rs` that the next touching plan must split (C1), and
three small records for the next plans (C3–C5).
