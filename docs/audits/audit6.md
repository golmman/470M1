# Audit 6 — `parallel` documentation

**Date:** 2026-12-08. **Type:** documentation. **Scope:** `AGENTS.md`,
`README.md`, `PROVENANCE.md`, `docs/*.md`, `docs/plans/README.md`, the
`parallel` initiative, plans, reports and measurement READMEs, and
`bench/README.md`. **Session:** audit inside plan 3's closure; the fixes
marked "fixed" are documentation only and were applied in this closure.

## Method

A link checker over every relative Markdown link and anchor in the scope
(not `docs/notes/`); byte counts against `workflow.md`'s budgets; `rg` for
host-bound phrases ("4 here", "4-core"), the `beat-provari` wording and
stale counts; the dashboard compared line by line with the scoreboard; the
glossary against owner-facing terms in the dashboard and reports 1–3.

## Census

| Budget | Result |
| --- | --- |
| `AGENTS.md` (8 KiB) | 5,226 B |
| standing `docs/` (8 KB) | `architecture` 8,159, `workflow` 8,190, `proof-format` 8,189, `gotchas` 7,386, `guidelines` 5,797, `product` 5,568: at or under; **`decisions` 24,175 (with `PD25`); `bench` 28.7 KB without the ledger** |
| `planN.md`, `auditN.md` (8 KB) | plans 1–3: 7,717 / 8,190 / 7,669; audits 5–7 under |
| `reportN.md` (12 KB) | 6,852 / 6,985 / 9,488 |
| links | 0 dead links, 0 dead anchors |

## Findings

### D1 — Medium: `decisions.md` and `bench.md` are far over the standing budget

`decisions.md` is 24 KB (21.6 KB at the opening) and `bench.md` is 28.7 KB
outside its exempt ledger. Both grow by appending: decisions are never
edited, and the scoreboard, protocol and footnotes accrete per plan. The
budget is not enforced on either, so it says something the tree does not
do. **Owner action:** decision (Direction) in the next documentation
session: either exempt `decisions.md` as an append-only log, like the
ledger, and move `bench.md`'s footnotes under the ledger exemption, or
split both. Not fixed here; it changes a budget rule.

### D2 — Low (fixed): `beat-provari` said "default settings" without `--threads 1`

`product.md` predated `PD24`. The milestone and the scores row now say the
single-thread score runs the defaults with `--threads 1`, with a dated
wording row in Goal changes. The goal did not move.

### D3 — Low (fixed): host-bound phrases

The scoreboard's "all cores (4 here)" and the dashboard's "4 here" were
true only on the 4-core VM. Both now name 8 and this host, through plan
3's rows; the 4-core values stay in the ledger and history.

### D4 — Low (fixed): the architecture map had drifted

The `app/` row omitted `data` and `digest`, and the map still said eleven
panic-like sites; there are 18, all `expect("invariant: …")`, in the same
files as at `parallel`'s opening (the drift dates from `guided`). Both
corrected.

### D5 — Low (fixed): two owner-facing terms were missing from the glossary

"stall" (used in every `parallel` summary) and `m8t` (plan 3). Added to
the `bench.md` glossary.

### D6 — Info: `initiative.md` is 8.2 KB

No budget names initiative files; the history row added at closure makes
it longer. **Owner action:** none; the documentation session in D1 may
give it the plan budget.

## Passes

- **One home per fact.** The headline numbers appear only on the
  scoreboard and the dashboard, which match after this closure; reports
  carry their own readings.
- **Superseded decisions.** `initiative.md`'s "Plan 2 inputs" is marked
  superseded with its date; `PD24` names what it narrows; `PD25` records
  question 2's default.
- **Entry point.** `AGENTS.md` links every standing document and the
  commands; its layout still matches the tree.
- **Summaries.** Reports 1–3 open with the five-line owner summary;
  question labels are Goal or Direction.
- **Measurements.** Every plan has a measurement README naming the host,
  the pins, the binary digest and the command script.

## Verdict

The `parallel` documents are current and linked. One structural issue
remains: two standing documents outgrew their budget by design (D1); it
needs a rule change, not an edit.
