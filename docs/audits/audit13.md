# Audit 13 — `tune` documentation

**Date:** 2026-12-10. **Type:** documentation. **Scope:** `AGENTS.md`,
`README.md`, `docs/*.md`, the dashboard, the `tune` and `speed`
initiatives, plans 1–3, reports 1–2, `bench/README.md`, and the plan 2
measurement README. **Session:** audit inside plan 3's closure. Fixes
marked "fixed" are documentation only and land in this closure.

## Method

A link checker over every relative Markdown link and anchor (428 files
at the check, before the closure's own files; not `docs/notes/`); byte
counts against `workflow.md`'s budgets; `rg` for
the tracked numbers (0.738, 0.1908, 0.8452, 0.9205, 1.1506), for stale
status ("T4 next", "open", the answered-question tail) and for superseded
text; the dashboard compared line by line with the scoreboard and the
ledger; the glossary against the owner-facing words in the dashboard and
reports 1–2; audit 6/10's carried findings followed up.

## Census

| Budget | Result |
| --- | --- |
| `AGENTS.md` (8 KiB) | 5,226 B |
| standing `docs/` (8 KB) | `architecture` 8,191, `workflow` 8,190, `proof-format` 8,189, `gotchas` 8,186 (each within 6 B of the limit); `guidelines` 5,797, `product` 5,568; **`decisions` 28,276; `bench` 32,213 without the ledger** |
| dashboard | 4,655 B |
| `planN.md`, `auditN.md` (8 KB) | `tune` plans 7,034 / 7,450 / 8,114; audits 12–14 under |
| `reportN.md` (12 KB) | `tune` reports 6,540 / 7,890; report 3 under |
| `initiative.md` | `tune` 5,390 B |
| links | 0 dead links, 0 dead anchors |

## Findings

### D1 — Medium (fixed): the golden's description named the failed value

`bench/README.md` said `tree-v2.json` was written on `ef` "EF_B 16". The
artifact says `source: identity.py --write on 225d68bca22c` and
`binary_sha256: 225d68bc…`, which is `ef`, the **8** build; 16's golden is
`plans/tune/measurements/plan2/identity-16/tree-v2-16.json`. The file is
right; its description was wrong, so a reader would think the pin records
the rejected tree. Fixed: the row now says EF_B 8 and names where the 16
golden stays. **Owner action:** fixed in this closure (documentation only).

### D2 — Medium (carried from audit 6/10 D1): two standing documents far over budget

`decisions.md` is 28.3 KB (25.9 at audit 10) and `bench.md` is 32.2 KB
outside its exempt ledger (31.1). Both grow by appending: a decision per
initiative, and a scoreboard preamble, a footnote and a history entry per
row. **Owner action:** Direction, in a dated documentation session.
Recommendation unchanged: make `decisions.md` an append-only log with its
index as the 8 KB entry point, and put `bench.md`'s per-row footnotes and
history under the ledger exemption. Not newly broken here; this closure
added no row to either.

### D3 — Low (fixed): the dashboard still said `tune` was open

The goal line said "Next: close `tune` (T4)"; the initiative row said
"open … T4 closure planned"; and "Waiting for you" listed the answered
questions 15–17, the tail audit 10 D2 had already cut once. Fixed: the
goal line now names `speed` plan 2 then `proof-db`; the row says closed
and points to report 3; the tail is one paragraph pointing to the homes.
The guard's 0.9205 was on the scoreboard but not the dashboard, so the
dashboard now has a guard row (0.92x, before 0.80x, target 1.05x).
**Owner action:** fixed in this closure.

### D4 — Low (fixed): the `tune` initiative header said open

It read "open; … T4 planned". Fixed: "closed 2026-12-10 **met**", with a
history row for report 3. **Owner action:** fixed in this closure.

### D5 — Low (fixed): `speed`'s status named a past ordering

It said "plan 2 next after `tune` plan 1", which `tune` plan 1 has
passed. Fixed: "after the `tune` closure". **Owner action:** fixed in
this closure.

### D6 — Low: the glossary lacks the rules' names

The dashboard and report 2's owner summary use "keep rule" (and the plans
use "pick rule"), but the glossary has neither. **Owner action:** D2's
documentation session; adding a row now would grow an already
over-budget `bench.md`. Recommendation: add "keep rule" and "pick rule"
in the same cut that brings `bench.md` back under budget.

### D7 — Info (carried from audit 10 D4/D5): four docs at the ceiling and a dated heading

`architecture`, `workflow`, `proof-format` and `gotchas` sit within 6 B of
8 KB, so each new entry forces a cut. `architecture.md`'s "As-built map
(2026-11-29)" has been updated by later plans, so its date is stale.
**Owner action:** D2's documentation session.

### D8 — Info (fixed): `notes/ideas.md` §5b was superseded but not marked

`PD27` superseded the section's verdict, yet it still read as an open
recommendation. Fixed in the same edit that adds the three backlog rows
(design 4): the heading says superseded by `PD27`, and the new table is
the home for the remaining `tune` levers. **Owner action:** fixed in
this closure.

## Checklist

| Question | Answer |
| --- | --- |
| One home per fact (no repeated figures) | pass: the five numbers are in the scoreboard, the ledger and the allowed dashboard mirror, plus report 2 as evidence; 1.1506 only in report 2 |
| Budgets | **D2**: `decisions.md` 28.3 KB and `bench.md` 32.2 KB without the ledger are carried over; every other touched document is within its limit (D7 names four at the ceiling) |
| Stale status | **D3–D5**, fixed: dashboard, `tune` header, `speed` status |
| Dead links | pass: 0 dead links and 0 dead anchors |
| Superseded decisions marked | **D8**, fixed for `notes/ideas.md` §5b; `PD27`/`PD28` are dated and unchanged |
| `AGENTS.md` still an entry point | pass: goal, reading order and commands intact; no figures |
| Owner summaries follow the template | pass: reports 1–2 and report 3 have the five numbered lines |
| Dashboard matches the scoreboard | pass: 0.738x/0.7380, 0.191x/0.1908, 0.92x/0.9205, coverage 20/20, 24/24, 3/3 |
| Glossary covers owner-facing terms | **D6**: search constants and seed are there; "keep rule" and "pick rule" are missing |
| Audit 6/10 D1 carried | **D2**: unchanged and named, not newly broken |

## Passes

- **One home per fact.** 0.738/0.7380 and 0.1908 live in the scoreboard,
  the ledger and the dashboard (the allowed mirror); 0.8452 in the
  scoreboard footnote and report 2; 0.9205 in the scoreboard, ledger,
  footnote, dashboard and report 2; 1.1506 (the hand pair) only in report
  2. No figure is repeated where it has no work to do.
- **Dashboard matches the scoreboard.** 0.738x ↔ 0.7380, 0.191x ↔
  0.1908, 0.92x ↔ 0.9205; coverage 20/20, 24/24, 3/3 as booked; the three
  tune plan2 ledger rows are present (lines 504–506).
- **Links.** 0 dead links and 0 dead anchors in 428 Markdown files.
- **Summaries.** Reports 1–2 open with the five-line owner summary; the
  questions are labelled Direction.
- **`AGENTS.md`** still names the goal, the reading order and the
  commands; no figure lives there.
- **Glossary coverage.** The terms this initiative added (search
  constants, seed) are in it; only D6's rule names are missing.

## Verdict

The `tune` documents are current, linked and consistent with the
scoreboard. The structural debt is the same two over-budget standing
documents as at audits 6 and 10 (D2), plus the glossary gap (D6); both
need the documentation session D2 asks for, not another execution plan.
