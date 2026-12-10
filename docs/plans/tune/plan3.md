# Plan 3 — T4: closing `tune`

**Item:** T4 ([initiative](initiative.md)), report 2 next step 1
([report2](report2.md)). **Session:** plan 2026-12-10, HEAD `76c41b3`.
**Status:** executed 2026-12-10; `tune` closed met ([report3](report3.md)). **Report:** `report3.md`; new evidence in `measurements/plan3/` (build and tests only, no readings).

## Goal

Close `tune` per its done definition: the closing report, the three
audits, the status line, the ledger rows (booked by plan 2), and the
backlog. No product, tool, set or ruler change, and no new measurement.

**Readback.** Goal: the fastest win prover, twice as fast as provari at
its best — goal score **0.191x**, target `<= 0.5`: met. Headline:
single-thread **0.738x**, target below 1.0: met. This plan moves no number.
It turns the initiative's two plans into its closing record and decides
what stays open.

**Owner answers.** Question 17 (Direction): answered, re-read with 8
([report2](report2.md)). No new question: the order after closure is
already set (`PD28`): `speed` plan 2, then `proof-db`.

## Expected

- Done definition items 1 and 2 restated with evidence, item 3 closed:
  `tune` closes **met**, on the second value tried.
- The audits find documentation and process problems, not product
  defects. Foreseen: `decisions.md` 28.3 KB against its 8 KB budget
  (carried from audit 6/10 D1); four standing docs within 10 bytes of
  the limit (`architecture` 8,191, `workflow` 8,190, `proof-format`
  8,189, `gotchas` 8,186); plan 2's pick blind spot unrecorded as
  process; the hand path's untuned `EF_B` (guard 0.80 → 0.92).
- No number moves: no new ledger row.

## Probes (read-only, 2026-12-10)

| Fact | Value |
| --- | --- |
| Host | `340fc781148c`, 8 CPUs — not plan 2's host; nothing is timed here, so no re-read (`PD19`) |
| Adopted build | `225d68bc…`, plan 2's `make release` = `ef` |
| Code since the adopted build | plan 2's landing only (`dfpn/numbers.rs`, its test, `tests/logging.rs`, bench `sweep*.py`, `test_tools.py`, `runs.py`, `tree-v2.json`, `pgo/aarch64.*`); no product code after it |
| Booked records | `bench.md` ledger 504–506, scoreboard 84–88; dashboard 0.738 / 0.1908 / 0.9205 |
| Decisions | `PD27`, `PD28`; no open question |
| Docs | sizes above; `tune/` 4.9–7.9 KB per file; measurement dirs 3.3 + 4.3 MB |

## Design (Detail, recorded)

1. **No code.** The closer rebuilds `make release` only to confirm the
   digest is `225d68bc…` (profile digest `146acf88…` beside it). A
   mismatch is a finding, not a reason to rebuild until it matches.
