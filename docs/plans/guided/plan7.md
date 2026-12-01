# Plan 7 — G10: the scoreboard and best against best

**Item:** G10 (new; this plan adds it, `G11` and `G12` to the items).
**Session:** documentation (no code, no measurement). **Status:** planned.

## Goal

Make progress readable in one table and record the owner's decisions of
2026-12-01:

- the product compares **best provari against best `470MI`** on the same
  host, session and limits;
- two scores: **single-thread** (`beat-provari`) and **multi-thread** (the
  product goal `<= 0.5`);
- limits for both: 192 MB per search (shared by threads), 3-4-5 tablebases
  available, 10 s cap;
- a milestone counts only with `470MI`'s **default settings**; an opt-in
  stack is shown beside it, never claimed;
- the reference stays **provari `v0.5.0`**; an upgrade is a deliberate plan.

## Probes (read-only, 2026-12-01, HEAD `efe7da8`)

| Fact | Value |
| --- | --- |
| `decisions.md` | 9,149 B, already over the 8 KB budget |
| `product.md` | 4,765 B; goal "equal threads"; `beat-provari` "against the reference at `--threads 1`" |
| `guided` scope | non-goal "No default switch to the model"; done item 2 "no default change" |
| Single-thread, defaults | foundation plan1 goal distance **2.971**, 9/20 vs 20/20, candidate `--guide hand` |
| Single-thread, opt-in | guided plan1 goal distance **3.430**, 19/20 vs 20/20 |
| `guided` step | guided plan4 matched **1.592** (19/20 vs 20/20), held-out **1.461** (5/5), guard **1.006** (3/3) |

## Steps

1. **`decisions.md`.** Add index rows and entries `PD16`/`PD17` (texts
   below). Append "Amended by `PD16`" to `PD1` and `PD13`, "Re-pin plan
   superseded by `PD17`" to `PD12`; edit no other old text. Do not trim old
   entries; report the budget breach for the documentation audit.

   > **PD16 — Best against best.** **Resolution (2026-12-01).** The product
   > compares best provari with best `470MI` on one host and session, under
   > shared limits: 192 MB per search (threads share it), the 3-4-5
   > tablebases available to both, the 10 s cap. provari runs its best
   > configuration, chosen once by a pre-registered, reference-only grid
   > (`guided` `G12`) and frozen with the pin; `470MI` runs its default
   > settings, with no flags. Two scores: **single-thread** — both sides at
   > `--threads 1`, reference the `goal-v1` command unless `G12` finds a
   > faster one-thread configuration (then a new entry) — and
   > **multi-thread** — the reference at its chosen `N <= P`, `470MI` at its
   > defaults. The goal `<= 0.5` applies to the multi-thread score;
   > `beat-provari` is the single-thread score `< 1.0`. A milestone counts
   > only with default settings; an opt-in stack is shown beside it.
   > Amends `PD1` (equal threads) and `PD13`.
   > **Why.** Owner: best against best is the precise form of "fastest
   > prover"; the single-thread score keeps the algorithmic claim. Choosing
   > provari's fastest configuration can only make our target harder.
   > **Consequences.** A scoreboard heads `bench.md`; the `N` calibration
   > rule is superseded by the `G12` grid; `guided` gains a default switch
   > (`G11`); a set `best-v1` comes with `G12`.

   > **PD17 — Reference frozen at `v0.5.0`.** **Resolution (2026-12-01).**
   > Reference and veto stay at provari `v0.5.0` (`b87d179`) and `.pvr` v1,
   > with no date. An upgrade is an owner-triggered plan, made when wanted
   > or needed. Supersedes `PD12`'s re-pin plan; `PD12`'s facts about
   > `v0.6.0` stand.
   > **Why.** Owner: a stable reference and claim format over tracking
   > releases.
   > **Consequences.** Scores name `v0.5.0`. If a later release is faster,
   > they overstate the product claim; a provari-only timing of that release
   > sizes the gap and is optional.

2. **`product.md`.**
   - **Reference:** "provari `v0.5.0` (`PD17`) at its best configuration
     within the shared limits (`PD16`)".
   - **Fairness:** "same host, session, memory, tablebases and cap; each
     side its best configuration within them; threads are part of the
     configuration and recorded".
   - **New term, Scores:** single-thread and multi-thread, as in `PD16`.
   - **Goal:** "multi-thread score `<= 0.5`".
   - **`beat-provari`:** "single-thread score `< 1.0` with `470MI`'s default
     settings (`PD16`), coverage `>=` the reference's, `held-out` not worse,
     every claim accepted".
   - **Goal-change row:** "best against best; two scores; defaults only;
     `v0.5.0` frozen | owner, `PD16`, `PD17`".
