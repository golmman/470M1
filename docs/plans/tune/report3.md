# Report 3 — T4: closing `tune`

**Plan:** [plan3](plan3.md). **Session:** execution, 2026-12-10.
**Elapsed time:** ~45 min (15:00–15:45 UTC), against the plan's ~3 h.
**Status:** executed; gates 1–5 pass with one recorded environment
finding; `tune` closes **met**.

## Owner summary

1. **Did it work?** Yes. The initiative closed met: one inherited search
   constant is now 8 instead of 5, and every proof still passes both
   checkers.
2. **Where are we?** Headline **0.738x** provari's time on one thread
   (was 0.887x), target below 1.0x: met. Goal score **0.191x** with all
   cores (was 0.207x), target 0.5x or less: met. Guard 0.92x, target 1.05x
   or less: met. This plan moves no number.
3. **Surprise.** The booked binary did not rebuild byte for byte at first:
   the host's compiler moved from 1.100.0 to 1.100.1 since plan 2. With
   the old compiler the same source reproduces the booked digest exactly,
   so the program is the one the rows were measured on.
4. **Needed from you.** Nothing now. The audits leave one Direction for a
   later documentation session: `decisions.md` and `bench.md` are still
   far over their size budget.
5. **Next.** `speed` plan 2 (accumulator tiles) on the new search, then
   `proof-db` (`PD28`). The three remaining `tune` levers are backlog rows
   in [`notes/ideas.md`](../../notes/ideas.md) §5b.

## Goal and verdict

Goal: close `tune` per its done definition — the closing report, the three
audits, the status line, the ledger rows booked by plan 2, and the
backlog. **Met.** No product, tool, set or ruler change, and no new
measurement.

**Done definition, item by item.**

1. **Probe verdict.** T1 returned **GO** by its pre-registered rule:
   `EF_B` scored 0.872 on seeds 1–3 and 0.811 on seeds 4–6; the other 19
   arms failed. The per-constant table is in [report 1](report1.md), the
   evidence in [`measurements/plan1/`](measurements/plan1/README.md).
2. **Adoption.** T2 adopted **`EF_B` 8**: `goal-v1` strong vs `m1t` at
   `--threads 1` read **0.7380** against the same session's 0.887x
   (`speed` plan 1), 20/20 vs 20/20; held-out **0.8452** (+0.107 against
   the 0.15 bar); guard **0.9205** (bar 1.05); goal score **0.1908**
   (bar 0.5); every claim accepted by both checkers. The old tree golden
   was mismatched (0/48) and the next golden, **`tree-v2`**, was written
   from the adopted build (48/48), which is `PD22`'s versioned form of
   "`tree-v1` re-recorded"; `tree-v1` stays as history. Evidence:
   [report 2](report2.md), [`measurements/plan2/`](measurements/plan2/README.md).
3. **Closure.** This report, audits [12](../../audits/audit12.md),
   [13](../../audits/audit13.md) and [14](../../audits/audit14.md), the
   status edits, and plan 2's three ledger rows (`bench.md` 504–506).
   This plan books no row: it moves no number.

## Gates

| Gate | Rule | Result |
| --- | --- | --- |
| 1 Correctness | `make test-full` green; `make release` digest `225d68bc…`; `tree-v2` 48/48; `--repeat` identical | **pass with a recorded finding**: 498 Rust + 82 Python tests, veto green; the host's 1.100.1 `make release` is `f803b6aa…`, but under the plan 2 toolchain 1.100.0 the worktree rebuilds **`225d68bc…`** exactly (profile `146acf88…` both); `tree-v2` **48/48** on both builds, 0 mismatches, 0 censored; guard repeats identical with proof bytes unmoved |
| 2 Audits | three files, every checklist row answered, every finding has a severity and an owner action, at most one process change | **pass**: audits 12–14; audit 14 proposes one change (a pick reads every band its keep gate tests) |
| 3 Budgets | every touched document within its limit; `decisions.md` and `bench.md` named as carried over budget | **pass**: dashboard 4,655 B, `tune` initiative 5,390 B, report 3 under 12 KB, audits under 8 KB; `decisions.md` 28.3 KB and `bench.md` 32.2 KB without the ledger are carried (audit 13 D2), not newly broken |
| 4 Consistency | dashboard equals scoreboard; ledger has plan 2's three rows; no document says `tune` is open; every link resolves | **pass**: 0.738x/0.7380, 0.191x/0.1908, 0.92x/0.9205; ledger 504–506; status lines updated; 0 dead links and 0 dead anchors across the tree |
| 5 Done definition | items 1–3 listed with evidence and state; the initiative closes met | **pass** |

