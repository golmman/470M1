# Plan 5 — S5: closing `solo`

**Item:** S5 (closure), report 4 next step 1 ([report4](report4.md); [initiative](initiative.md)).
**Session:** plan 2026-12-09, HEAD `c6935a0`. **Status:** executed ([report5](report5.md)).
**Report:** `report5.md`; evidence in `measurements/plan5/`.

## Goal

Close `solo`. Done items 1–3 were read in plan 4 on the adopted program.
This plan reads items 4 and 5 on that program, re-reads item 1 once to
confirm the margin, runs the three audits and writes the closing report.

**Readback.** Goal: single-thread score below 1.0 with defaults and
`--threads 1` (`beat-provari`), with the goal score kept at 0.5 or less.
Headline: 0.979x provari's time (8-core VM), target below 1.0. This plan
changes no product code. The headline should stay about 0.98, and the
milestone is declared met.

**Owner answers.** Question 13 (Direction): yes, by the kickoff ("the
goals are achieved"). `solo` closes at 0.979x.

**Question 14 (Goal, open).** If the confirming re-read reads 1.0 or
more, does `beat-provari` still count on plan 4's row? Recommendation: no.
Part B then waits, and the report shows both readings. If you say
nothing: no.

**Expected.**
- One thread re-read: **~0.98** (0.97–0.99). The long band reproduced
  within 0.3% across sessions (1.1396 → 1.1369), and the short band's A/A
  noise is ~1.4% over 7 of 20 cells: 1.0 or more is ~3% likely.
- Goal score with defaults: **~0.23** (0.20–0.27), from 0.2447. Start-up
  falls ~7 ms per run, and cells past 0.1 s pay the ~4 ms copy.
- `tree-v1` 48/48, unchanged: the digest is plan 3's `mixed`, which passed.

## Probes (read-only, 2026-12-09)

| Fact | Value |
| --- | --- |
| Host | `0a94a44e9403`, as plans 1–4: 8 CPUs, THP `madvise`, 15 GB |
| Program | HEAD `c6935a0` = plan 4's landing; `/tmp/470M1-bins/final` is `a7844942…`, built from the worktree at `bc17c48` |
| Oracle | `/tmp/470M1-oracle` → `/var/tmp`, provari 0.5.0 `b87d179`, 3-4-5 tablebases present |
| Code since `5b1fb53` | 19 files, no `Cargo` change; `model_guide.rs` 18.3 KB, `nnue/format.rs` 15.2 KB; one new `unsafe` (`format.rs:130`, with `SAFETY`) |

## Design (Detail, recorded)

1. **No product code change.** One binary, `close`, built by
   `build_bin.sh close HEAD`. It must equal `a7844942…`. Findings that
   need code become backlog items, as in `parallel` plan 3. That includes
   report 4's noise-flag tool change.
2. **Readings script.** `measurements/plan5/readings.sh` copies plan 4's
   `env` and `rows` steps and parallel plan 3's `r1`, `r3`, `r5` (the
   `m8t` arm only) and `r6` (no `18985` arm), with the same tools and
   pins. No new tool.
3. **The confirming re-read is a reading, not a gate.** The milestone
   rests on plan 4's booked row, the pre-registered done item 1. The
   re-read is booked as a ledger row and becomes the scoreboard's latest.
   If it reads 1.0 or more, see question 14.
4. **Equal threads:** only `m8t` against defaults, beside the goal score
   (`PD25`); no 4-core claim is made.

## Part A — readings (in order, one process at a time)

0. **Preflight (15 min).** `env` into `env.json`, `make test-full` (the
   veto included), then build `close` and check its digest.
1. **Determinism (5 min).** `identity.py --expect bench/golden/tree-v1.json`
   and `--repeat bench/sets/guard.json`, `--cpu 1` (done item 4).
2. **One thread (15 min).** Plan 4's `rows` step on `close`: `goal-v1`
   strong vs `m1t`, 3 repeats, `--claim`, then held-out, the guard and
   `decompose.py`.
3. **Goal score (20 min).** `best-v1` strong vs `m1t`, defaults unpinned,
   5 repeats, `--claim`, then held-out (done item 5); then `m8t` vs
   defaults, 5 repeats.
4. **Threaded claims (10 min).** `stress.py`, defaults, all 29 `best-v1`
   cells × 3. Every `.pvr` goes through both checkers. This is the first
   all-cell threaded run of the copy-after-100-ms code.