3. **`bench.md`.**
   - The intro sentence becomes "The scoreboard names each line's target and
     its source; this file claims no milestone."
   - Add `## Scoreboard` after the intro, with this text and table:

     > `470MI` wall / provari wall, geomean over cells both win; `< 1.0`
     > means `470MI` is faster. Coverage = cells won by `470MI` / by
     > provari. Reference provari `v0.5.0`, 192 MB, 3-4-5 tablebases, 10 s.
     > A plan that appends a ledger row updates its line; each value must
     > match its row.

     | Score | 1.0 = provari … | `470MI` runs | Target | Latest | Coverage | From |
     | --- | --- | --- | --- | ---: | --- | --- |
     | **multi-thread** | best, `N` not yet chosen (`G12`) | defaults, 1 thread | `<= 0.5` | not measured | – | – |
     | **single-thread** (`beat-provari`) | model + 3-4-5, 1 thread (`goal-v1`) | defaults (`--guide hand`) | `< 1.0` | 2.971 | 9/20 vs 20/20 | foundation plan1 |
     | ↳ opt-in stack | as single-thread | `--guide model` | `< 1.0` | 3.430 | 19/20 vs 20/20 | guided plan1 |
     | `guided` step | model, 1 thread (`matched-v1`) | `--guide model` | `< 1.0` | 1.592 | 19/20 vs 20/20 | guided plan4 |
     | held-out | as the `guided` step | as the `guided` step | `<= 1.742` | 1.461 | 5/5 | guided plan4 |
     | guard | hand, 1 thread | `--guide hand` | `<= 1.05` | 1.006 | 3/3 vs 3/3 | guided plan4 |

   - Columns: `goal-v1` is "the single-thread score's reference
     (`PD16`)"; new row `best-v1` ("best provari at its chosen `N`; defined
     by `G12`; not yet selected"). Oracle row: "frozen (`PD17`)". `N` per
     host: "superseded by the `G12` grid (`PD16`)". One History entry.
4. **`guided/initiative.md`.**
   - **Goal:** append "then make the model the default (`G11`)".
   - **Done:** item 2 "no default change until `G11`"; item 4 "the
     milestone is the single-thread score with defaults, after `G11`; the
     opt-in stack is read beside it"; insert "8. **Default switch
     (`G11`)**", Closure becomes 9.
   - **Non-goals:** "No default switch before gates 3–6 pass on the opt-in
     stack"; "no re-pin (`PD17`)".
   - **Items:** add `G10` (this plan), `G11` and `G12`. `G11`: switch the
     default to `--guide model` in one plan; choose how the default finds
     its data (the `bundled-data` build, or a typed error naming
     `data/fetch.sh`); move the default-counter fixtures; keep `--guide
     hand` as the guard; re-read the single-thread score. `G12`: plan 8;
     reference-side, owner-triggered, outside the done definition.
   - **History:** add a row for this plan.
5. **`plans/README.md`.** The `guided` line, still one line, adds "plan7:
   `PD16`/`PD17`, scoreboard".
6. **Report** `report7.md`, as `workflow.md` requires, plus budget readings.

## Gates (pre-registered)

1. **Docs only.** `git status` shows only `docs/` changes; no code, set,
   driver or measurement file is touched.
2. **Numbers traced.** Each scoreboard value equals its source row or
   footnote (listed in Probes); no ledger row or footnote is edited.
3. **Consistency.** `PD16`/`PD17` in index and entries; links and anchors
   resolve; amended decisions marked; the four touched docs agree.
4. **Budgets.** `product.md` stays `<= 8 KB`; the `decisions.md` overage is
   stated in the report; status entries stay one line.
5. **`make test` green.**

## Non-goals and risks

Non-goals: no measurement, no driver change, no new set, no default switch,
no upgrade, no change to ledger rows or footnotes, no provari ladder table
(plan 8). About 1.5 h. Risks: a scoreboard value drifts from its row (gate
2 and the update rule); an old decision is edited silently (append only
lines naming the amending entry).
