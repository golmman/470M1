# Audit 4 — `foundation` workflow

**Date:** 2026-11-29. **Type:** workflow. **Scope:** `plans/README.md`, the
seven `foundation` plans and reports, and audit1. **Session:** audit;
implements nothing. At most one process change is proposed.

## Method

Read every plan and report against the `workflow.md` checklist: plan shape,
pre-registered gates, defects the gates caught, effort, and rules that were
ignored or useless. Plan estimates were compared with what the reports say;
file mtimes are checkout artefacts and were not used as elapsed time.

## Findings

### W1 — Low: “fit one sitting” is not auditable

The plans estimate 2.5–4 h, but no report records an actual start/end or
elapsed time. Dates show plan 4 slipped from 2026-11-28 to 2026-11-29, and
plans 5–7 all closed on 2026-11-29; that does not show how long each sitting
took. **Owner action:** future reports state actual elapsed time (or at least
“within one sitting: yes/no”). No plan is retroactively re-timed.

### W2 — Medium: the wall guard gate has low signal for counter-identical refactors

Plans 2, 4 and 7 missed the wall gate on the first row and used the allowed
same-session rerun; plan 5 kept three wall rows as diagnostics. Each miss was
driven by the ~0.1 s cell, whose spread reached 16–21%, and every decisive
rerun passed. No rerun exposed a code defect; the defects that *were* caught
came from `make test` (a stale formatter run and a needless borrow in plan 7,
message drift in plan 3) and from the `instructions:u` gate (the table fill
in plan 4 and the guide step in plan 5). The repeated per-step instrument —
three 10 s cells, both checkers and one cachegrind reading at each of 6–7
steps — was, by count, the largest repeated activity in the initiative.

**Proposed process change (one):** for a refactor that must leave counters
and `.pvr` bytes identical, gate on `instructions:u` + counters + proof bytes;
report the guard wall as a diagnostic, not as a pass/fail gate. Keep the wall
gate for any change that can move the tree or per-node cost. This removes the
rerun lottery without weakening correctness or the product metric.

### W3 — Low: the ledger's “one row per executed plan” contradicted plans 2–7

`bench.md` says one row per executed plan, but plans 2–4 explicitly record
“no ledger row”, and plans 5–7 follow the same practice. The reports are
honest; the convention was ambiguous. Documentation audit D3 adds the explicit
exception (refactor-only guard rows stay in the report/measurements) and the
missing foundation history. **Owner action:** none beyond D3; a future bench
version should keep this wording.

### Passes

- **P1 plan shape:** every plan names its item, scope, steps, pre-registered
  gates and non-goals; regroupings (F2, F5) are recorded in `initiative.md`.
- **P2 gates caught real defects:** `make test`/`make test-full` caught the
  mechanical and message defects before timing; `Ir` caught the only two
  measured hot-path costs; the veto and counter fixtures held throughout.
- **P3 reports:** each report states the goal, verdict, evidence paths,
  problems, open parts and next step; no gate was relaxed, and every missed
  wall row is kept beside its decisive rerun.
- **P4 audits:** audit1 (visibility) was specific and its owner action was
  implemented in plan 5; this closure adds the three required audits.
- **P5 rules:** no rule was ignored. The copy boundary, licence gate,
  determinism rule and “correctness before number” held in every plan.

## Verdict

The planning cycle worked: gates caught real defects, reports recorded their
misses, and no gate was bent. The one process cost worth changing is the wall
guard gate on refactors (W2). The only missing evidence is actual elapsed
time (W1); the ledger wording (W3) is a documentation issue, now closed.
