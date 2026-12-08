# Report 3 — P8 on the 8-core host, then P10: closure

**Plan:** [plan3](plan3.md). **Session:** execution, 2026-12-08.
**Elapsed time:** ~1.7 h in one sitting: preflight ~10 min (oracle,
tablebases, `make test-full`, build), readings 34 min, audits, docs and
this report ~1 h.
**Status:** executed; gates 1–5 passed, so Part B ran and `parallel` is
closed.

## Owner summary

1. **Did it work?** Yes. On this 8-core machine `470MI`'s defaults (8
   threads) take 0.245 times provari's time on the goal positions, so the
   goal of 0.5 still holds; every win passed both checkers, and `parallel`
   is closed.
2. **Where are we?** Re-baselined: 4-core VM -> 8-core VM. Headline, one
   thread: **1.083x** provari's time (was 1.034x, same program), target
   below 1.0x. Goal score with defaults: **0.245x** (was 0.387x on 4 cores),
   target 0.5x or less: **met**.
3. **Surprise.** The one-thread score rose 4.7%, all of it on the seven
   positions under 0.2 s: provari starts about 6 ms faster on this machine,
   we about 1 ms. On the 12 longer positions it did not move (1.140, was
   1.144).
4. **Needed from you.** **Goal (question 3): the next goal?**
   Recommendation: keep the goal and go back to the one-thread milestone
   through `guided`'s planned re-entry. If you say nothing: that.
   **Direction (question 4):** show every one-thread score split into short
   and long positions? Recommendation: yes. If you say nothing: yes.
5. **Next.** A `guided` re-entry plan: a length-capped first pass that must
   read 0.95 or less, with the short-position start-up cost measured
   beside it.

## Goal and verdict

Met. The plan expected the multi-thread row near 0.30 (0.24–0.42) and the
single-thread row near 1.03 (1.00–1.07). They read **0.2447**, at the low
edge, and **1.0828**, above the band. Gate 6 is a reading; the move is
explained below as a host change. No product code changed. The measured
binary has the same digest as plan 2's.

## Gates

| Gate | Rule | Result |
| --- | --- | --- |
| 1 Correctness | `make test-full`; 0 vetoes, no panic, no run past cap + 1 s, `>= 75` threaded proofs | **pass**: green (45 s); **338/338** stress proofs and 28/28 threaded claims accepted by both checkers; longest run 10.01 s |
| 2 One thread | `tree-v1` 48/48; `--repeat` identical; guard `.pvr` equal to plan 2's | **pass**: 48/48; identical; sha256 and counters equal |
| 3 Effective threads | 1 / 8 / 4 | **pass**: every run recorded 1 (single-thread rows), 8 (defaults, `d8`, `t8m`), 4 (`t4`) |
| 4 Multi-thread | `<= 0.5`, coverage `>=` reference's, claims accepted, held-out `<= +0.15` | **pass**: **0.2447** over 23 cells; both sides 24/24, 5 of 5 runs; claims 23/23; held-out **0.2981** (+0.0534) |
| 5 Stalls | no other cell stalls where one thread proves it under 5 s; `18985` `<= 9` of 60 | **pass**: no other stall in 280 runs; `18985` **2 of 60** |
| 6 Single-thread | a reading; a move above 3% is explained | **1.0828** (+4.7%): host change, below |

Findings rule: `d8` is not above 1.05x `t4` (`t4` takes 1.455x `d8`'s
time) and `t8m` is not below 0.95x `d8` (1.0001). No backlog item.

## Results

Evidence: [`measurements/plan3/`](measurements/plan3/README.md); commands
in its `readings.sh`.

- **Multi-thread score (booked).** `best-v1` strong vs `m1t`, defaults
  unpinned, 5 repeats: **0.2447** over the 23 cells with a factor (`e026`,
  an 11 ms cell, is unstable on the reference: 24% spread). On the 22 cells
  both plans scored, plan 2 read 0.3742 and this host 0.2486; our walls are
  0.645 of plan 2's, the reference's 0.957. `3004`, `9c65`, `ca6a`, the
  reference's 8.5–10.3 s cells, read 0.17–0.20. Held-out **0.2981**, 5/5.
- **Single-thread (booked).** `goal-v1` strong **1.0828**, 20/20; held-out
  **0.9912**, 5/5; guard **0.9427**, 3/3. Claims accepted by both checkers.
- **Scaling.** Against `d8`: `t4` 1.455 (1.61 on the 10 cells of 0.5 s or
  more, 1.25 on the 9 under 0.1 s). `t8m`, which restores the 128 MB table,
  reads 1.0001: the 72 MB table and the memo of 0 cost nothing measurable.
- **Equal threads (beside the score, not a score).** provari `m4t` vs our
  `--threads 4` on CPUs 0-3: **0.9737** over the 15 stable cells (plan 2:
  0.8887 over 14). provari `m8t` vs our 8 threads: **0.8667** over 17
  stable cells, 0.8664 over all 24. Both sides found every cell 5 of 5.
- **Stalls.** 290 default runs over all 29 cells: one stall, on `18985`.
  `18985` over 60 runs: 53 under 1 s (median 0.45 s), 2 without a win.

## Why the single-thread score moved

