# Audit 10 — `solo` documentation

**Date:** 2026-12-09. **Type:** documentation. **Scope:** `AGENTS.md`,
`README.md`, `PROVENANCE.md`, `docs/*.md`, the dashboard, the `solo`
initiative, plans 1–5, reports 1–4 and the measurement READMEs, and
`bench/README.md`. **Session:** audit inside plan 5's closure. The fixes
marked "fixed" are documentation only and were applied in this closure.

## Method

A link checker over every relative Markdown link and anchor (373 files,
not `docs/notes/`). Byte counts against `workflow.md`'s budgets. The
dashboard compared line by line with the scoreboard and the ledger. The
status lines against the 120-character rule. Audit 6's findings followed
up.

## Census

| Budget | Result |
| --- | --- |
| `AGENTS.md` (8 KiB) | 5,226 B |
| standing `docs/` (8 KB) | `workflow` 8,190, `gotchas` 8,190, `proof-format` 8,189, `architecture` 8,186, `guidelines` 5,797, `product` 5,568; **`decisions` 25,853; `bench` 31.1 KB without the ledger** (28.7 at audit 6) |
| dashboard | 8,293 B before this closure, **3,908** after (D2) |
| `planN.md` (8 KB) | plans 1–5: 8,104 / 7,712 / 8,053 / 7,571 / 8,192 |
| `reportN.md` (12 KB) | reports 1–4: 8,329 / 6,759 / 7,520 / 7,006 |
| `initiative.md` | 7,589 B after the closing row (audit 6 D6: no budget named) |
| links | 0 dead links, 0 dead anchors |

## Findings

### D1 — Medium (carried from audit 6 D1): two standing documents far over budget

`decisions.md` is 25.9 KB (24.2 at audit 6) and `bench.md` is 31.1 KB
outside its ledger (28.7). Audit 6 asked for a Direction decision in "the
next documentation session". None was held: `solo` ran five execution
plans and no documentation session, and the finding carried unchanged.
Both files still grow by appending: a decision per initiative, plus a
scoreboard preamble, a footnote and a history entry per row. **Owner
action:** Direction, in a documentation session, now the second follow-up
option. Recommendation: name `decisions.md` an append-only log with its
index table as the 8 KB entry point, and move `bench.md`'s per-row
footnotes and history under the ledger exemption. That leaves the
glossary, scoreboard, metric and rules within budget.

### D2 — Low (fixed): the dashboard's answered-question tail

"Waiting for you" held 22 entries, 5.0 KB of an 8.3 KB page. One question
(14) was open; the rest were answers with a home elsewhere (reports,
history, `PD19`–`PD26`). Now it lists the open question (15) and one line
pointing to those homes.

### D3 — Low (fixed): `solo`'s status line

The initiative's status had grown to a 443-character list of every plan's
outcome, which repeated the history table. It is now one closing line
that points to the history.

### D4 — Info: four standing documents sit at the ceiling

`workflow`, `gotchas`, `proof-format` and `architecture` are within 6 B of
8 KB, so each new entry forces a cut elsewhere. This closure added none
(the `18985` tail is `PD24`'s, already recorded). **Owner action:** none;
D1's documentation session may give each a cut.

### D5 — Info: a dated heading

`architecture.md`'s "As-built map (2026-11-29)" has been updated by later
plans, so its date is stale. `AGENTS.md` links its anchor. Renaming the
heading means changing the link in the same edit. **Owner action:** D1's
documentation session.

## Passes

- **Dashboard matches the scoreboard.** One thread 0.986x ↔ 0.9860, goal
  0.245x ↔ 0.2448, guard 0.9439, each from the solo plan 5 ledger rows.
  The milestone line names plan 4's 0.9791 as the row it rests on.
- **One home per fact.** The milestone's status is only on the dashboard
  (`product.md` keeps the definition); the numbers are only on the
  scoreboard, the dashboard and the plan's own report and measurements.
- **Summaries.** Reports 1–4 open with the five-line owner summary;
  questions carry Goal or Direction.
- **Measurements.** Plans 1–5 each have a README naming the host, pins,
  binary digest and command script.
- **Glossary.** The owner-facing terms of this closure (score, short and
  long positions, time per node, threads, large memory pages, stall) are
  in it.

## Verdict

The `solo` documents are current and linked. The structural debt is the
same as at audit 6, two over-budget standing documents (D1). It needs a
rule change and a documentation session, and neither has been scheduled.
