# Plan 8 — B7: closing `proofdb`

**Item:** B7 ([initiative](initiative.md)); report 7 next step 1
([report7](report7.md)). **Session:** plan and execution, 2026-12-16,
HEAD `be41c51`. **Status:** executed 2026-12-16; `proofdb` closed met
([report8](report8.md)). **Report:** `report8.md`; closure evidence in
`measurements/plan8/`.

## Goal

Close `proofdb` per its done definition: run the code/architecture,
documentation and workflow audits; write the closing report; update the
status, dashboard, architecture and warm/cold evidence references. No
product, format, checker, rules, search, default, ruler, score or ledger
change.

**Readback.** Goal: the fastest win prover, twice provari at its best.
Headline **0.7345x** provari's time on one thread (host `0aa5dec9aa8f`),
goal **0.2354x** all cores, guard **0.9396x**. This plan moves no number
and books no row.

**Expected.** No headline or product change; the closure confirms the
already-measured evidence. Plan 7's B6 re-read is the final warm/cold
evidence: cold 20/20 at both configurations, root-hit 20/20 at both,
held-out 5/5 at both, all proofs accepted by both checkers, no factor.

## Probes (read-only, 2026-12-16)

| Fact | Value |
| --- | --- |
| Product tree | HEAD `be41c51` (plan 7); only the owner's `docs/notes/notes1.md` edit is uncommitted |
| Evidence | plan 7: cold 20/20 both, prefill 3,110,837 live / 752,041 dead dropped / 62,216,788 B, root-hit 20/20 both, held-out 5/5 both, 90 `.pvr` |
| Prior audits | audits 12–14 (`tune`); carried docs debt D2 and glossary D6 |
| Open items | B7 only; speed plan 8 drafted but not executed |

## Scope

- **Audits.** Audit 15 code/architecture, audit 16 documentation, audit 17
  workflow; findings have severity and owner action; at most one process
  change.
- **Docs-only fixes.** Dead links and the stale architecture anchor; stale
  proofdb status on the dashboard, initiative, architecture and speed row;
  the closure history row. Over-budget standing documents and glossary rows
  are findings, not cuts here.
- **Evidence.** Closure preflight (tests, both checkers on all 90 plan 7
  evidence proofs, link/budget checks) recorded under
  `measurements/plan8/`; the warm/cold evidence itself stays in
  `measurements/plan7/` and is linked from report 8, initiative and
  dashboard. No new timing reading, factor or geomean.
- **Non-goals.** Splitting code files, refactoring tools or batching,
  refreshing the committed profile, opening the openings initiative,
  editing `docs/notes/`.

## Steps

1. Preflight: `make test-full`, `make doc`, host probe, product-tree check.
2. Recheck all 90 plan 7 evidence `.pvr` files with `470MI check` and
   `provari check`; confirm plan 7 cold/prefill/warm counts and no factor.
3. Run the three audits from the diff and docs census.
4. Apply docs-only fixes (links, anchor, statuses, history, report 8,
   closure evidence).
5. Re-run `make test` and the link/budget check; confirm gates.

## Gates (pre-registered)

1. **Correctness.** `make test-full` green; 90/90 plan 7 evidence proofs
   accepted by both checkers; no product code or `Cargo.lock` change.
2. **Audits.** Three files, every checklist row answered, every finding
   with severity and owner action, at most one process change.
3. **Budgets and links.** Every touched document within its limit; 0 dead
   links and 0 dead anchors; over-budget standing docs named as carried.
4. **Consistency.** Dashboard matches the scoreboard; no document says
   `proofdb` is open or B7 next; warm/cold evidence points to plan 7; no
   mixed factor, geomean or ledger row.
5. **Done definition.** Report 8 states all seven done-definition items with
   evidence and closes `proofdb` met.