Same binary, and on both sides the same lengths, nodes and `child_evals` in
all 20 cells. Both sides are faster here (reference 0.892 of plan 2's walls,
ours 0.934). By band: the 12 cells of 0.5 s or more read 1.1396 (plan 2
1.1442), the 7 under 0.2 s read 1.0344 (0.8984). On the four cells under
50 ms, our wall minus provari's went from -2.1…-3.4 ms to +0.3…+2.1 ms. So
the move is a per-run fixed cost that fell more for provari on this host,
not the search. The cause (start-up, allocation, network load) is a
hypothesis; the cheapest check is a trivial-budget start-up wall of both
binaries on each host. Without the change the score would be about 1.03.

## Part B

- **Audits:** [`audit5`](../../audits/audit5.md) code and architecture,
  [`audit6`](../../audits/audit6.md) documentation,
  [`audit7`](../../audits/audit7.md) workflow. No High finding. The
  `table/tests.rs` question: 10.6 KB of test code, and the budget counts
  non-test code, so it passes. Two files the initiative grew are over
  10 KB counting comments (audit5 C1).
- **Fixes (documentation only, audit-approved):** `product.md`'s
  `beat-provari` wording aligned to `PD24` with a dated wording row;
  `bench.md` scoreboard, ledger, footnote, pin, history and glossary
  (`stall`, `m8t`); the architecture map (`app/` modules, panic-site
  count); the dashboard.
- **Question 2:** the owner was silent, so its default is recorded as
  [`PD25`](../../decisions.md#pd25--the-goal-ruler-stays-m1t): the ruler stays
  `m1t`, the equal-threads lines stand beside it.

### Done definition

| # | Item | Evidence | State |
| --- | --- | --- | --- |
| 1 | Licence | `PROVENANCE.md` rows 72–75; `Provenance:` lines in `table/`, `proofs/`, `dfpn/{store,together,spread,pause}.rs`; licence gate green | pass |
| 2 | Configuration | `--threads`, key `threads`, `Threads` 1..=64, `config.threads` in `--json`; CLI tests (report 1, report 2) | pass |
| 3 | One thread | `tree-v1` 48/48 and `--repeat` identical (plans 1–3); A/B 1.0007 after A/A 1.0006 (report 1) | pass, except `instructions:u`: **open** (no PMU on either host) |
| 4 | Threaded correctness | contract and stress tests (report 1); 75 + 356 + 338 stress proofs, 0 vetoes | pass |
| 5 | Scaling | `goal-v1` `N` = 2, 4 vs 1 by band (report 1); 8 vs 4 here | pass (reading) |
| 6 | Multi-thread score | 0.3867 (4 cores), **0.2447** (8 cores); equal-threads lines beside it | pass |
| 7 | Default | `PD24`, report 2 | pass |
| 8 | `C1` debt | `table/` and `proofs/` files under 10 KB of non-test code | pass; audit5 C1 is a new, smaller debt |
| 9 | Closure | this report, audits 5–7, status, ledger rows; no goal-change row (the goal did not move) | pass |

## Next-goal proposal (Goal, question 3; not applied)

| Option | Case for | Case against | Cheapest decisive experiment |
| --- | --- | --- | --- |
| **(a) keep the goal, return to `beat-provari`** (`guided` re-entry, `PD23`) | the one open milestone; the gap is on the long positions (1.14 over 12) | `guided` parked twice near 1.05 | the length-capped first pass on `goal-v1` strong, bar 0.95 |
| (b) tighten the multi-thread goal | 0.245 here, 0.387 on 4 cores: twice the margin | the score moves with the core count while the ruler (`m1t`) does not, so a tighter number would measure the host | fix the core count in the ruler, then re-read on 4 and 8 cores |
| (c) reformulate: `proof-db` towards `nf3-d6` | `nf3-d6` needs runs that keep their proofs; threads already help long runs | no measured gain yet; a new initiative's setup cost | a warm vs cold `goal-v1` run with stored proofs |

**Recommendation: (a)**, because the readings put the remaining gap on
the one-thread search. Expected gain: at least 5% if the first pass meets
its 0.95 bar, plus about 5% if the short-position start-up gap closes;
together about 0.98 from 1.083, an estimate. If the owner says nothing: (a).

## Scope changes (Detail)

- The oracle and tablebases went on disk (`/var/tmp`, linked from `/tmp`)
  from the start, not after a size check: `/tmp` is RAM-backed and the
  disk copy costs nothing. The tablebases are 445 MB.
- `final` was built from `HEAD`, not `worktree`: same tree, no untracked
  files.
- `ab.py` adds `--threads 1` to a side that names none, so the default side
  is named `--threads 8` (the default's value here). Each side passes its
  own `--memory`, because the binary rejects the flag twice.

## Problems, open parts, missing tests

- No `instructions:u` (no PMU). Threaded walls still spread (6 cells at 20%
  or more), so single-cell threaded factors need more than 5 repeats.
- No test pins a threaded wall bound; the `18985` tail has no test and
  stays outside `parallel` (`PD24`).
- The start-up gap on short positions is unmeasured directly.

## Next steps

1. The `guided` re-entry plan (question 3, option a), with a start-up wall
   probe of both binaries.
2. The audit findings: audit5 C1–C3, audit6 D1, audit7 W1 (question 4).
