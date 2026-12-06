# Workflow

How work moves from the owner's intent to merged code. Goals may change; every
change is written down where it belongs.

```
product.md goal ── milestones ── initiatives ── plans ── reports
                                     │
                                  audits (code/architecture, docs, workflow)
```

## Where each fact lives

| Fact | One home |
| --- | --- |
| purpose, goal, milestones, requirements, goal changes | [`product.md`](product.md) |
| product-wide decisions | [`decisions.md`](decisions.md) |
| structure and seams | [`architecture.md`](architecture.md) |
| code rules | [`guidelines.md`](guidelines.md) |
| correctness traps | [`gotchas.md`](gotchas.md) |
| measurement rules and results | [`bench.md`](bench.md) |
| the owner's dashboard: headline number, open owner questions, initiative status (one line each), milestone map | [`plans/README.md`](plans/README.md) |
| decision levels, owner summary, readback, kickoff prompts | [Owner interface](#owner-interface) |
| plain-word meaning of every owner-facing term | [`bench.md` glossary](bench.md#glossary) |
| an initiative's goal, items, decisions, status | `plans/<initiative>/initiative.md` (+ `decisions.md`) |
| what a plan intended / what happened | `planN.md` / `reportN.md` |
| owner's unfiltered notes | `notes/` (not normative) |

Other documents link to the home instead of repeating it. `README.md` and
`AGENTS.md` carry no figures.

## Initiatives

- **Open** with `initiative.md`: the milestone it serves, one goal, a done
  definition with measurable gates, non-goals, items, risks. Add a status
  line to `plans/README.md`.
- **Items** are stable semantic ids (`F1`, `G2`, ...); plans are numbered
  sequentially and independently; a plan header names its item.
- **Close** when the done definition is met or the owner stops it: a closing
  report, the three audits, the status line, and a goal-change row if the
  product goal moved.

## Sessions

| Session | Does | Writes |
| --- | --- | --- |
| plan | reads the initiative and the latest report; read-only probes only | `planN.md` (one sitting) |
| execution | implements the plan, runs its gates | code, tests, `reportN.md` |
| audit | runs one checklist below; implements nothing | `docs/audits/auditN.md` |
| documentation / ideation | aligns docs or explores options; no code | the touched docs |

**Numbering.** Plans and reports are paired: plan `N`'s execution writes
`reportN.md` and its evidence goes in `measurements/planN/`. A session with
no plan of its own takes a letter on the plan it follows — report17a, not
report18 — so the pairing never drifts and `planN`'s report is always
`reportN`.

**A plan states:** item and goal; the expected outcome (a gain with an
estimate, or "likely negative"), so a result surprises nobody; scope and
non-goals; the steps; the gates (correctness first, then tests, then
measurements) with pre-registered pass/fail rules; the report as its last
task.

**A report states:** first the [owner summary](#owner-interface); then the
plan's goal and whether it was met; elapsed time; results with evidence
paths; scope changes; problems; open parts; missing tests; next steps.

**Refactor gates (`PD14`).** A change that must keep counters and `.pvr`
bytes gates on `instructions:u`, counters and proof bytes; its guard wall is
a diagnostic. A change that can move the tree or per-node cost keeps the wall
gate.

## Owner interface

`PD18`. The owner's attention is the scarcest input. Owner-facing text (the
summary, the dashboard, owner questions) passes the slop test in
[`guidelines.md`](guidelines.md#prose).

**Decision levels.** Every owner question and every decision entry carries
one.

| Level | Covers | Decides |
| --- | --- | --- |
| Goal | what winning means: goal, milestones, the ruler (reference, sets, cap, threads), scope, correctness | owner |
| Direction | what comes next: initiatives, levers, priorities, process | owner, on an AI recommendation |
| Detail | how: code, names, tools, file layout, plan steps | AI; recorded, the owner may veto |

At most three owner questions per session, Goal first. Each is answerable
by yes/no or a choice, carries a recommendation, and says what happens if
the owner says nothing.

**Owner summary.** Every report and every session close opens with five
numbered lines, in plain words, without item ids or hashes:

1. **Did it work?** Yes, no or partly, and why in one clause.
2. **Where are we?** The headline number, its previous value, the target.
3. **Surprise.** What we did not expect, or "none".
4. **Needed from you.** The questions with level and recommendation, or
   "nothing".
5. **Next.** What happens if the owner says nothing.

**Headline number.** The dashboard shows one: the score of the next
milestone, the goal score beside it. A ruler change (reference, set, cap,
threads rule) is a Goal decision, never a side effect (a new host is
pre-authorised, `PD19`); the next summary
says "re-baselined: X -> Y because Z".

**Goal readback.** A plan session opens with one sentence to the owner: the
goal, the headline number, how this plan should move it. The owner confirms
or corrects before the plan is written.

**Goal changes** wait for an initiative boundary. Mid-initiative the AI
pushes back; the owner may override explicitly.

**Kickoff prompts** carry intent only: session type, initiative, item, a
one-sentence goal. The details are in the docs; a prompt carries no digests,
figures or file lists, so AI detail does not return as owner intent.

## Audits

Audits replace kill reviews (`PD7`). Each produces findings with a severity
and an owner action: fix in the next plan, new backlog item, or decision.

**Triggers:** every initiative closure (all three); a report that finds a
guideline breach (code); the owner, at any time.

| Audit | Checklist |
| --- | --- |
| code / architecture | layer and crate dependencies follow `architecture.md`; file sizes; `pub` surface; `unwrap`/`expect`/`panic!` count; `String` errors; duplicated logic; seams have contract tests; `unsafe` sites justified; dependency licences, ages and pins |
| documentation | one home per fact (no repeated figures); budgets; stale status; dead links; superseded decisions marked; `AGENTS.md` still an entry point; owner summaries follow the template; dashboard matches the scoreboard; glossary covers owner-facing terms |
| workflow | did plans fit one sitting; did gates catch real defects; what cost the most time; which rule was ignored or useless; were owner questions Goal or Direction; did the goal move mid-initiative; propose at most one process change |

## Change control

- Goal or milestone change: a dated row in `product.md`, at an initiative
  boundary unless the owner overrides.
- Ruler change: a Goal decision; the next owner summary re-baselines.
- Decision: a new dated entry (`docs/decisions.md` or the initiative's); never
  edit an old one silently.
- Scope change during execution: in the report, then in `initiative.md`.

## Measurements

Rules are in [`bench.md`](bench.md): one process at a time, same-session
ratios. Commit drivers, parsed results, `env.json` and READMEs under
`plans/<initiative>/measurements/planN/`; never raw transcripts, oracle
artifacts or `__pycache__`.

## Upstream `atomic-movegen`

We own it. A needed rules-layer change is a numbered `wishlistN.md` request;
a release is integrated only by an owner-triggered plan and report that
update the pin and `PROVENANCE.md` (`M7`). No private fork or path
dependency.

## Budgets

| Document | Limit |
| --- | --- |
| `AGENTS.md` | 8 KiB |
| standing docs in `docs/` (not `bench.md`'s ledger) | 8 KB each |
| `planN.md`, `auditN.md` | 8 KB |
| `reportN.md` | 12 KB |
| owner summary | five lines |
| status entries | one line, at most ~120 characters |

A budget is a ceiling, not a target: write the shortest text that does the
job. If docs outgrow the code, cut docs, not tests.

## Closing a session

End with `SESSION COMPLETE` and the owner summary, then the deliverables
and follow-up options; option 1 is a copy-pasteable, intent-only kickoff
prompt. Agents use read-only `git`; the owner commits (`PD8`).