## Results

No new readings. The closure's evidence is the preflight:

| Reading | Value |
| --- | --- |
| `make test-full` | green: 498 Rust, 82 Python, `unsafe-feature`, veto |
| Booked build `225d68bc…` reproduced | **yes** under rustc 1.100.0; profile `146acf88…`, 0 mismatch warnings |
| `tree-v2` 48/48 | on `225d68bc…` and on the host's `f803b6aa…` build |
| Guard repeats | `core`, `1eb8`, `db6a`: identical counters, identical `.pvr` bytes, logging and proofs unmoved |

Evidence: [`measurements/plan3/`](measurements/plan3/README.md)
([`env.json`](measurements/plan3/env.json),
[`build.json`](measurements/plan3/build.json),
[`identity/`](measurements/plan3/identity/)).

## Audits

- **12, code / architecture.** The change is one private constant, its
  comment, a formula test, two re-pinned counter tuples and one logging
  cell; no layer, dependency, licence, `pub` or `unsafe` change. Findings:
  `numbers.rs` is over the size guideline and grew (C1, fix in the next
  plan that touches it); the value is pinned by `tree-v2`, not the unit
  test (C2); the hand path shares `EF_B` (C3, backlog); the profile names
  a dirty worktree (C4); the logging test's new cell lacks a reason
  comment (C5).
- **13, documentation.** One home per fact holds; the dashboard now
  matches the scoreboard including the guard. Findings: `bench/README.md`
  described `tree-v2` as EF_B 16 (D1, fixed); `decisions.md`/`bench.md`
  over budget (D2, carried, owner Direction); stale dashboard and
  initiative status (D3–D5, fixed); glossary lacks "keep"/"pick rule"
  (D6); four standing docs at the ceiling and a dated heading (D7);
  `notes/ideas.md` §5b unmarked as superseded (D8, fixed).
- **14, workflow.** One process change (W1): a pick score must read every
  band its keep gate can fail on. Gate 6 caught 16's short-band
  regression (1.1407) that gate 2's long-only score hid; the second read
  and question 17 cost ~1 h and an overnight wait. Plan 2's "no pinned
  counters" assumption was wrong (W3); the probe's rule earned its place
  (W4).

No correctness or licensing finding. No audit finding needed the owner
before the closure text.

## Scope changes

- **Docs-only fixes (Detail).** `bench/README.md`'s `tree-v2` description
  (EF_B 16 → 8); the dashboard's goal line, `tune` row, answered-question
  tail and a guard row; the `tune` and `speed` status lines; the `tune`
  history; `notes/ideas.md` §5b's supersession note and three backlog
  rows. Each cites its finding.
- **Toolchain note (Detail).** The host now defaults to rustc 1.100.1;
  plan 2's `225d68bc…` reproduces only under 1.100.0. Recorded, not
  rebuilt until it matched: `build.json` names both digests and the cause.
- **No question.** The order after closure is already `PD28`'s.

## Problems, open parts, missing tests

- **The digest mismatch was the toolchain, not HEAD.** Both builds share
  the profile and 48/48 tree, so the rows' program is unchanged. A later
  plan that quotes a binary digest should name the compiler patch, since
  the digest is toolchain-sensitive.
- **The oracle rebuild is not byte-identical to the pin record**:
  `19816d03…` now against `3cd1a4ec…` in `bench.md`, with the same
  version, commit and data hashes. The veto is green; no row is booked
  here. This is the same toolchain drift and is outside the repository.
- **Carried documentation debt.** `decisions.md` (28.3 KB) and
  `bench.md` (32.2 KB without the ledger) remain over budget; audit 13 D2
  asks for a Direction at a documentation session. The glossary gap (D6)
  and the four docs at the ceiling (D7) go with it.
- **Code debt.** `dfpn/numbers.rs` (~12.7 KB non-test) must be split by
  the next plan that changes it (audit 12 C1).
- **Missing tests.** None for the closure. No test pins `EF_B`'s value by
  design; `tree-v2` and the counter tuples do (C2). The logging cell
  wants a reason comment when that test is next touched (C5).

## Next steps

1. `speed` plan 2 (accumulator tiles) on the new search; its same-search
   gate names `tree-v2`.
2. `proof-db` after `speed` (`PD27`, `PD28`).
3. Backlog, in order, from [`notes/ideas.md`](../../notes/ideas.md) §5b:
   `EF_B` 10–12 with the short cells inside the pick (W1's rule applies),
   a separate hand-path `EF_B`, and the fresh-vs-explored ratio
   reformulation.
4. A documentation session when the owner opens one: audit 13 D2/D6/D7
   and audit 12 C1.
