# Report 8 — F7: `foundation` closure

**Item:** F7. **Plan:** [`plan8.md`](plan8.md) (2026-11-29).
**Session:** audit and closure, 2026-11-29. **Status:** closed, owner commits.

## Goal and verdict

Run the three closure audits, record findings with severities and owner
actions, apply only the approved documentation fixes, and close `foundation`
with the status line and done definition checked item by item.

**Met.** Audits [`2`](../../audits/audit2.md) (code/architecture),
[`3`](../../audits/audit3.md) (documentation) and
[`4`](../../audits/audit4.md) (workflow) are written. The code audit passes
the layer, crate, visibility, error, panic and seam checks; it carries one
Medium layout debt and one Low pin exception. The documentation audit's four
defects are fixed. The workflow audit proposes one process change, the guard
wall gate for counter-identical refactors. `make test` and `make test-full`
pass after the changes (veto 9/9 accepted, control rejected). No search,
rules, proof-format, checker-rule or default behaviour changed in F7.

## What was done

| Item | Result |
| --- | --- |
| Code census | crate graph app -> prover + checker; no path back; 11 non-test `expect("invariant: ...")`; 0 non-test `String` errors; 7 justified `unsafe` sites; 0 over-wide `pub(super)` |
| Documentation census | 6 dead links, one 7-byte budget overrun, stale closure status, missing foundation history, two stale module comments |
| Workflow census | plans estimated 2.5–4 h but reports record no elapsed time; `make test`/`Ir` caught real defects; the guard wall gate caused the repeated reruns |
| Documentation fixes | dead links repaired; `proof-format.md` trimmed; foundation history added; ledger-row wording clarified; `lib.rs` and `main.rs` module docs corrected |
| Status | `plans/README.md` and `initiative.md` mark `foundation` closed and `F7` done |

No code file changed in F7 except module documentation comments. The four
legacy size-note files, `serde_json`'s pin and the wall-gate process change
are findings, not closure edits.

## Audits

### Code / architecture (audit 2)

The workspace has the intended shape: app at the root, prover and checker as
separate crates, app -> both and no reverse edge; the checker's source and
manifest independence tests pass. Every built seam has a contract test:
`Guide`, `Budget`, `Observer` and `ProofSource`; `ProofTable` is still a
concrete single-threaded type, as `architecture.md` says. The panic-like
census is the same 11 invariant `expect`s named in `architecture.md`, and
audit1's 11 visibility findings are already resolved by plan 5.

Two findings remain:

- **C1 (Medium):** `board.rs` 16,595 B, `lines.rs` 14,986 B, `table.rs`
  13,387 B and `proofs.rs` 10,396 B non-test exceed the ~10 KB target. Each
  has the required size-note header, but its “kept whole” reason expired at
  this audit. **Owner action:** new backlog item for an architecture-touching
  plan to split them, or a decision accepting the exception.
- **C2 (Low):** `serde_json = "1"` is floating while it serialises JSONL
  proofs. **Owner action:** pin it in the next dependency-touching plan or
  record why JSONL is outside the pin rule.

Neither is a correctness or API defect, and neither was changed here. The
done definition's wording (“without a justified header”) is met by the
headers; the audit records that the justification is spent.

### Documentation (audit 3)

Four defects, all fixed without changing a rule:

1. `proof-format.md` was 8,199 B, 7 B over 8 KiB; “a proof the checker
   accepts” became “an accepted proof”.
2. Five parity plans linked the pre-`PD11` `gotchas.md`; they now link
   `../../gotchas.md`. The movegen kill-review1 measurement README linked one
   level short; it now links `../../kill-review1.md`.
3. `bench.md` pointed at an initiative history that did not exist. A dated
   history table now covers plan1's ledger rows and plans 2–7's no-row
   sessions, and the ledger convention names the refactor-only exception.
4. The prover crate still claimed to supply the checker, and `main.rs` still
   said the search commands were stubs; both module docs now describe the
   plan-7 tree.

