# Audit 3 — `foundation` documentation

**Date:** 2026-11-29. **Type:** documentation. **Scope:** `AGENTS.md`,
`README.md`, `PROVENANCE.md`, `docs/*.md`, the `foundation` initiative and
plans/reports, and the module docs changed by the closure. **Session:** audit;
implements nothing. The fixes below are documentation-only and were applied
in the closure.

## Method

A link checker over every Markdown link in the files above (relative paths,
ignoring external URLs and anchors); byte counts for the budgets in
`workflow.md`; a read of each standing document's status and decision
markers; and `rg` for claims that the plan-7 crate move invalidated.

## Census

| Budget | Result |
| --- | --- |
| `AGENTS.md` (8 KiB) | 4,289 B |
| standing `docs/` (8 KiB each, `bench.md` ledger exempt) | `proof-format.md` was 8,199 B, 7 B over; the others 4,545–7,337 B |
| `planN.md`, `auditN.md` (8 KiB) | plans 7,720–8,191 B; audits under budget |
| `reportN.md` (12 KiB) | reports 8,488–10,529 B |
| status entries | one line per initiative in `plans/README.md`; foundation's line was stale at closure |

## Findings

### D1 — Low (fixed): `proof-format.md` was 7 bytes over its budget

8,199 B against 8 KiB. The sentence “a proof the checker accepts” became “an
accepted proof”; no rule changed, and the file is now under budget.

### D2 — Low (fixed): six relative links were dead

| File | Link | Cause |
| --- | --- | --- |
| `plans/parity/plan1.md`–`plan5.md` | `gotchas.md` | moved to `docs/gotchas.md` (`PD11`) |
| `plans/movegen/measurements/kill-review1/README.md` | `../kill-review1.md` | one level short; the file is `plans/movegen/kill-review1.md` |

The parity plans now point at `../../gotchas.md`; the measurement README at
`../../kill-review1.md`. Their text is unchanged.

### D3 — Low (fixed): `bench.md` points at an initiative history that did not exist

`bench.md` says a plan that appends no ledger row is recorded in the active
initiative's history. Plans 2–7 appended no row by design (refactor guard
rows), but `foundation` had no `history.md` and no history section. Added a
dated history table to `initiative.md`, including the plan1 ledger rows and
the no-row plans 2–7. Also made the ledger convention explicit: a
refactor-only guard row lives in the report and `measurements/`, not in the
ledger.

### D4 — Low (fixed): prover and binary module docs described the pre-plan-7 tree

- `crates/atomic470mi/src/lib.rs`: “the independent checker” is not in this
  crate; the checker is `atomic470mi-check`.
- `src/main.rs`: the search commands are not “stubs or reference-side only”;
  `prove` is the product command and only `bench` is reference-side.

Both doc comments now state the as-built tree. No code changed.

### D5 — Info (fixed): the closure status was stale

`plans/README.md` and `foundation/initiative.md` still said “F7 next” / “in
progress”. The closure updates both to closed, with `report8.md` as the
closing report and the carried findings named.

### Passes

- **P1 one home per fact:** the goal and its metric are in `product.md`;
  decisions in `decisions.md`; layer rules in `architecture.md`; process in
  `workflow.md`; traps in `gotchas.md`; measurements in `bench.md`; status
  only in `plans/README.md` and initiative files. No standing document repeats
  the goal factor.
- **P2 superseded decisions:** `PD1`, `PD5` and `PD11` name what they
  supersede; no old decision was silently rewritten.
- **P3 entry point:** `AGENTS.md` links every standing document, both
  workspace crates and the commands; its layout matches plan 7.
- **P4 reports:** every plan has a report; each report states its goal,
  verdict, gates, problems and open parts. No report exceeded 12 KiB.

## Verdict

After the four documentation fixes the documentation passes: budgets, links,
status, history and the as-built claims agree. No open documentation finding
remains from `foundation`.