## Gates (pre-registered, in order)

1. **Correctness.** `make test-full` is green. There are 0 vetoes over
   every claim and stress proof (at least 75), no panic, and no run past
   cap + 1 s. A veto stops the plan and goes to the owner.
2. **Identity.** `close` is `a7844942…`; `tree-v1` 48/48; `--repeat`
   identical. A mismatch stops the plan.
3. **Effective threads.** 1 in the single-thread rows and 8 in the default
   rows. A mismatch voids the row.
4. **Goal kept (done item 5).** `best-v1` strong `<= 0.5`, coverage `>=`
   the reference's, held-out at most 0.15 above strong.
5. **One thread (reading).** Strong `< 1.0` with 20/20 confirms done
   item 1. Held-out and the guard are read as in plan 4's gate 7. The
   report states the long band's node ratio and time per node.

**Stop rule.** If gates 1–4 pass and gate 5 is below 1.0, Part B runs. If
gate 4 fails, Part B does not run; the report gives the readings, and a fix
plan comes next. If gate 5 reads 1.0 or more, question 14 applies.

## Part B — closure

1. **Audits** under `docs/audits/`, each with the `workflow.md` checklist,
   findings with a severity and an owner action:
   - `audit9.md`, code and architecture: `solo`'s 19 files. Scope: the
     ~10 KB file target (`model_guide.rs`, `format.rs`), the `pub`
     surface of `nnue/weights`, the new `unsafe` site, panics in the copy
     path, contract tests for borrowed vs copied tables, and the
     `bench/` tools' tests.
   - `audit10.md`, documentation: audit 6 D1's carry (`decisions.md`
     25.8 KB, budget 8 KB), the dashboard's answered-question tail,
     `initiative.md` and `gotchas.md` against the 8 KB limit, dead links,
     and the scoreboard against the dashboard.
   - `audit11.md`, workflow: plans 1–5. Did they fit one sitting? Did the
     gates catch defects? The noise flag decided gate 6 in plans 3 and 4.
     Questions 11 and 12 overrode a gate, once before the run and once
     after it. Did the stop rule earn its place? At most one process
     change.
2. **Fixes**: documentation only, approved by an audit finding. Larger
   ones become backlog items.
3. **Done definition.** The report lists items 1–6 with evidence and a
   state (pass or open).
4. **Status.** The initiative closes with a history row. The dashboard
   marks `beat-provari` met. The status line, the scoreboard, the ledger
   rows and the milestone map are updated. No goal-change row unless the
   owner answers question 15.
5. **Next goal (Goal, question 15, asked in `report5.md`, not applied).**
   Both the milestone and the goal score are now met, the point at which
   `product.md` expects the goal factor to tighten. Options:

| Option | Case for | Case against | Cheapest decisive experiment |
| --- | --- | --- | --- |
| **(a) next milestone `proof-db`** (`PD4` order) | `nf3-d6` and `start` need runs that keep their proofs | no score yet; the headline needs a new ruler | warm vs cold `goal-v1` run with stored proofs |
| (b) widen the one-thread margin: the long positions (1.14) | a 2% margin can be lost by one later change | not a milestone; levers near noise (audit 8 W2) | report 2's 2 MB-aligned section, file-backed THP probe |
| (c) reformulate: tighten the goal on a fixed core count | 0.245 is twice the margin the goal asks for | today's number moves with the host's cores | re-read `best-v1` at `--threads 4` and 8 under one ruler |

   **Rule:** recommend (a) if gate 5 reads below 0.99, otherwise (b). The
   single-thread line stays the headline until the next initiative defines
   its score. If the owner says nothing: the recommendation.

## Effort, split rule, report

About 3 h: Part A ~1.2 h, Part B ~1.8 h. If the plan overruns one sitting,
Part A and `report5.md` land first and Part B becomes `report5a.md`. The
report follows `workflow.md`.

## Risks and non-goals

| Risk | Mitigation |
| --- | --- |
| The re-read lands near 1.0 | design 3 and question 14, settled before the run |
| The copy under 8 threads fails on a cell not yet stressed | step 4 covers all 29 cells; the checkers veto |
| Audits grow into fixes | Part B fixes are docs only; code goes to backlog |

Non-goals: the initiative's, plus any product, tool or set change, the
noise-flag fix, the long-position levers, a re-pin, and the `18985` tail
(`PD24`).