The remaining standing docs are within budget; `AGENTS.md` is unchanged and
still links every home. No standing document repeats the product goal factor;
superseded decisions are marked.

### Workflow (audit 4)

The plan/report cycle worked. Every plan had pre-registered gates, every miss
is kept beside its decisive rerun, and no gate was relaxed. Real defects were
caught by `make test` (message drift in plan 3; formatter and borrow mistakes
in plan 7) and by `instructions:u` (the table fill in plan 4, the guide step
in plan 5). The wall guard gate did not catch a code defect: plans 2, 4 and 7
missed it on the noisy ~0.1 s cell and passed on the allowed rerun; plan 5
kept three diagnostic rows.

**One process change proposed:** for a counter-identical refactor, gate on
`instructions:u` + counters + proof bytes and report the guard wall as a
diagnostic, not a pass/fail gate; keep the wall gate for changes that can
move the tree or per-node cost. The report also records that actual elapsed
time is missing from every report (W1) and that the ledger wording was
ambiguous (W3, fixed by audit 3).

## Done definition

1. **FR1–FR3 — met.** Plan 2 built the typed CLI/config and exit codes,
   plan 3 the library error enums, plan 4 the `Observer` progress/log path.
   Their CLI, config, no-panic, exit-code and trajectory-neutrality tests are
   in reports 2–4; `make test-full` still passes.
2. **Code audit — met with carried findings.** Layers and crates conform;
   no non-test `String` error; the 11 panic-like sites are written
   invariants; every `unsafe` site is justified and gated; every seam has a
   contract test. C1 (four size-note files) and C2 (`serde_json` pin) are
   recorded for the next plan; the size-note headers satisfy the item's
   literal wording.
3. **Counter and proof equality — met.** Report 7's every step and guard
   row has `core` 14 / 350,430 / 3,896,430 / 191,557, `1eb80b92f92c` 18 /
   68,692 / 904,368 / 53,237 and `db6a741c723f` 20 / 3,553,009 /
   44,828,946 / 2,487,550; the three `.pvr` are byte-identical to plan 6,
   both checkers accept them, and the differential is 0/0.
4. **No regression — met.** Plan 7's deciding guard row is 0.9461 versus the
   `<= 1.01` gate, and the cumulative `core` cachegrind reading is
   **+0.0000690%** versus the `<= +0.5%` gate. The earlier refactor rows are
   in reports 2–6; no row changed.
5. **Bench v2 — met.** `bench.md` has the `guard`, `matched-v1` and
   `goal-v1` columns, the 193-cell universe, the sets and the canonical cap;
   report 1's first row is 3.104 (9/20) matched and 1.023 (3/3) guard, with
   goal distance 2.971. No new row is appended for F7: no product or column
   measurement was made.

## Problems and open parts

- **C1 is carried debt.** The next architecture-touching plan should split
  the four legacy files; until then `guidelines.md` says the copied-upstream
  reason no longer holds. This is not a claim that the files are wrong.
- **C2 is a pin exception.** Pinning `serde_json` can change the lock; it
  belongs in a dependency plan, not a closure.
- **The wall-gate process change needs an owner decision** before the next
  refactor plan uses it; correctness and the veto are unaffected either way.
- **Actual session time is not recorded** in any foundation report (W1). A
  future plan should state it if “one sitting” is to be auditable.
- **Next product work:** the `guided` initiative, then `parallel`; no
  `foundation` item remains.

## Tests and evidence

`make test` (fmt, clippy `-D warnings`, licence gate, workspace tests) and
`make test-full` (fast and slow tests, `unsafe-feature`, veto: 9/9 accepted,
control rejected) passed after the documentation fixes. The documentation
link checker reports no dead relative link, and the standing documents are
within budget. No new measurement was made for F7; the bench evidence is
report 1 and the guard evidence is reports 2–7.

Audits: [`audit2`](../../audits/audit2.md),
[`audit3`](../../audits/audit3.md), [`audit4`](../../audits/audit4.md).
Plan: [`plan8.md`](plan8.md).