2. **Audits 12–14**, each with its `workflow.md` checklist, findings with
   a severity and an owner action (fix in the next plan, backlog item or
   decision); at most one process change, in 14.
   - **12, code / architecture:** the `EF_B` change at `numbers.rs`
     (`scale`'s three steps, the model vs hand split), the new unit test
     and what it pins (no test pins the value), the re-pinned counters
     and `tree-v2` as the real pin, the `logging.rs` edit, the tool rule
     (`PD22`: `sweep.py` serves two plans now; `sweep_score.py` is new),
     the profile rebuild, file sizes, panics, licences.
   - **13, documentation:** one home per fact for 0.738 / 0.1908 /
     0.8452 / 0.9205 / 0.1506 (the dashboard–scoreboard mirror is the
     one the rules allow); the budgets above; stale status ("T4 next",
     the "Waiting for you" tail); dead links; the glossary's coverage of
     the owner-facing terms this initiative added; audit 10 D1 carried.
   - **14, workflow:** plans 1–2 and questions 16–17. Did the probe's
     pre-registered rule earn its place (one true positive in 20 arms)?
     Did gate 6 catch the real defect (16's short cells) — yes — and did
     gate 2's score hide it? Cost: one extra reading and one owner
     question, overnight. Gate 6 ran twice, the second time after the
     owner's answer. Candidate process changes (at most one): a pick
     rule must read every band its gate can fail on; or a closure owns
     a dated documentation session for carried budget findings.
3. **Fixes are documentation only**, each citing its finding. Code, tool
   or golden findings become "fix in the next plan" or a backlog item.
4. **Backlog home.** Report 2's two levers and the reformulation go to
   `docs/notes/ideas.md` §5b (`tune`'s surface), as short rows with an
   estimate and an experiment; no new initiative, no owner question.
5. **Status.** History rows in `initiative.md`, its header to closed, the
   dashboard row and one "Where we are" clause. No goal-change row: no
   milestone moved (`beat-provari` was met in `solo`; this initiative
   widened its margin). The milestone map's `proof-db` line already names
   `tune` T2 as done.

## Steps

0. **Preflight (20 min).** `make test-full` (the veto included);
   `make release` and the digest against `225d68bc…`;
   `identity.py --expect bench/golden/tree-v2.json` 48/48 on the rebuilt
   binary (the adoption is live), `--repeat` on the guard cells. Record
   `measurements/plan3/{env.json,build.json,README.md}`.
1. **Audit 12 (45 min).**
2. **Audit 13 (45 min).**
3. **Audit 14 (30 min).**
4. **Fixes and backlog (30 min).** Design 3–4; `ideas.md` rows.
5. **Report and status (45 min).** `report3.md` with the five-line
   summary, done definition 1–3 with evidence, scope changes, problems,
   open parts, missing tests, next steps; then the status edits.

## Gates (pre-registered, in order)

1. **Correctness.** `make test-full` green; `make release` digest
   `225d68bc…`; `tree-v2` 48/48; `--repeat` identical. A mismatch stops
   the plan and goes to the owner — it would mean HEAD is not the
   program the rows were booked on.
2. **Audits.** Three files exist, every checklist row answered, every
   finding has a severity and an owner action, at most one process change
   (audit 14).
3. **Budgets.** Every touched document within its limit; `decisions.md`
   and `bench.md`'s prose are named as carried over budget, not newly
   broken.
4. **Consistency.** Dashboard equals scoreboard (0.7380, 0.1908, 0.9205,
   coverage as booked); the ledger has plan 2's three rows; no document
   says `tune` is open; every relative link in a touched file resolves.
5. **Done definition.** Items 1–3 listed with evidence and state; the
   initiative closes met.

**Stop rule.** Gate 1 fails: no closure, `report3.md` records the
mismatch. An audit finding in correctness or licensing: it goes to the
owner before any closure text lands. Otherwise gates 2–5 are the
checklist, and a miss there is fixed in the session, not deferred.

## Backlog after closure (no question; `PD28`'s order stands)

| Item | Estimated gain | Cheapest decisive experiment |
| --- | --- | --- |
| `EF_B` 10–12 with the short cells inside the pick | long band −15–35% at 8's short cost or better; headline ~0.70 | plan 2's pick, seeds 7–9, arms 8/10/12; score strong, long and short |
| a separate `EF_B` for the hand path | guard back toward 0.80–0.85 | the guard pair, 20 repeats, two values |
| **reformulation:** fit the fresh-vs-explored ratio itself, instead of the uniform (1 + `EF_B`) weight | unknown; `EF_B`'s gain came from this weight, so the ratio is the axis | the sweep with one scratch arm per ratio, seeds 7–9 |

Order: `speed` plan 2 (accumulator tiles; its same-search gate names
`tree-v2`), then `proof-db`.

## Effort, split rule, risks and non-goals

~3 h: preflight 20 min, audits 2 h, fixes and report 1 h. Overrun: steps
1–3 land, `report3.md` may become `report3a.md`.

| Risk | Mitigation |
| --- | --- |
| Audits drift into fixes | docs only; everything else is an owner action |
| The digest differs because the profile retrained | compare the profile digest too; if both moved, HEAD changed: gate 1 |
| `report3.md` exceeds 12 KB | the per-constant table becomes a pointer to report 1 |
| An audit question has no owner answer before the owner commits | ask at most one, Direction, in `report3.md`; default recorded |

Non-goals: any reading, a new value, the hand-path tune, a set or ruler
change, a re-pin, a code or tool fix, reopening T1/T2.
