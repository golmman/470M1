# Audit 16 — `proofdb` documentation

**Date:** 2026-12-16. **Type:** documentation. **Scope:** `AGENTS.md`,
`docs/*.md`, the dashboard, `proofdb` plans 1–7, reports 1–7 and
measurement READMEs, `speed` plan 8, and the touched proofdb/speed
measurement links. **Session:** audit inside plan 8's closure. Fixes marked
"fixed" are documentation only and land in this closure.

## Method

A relative-link and anchor checker over 500 Markdown files (all except
`docs/notes/`); byte counts against `workflow.md`'s budgets; `rg` for stale
proofdb status and duplicated figures; the dashboard compared line by line
with the scoreboard; the glossary against owner-facing words in reports
1–7 and the dashboard; audit 13's carried findings followed up.

## Census

| Budget | Result |
| --- | --- |
| `AGENTS.md` (8 KiB) | 5,226 B |
| standing `docs/` (8 KB) | `architecture` 8,187, `workflow` 8,190, `proof-format` 8,189, `guidelines` 5,797, `product` 5,568; **`decisions` 28,276; `bench` 34,144 without the ledger; `gotchas` 9,330** |
| dashboard | 6,481 B before this closure |
| `planN.md`, `auditN.md` (8 KB) | proofdb plans 1–7 8,058–8,192; audits 15–17 under |
| `reportN.md` (12 KB) | proofdb reports 1–7 8,632–9,949; report 8 under |
| `initiative.md` | `proofdb` 9,169 B before the closing row |
| links | **4 dead** before this closure: 3 relative links, 1 anchor |

## Findings

### D1 — Medium (carried from audits 6/10/13): standing documents over budget

`decisions.md` is 28,276 B (28.3 KB at audit 13), `bench.md` is 34,144 B
without its ledger (32.2 KB at audit 13), and `gotchas.md` is 9,330 B (8,186
at audit 13; it grew in speed plan 1's profile gotcha). The first two grow
by appending; `gotchas.md` crossed 8 KB in a plan that did not cut it.
**Owner action:** Direction, in a dated documentation session.
Recommendation: make `decisions.md` an append-only log with its index as the
8 KB entry point, put `bench.md`'s per-row footnotes and history under the
ledger exemption, and cut `gotchas.md` back under 8 KB. Not newly broken by
proofdb; this closure adds no row to any of them.

### D2 — Low (fixed): three dead relative links and one dead anchor

- `docs/plans/proofdb/measurements/plan4/README.md` linked `../report4.md`
  (the report is two levels up) — fixed to `../../report4.md`.
- `docs/plans/speed/measurements/plan5/README.md` linked
  `census/census.py`; the script is beside the README — fixed to
  `census.py`.
- `docs/plans/speed/plan8.md` linked `report8.md`, which does not exist
  while the plan is drafted — fixed to plain text with "(when executed)".
- `AGENTS.md` linked `docs/architecture.md#as-built-map-2026-11-29`, while
  the heading was dated 2026-12-16 — fixed by making the heading
  `## As-built map` and linking `#as-built-map` (also removes the dated
  anchor audit 13 D7 named).

**Owner action:** fixed in this closure.

### D3 — Low (fixed): proofdb status was still open

The dashboard goal line and waiting note, the initiative table row, the
`proofdb` initiative header, and `architecture.md`'s growth path all said
B7 closure was next; the `speed` row still said "next `proofdb`". Fixed:
`proofdb` is closed met with the closing report and plan 7's final warm/cold
evidence; the speed row says next openings and names drafted plan 8.
**Owner action:** fixed in this closure.

### D4 — Low (carried): the glossary lacks proofdb and carried rule terms

The glossary has no rows for "proof database", "cold run" or "warm run",
the owner-facing words of this initiative; "keep rule" and "pick rule"
(audit 13 D6) are still absent. Adding them now would grow the already
over-budget `bench.md`. **Owner action:** add them in D1's documentation
cut, not in this closure.

### D5 — Low: `speed` plan 8 is drafted against the pre-closure tree

Plan 8 names HEAD `33bb5bf` and says the profile refresh runs before
`proofdb` closure; the owner chose closure directly. Its dead report link is
fixed (D2), but its HEAD and sequence are stale if it is opened. **Owner
action:** a plan session updates it before execution, or the owner drops
it; no product effect.

### D6 — Info: three standing documents remain at the ceiling

`architecture.md` (8,190 B), `workflow.md` (8,190 B) and `proof-format.md`
(8,189 B) sit within 3 B of 8 KB; `architecture.md` was trimmed by removing
the dated heading and B7-next clause. **Owner action:** D1's documentation
session may give each a cut.

## Checklist

| Question | Answer |
| --- | --- |
| One home per fact (no repeated figures) | pass: scores live in the scoreboard/ledger and the allowed dashboard mirror; proofdb warm/cold numbers live in report 7, its measurement README and the closing report as evidence; no mixed geomean or warm factor |
| Budgets | **D1**: `decisions.md`, `bench.md` (without ledger) and `gotchas.md` over budget, carried/flagged; every proofdb plan, audit, report and touched doc otherwise within its limit |
| Stale status | **D3**, fixed: dashboard, proofdb initiative, architecture, speed row; **D5** names drafted speed plan 8 |
| Dead links | **D2**, fixed: 0 dead links and 0 dead anchors after this closure |
| Superseded decisions marked | pass: `PD27`/`PD28` and the goal rows are dated and unchanged; report 7 and the initiative history supersede report 6's 18/20 root-hit result without rewriting report 6 |
| `AGENTS.md` still an entry point | pass: goal, reading order, commands and layout intact; no figures; anchor fixed |
| Owner summaries follow the template | pass: proofdb reports 1–7 open with the five numbered lines; report 8 does too |
| Dashboard matches the scoreboard | pass: 0.735x ↔ 0.7345, 0.235x ↔ 0.2354, 0.940x ↔ 0.9396; no score changed |
| Glossary covers owner-facing terms | **D4**: proofdb terms and the carried rule names missing; deferred to D1's cut |

## Passes

- **One home per fact.** The proofdb milestone status is in the initiative
  and dashboard; plan 7's cold/warm evidence stays under
  `measurements/plan7/`; report 8 points there instead of copying tables.
- **Owner summaries and questions.** Report 6's only question was Direction;
  no Goal question or goal/ruler change occurred.
- **Links and anchors.** 0 dead links and 0 dead anchors after D2.
- **Warm/cold reporting.** Cold, prefill and warm results stay separate;
  the tool and results have no factor/geomean field, and the closure adds
  no ledger row.

## Verdict

The proofdb documents are current, linked and consistent with the
scoreboard. The structural debt is the standing-document budget (D1), now
including `gotchas.md`, plus the glossary gap (D4); both belong to the
documentation session D1 asks for, not another execution plan.
