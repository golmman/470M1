# Report 5 — S5: closing `solo`

**Plan:** [plan5](plan5.md). **Session:** execution, 2026-12-09.
**Elapsed time:** ~1 h in one sitting: script and preflight ~20 min
(15:20–15:38 UTC, `make test-full` 45 s); readings 23 min (15:37–16:00),
with the `18985` diagnostic at 1 min of that; audits and docs ~25 min.
**Status:** executed; gates 1–5 passed; Part B ran; **`solo` closed,
`beat-provari` met.**

## Owner summary

1. **Did it work?** Yes. The closing re-read stayed below provari's time on
   one thread, the goal score held, and every proof passed both checkers.
2. **Where are we?** Headline **0.986x** provari's time on one thread (the
   milestone counts plan 4's 0.979x), target below 1.0x: **met**. Goal
   score 0.245x with all cores, unchanged, target 0.5x or less.
3. **Surprise.** The goal score did not improve with the faster start-up
   (expected ~0.23). One position, `18985`, hit its known slow multi-thread
   runs in three of five tries. Without it the score is 0.228. A 60-run
   check shows the old program has the same slow runs, so this program did
   not cause them.
4. **Needed from you.** **Goal (question 15): which goal comes next?**
   Recommendation: **(a) the next milestone, `proof-db`**, where runs keep
   their proofs and the openings build on them. The one-thread margin
   (1.4%) is thin but held twice, and more speed on one thread is not a
   milestone. If you say nothing: (a).
5. **Next.** Plan the `proof-db` initiative: its goal, its score and the
   first experiment, a warm against a cold run with stored proofs.

## Goal and verdict

Goal: close `solo`. Read done items 4 and 5 on the adopted program,
re-read item 1 once, run the three audits, and write this report. Against
the plan's estimates:

- one thread ~0.98 (0.97–0.99) → **0.9860**;
- goal score ~0.23 (0.20–0.27) → **0.2448**, with `18985` explaining the
  miss (0.2282 without it);
- `tree-v1` 48/48 → **48/48**.

Question 14 is moot.

## Gates

| Gate | Rule | Result |
| --- | --- | --- |
| 1 Correctness | `make test-full` green; 0 vetoes over ≥ 75 claims and stress proofs; no panic; no run past cap + 1 s | **pass**: green (veto: 9 fixtures accepted, the control rejected); 114 row claims (57 ours, 57 provari's) and 87 stress proofs, all accepted; no panic or non-zero exit; max wall 10.36 s (provari on `9c65`, found) |
| 2 Identity | `close` = `a7844942…`; `tree-v1` 48/48; `--repeat` identical | **pass** |
| 3 Effective threads | 1 in one-thread rows, 8 in default rows | **pass**: 1 in every one-thread run; 8 in every default, `d8` and stress run |
| 4 Goal kept (item 5) | `best-v1` strong ≤ 0.5, coverage ≥ the reference's, held-out ≤ strong + 0.15 | **pass**: **0.2448**, 24/24 vs 24/24; held-out 0.2420 (5/5), delta −0.0028 |
| 5 One thread (reading) | strong < 1.0 with 20/20; held-out and guard as plan 4's gate 7 | **pass**: **0.9860**, 20/20; held-out 0.9407 (5/5); guard 0.9439 |

## Results

Evidence: [`measurements/plan5/`](measurements/plan5/README.md); commands
in `readings.sh`, gates in `gates.json`.

- **One thread.** 0.9860 against plan 4's 0.9791, same program, same
  tree on all 20 cells. On plan 4's 12 cells of 0.5 s or more 1.1375
  (1.1369); on its 7 under 0.2 s 0.7881 (0.7771), the 1.4% short-band A/A
  noise the plan expected. Long band (11 cells): **1.1588** = node ratio
  **1.0804** × time per node **1.0752**. Both programs ran ~1.8% slower
  than in plan 4, and the ratio cancels it.
- **Goal score.** 0.2448 against 0.2447. The 7 short cells gained as
  start-up predicts (`e026` 9.8 → 4.7 ms, `ae87` 10.7 → 5.5 ms). `18985`
  read 1.225 (runs 0.30, 2.46, 2.76, 2.18, 0.34 s) against 0.18. Over the
  other 23 the score is 0.2282, and over parallel plan 3's 22 common cells
  without `18985` it is 0.2218 against 0.2479.
- **`18985` diagnostic** (defaults, 30 runs per binary, alternating
  halves): `close` 30/30, 4 runs over 1 s, max 4.09 s; the previous
  program 29/30, 3 over 1 s, one stall. The tail is the search's
  (`PD24`), not the copy's.
- **Equal threads** (not a score, `PD25`): `m8t` vs `d8` **0.7186** on 18
  stable cells (parallel plan 3: 0.8667). The cut is start-up: six of the
  seven short cells now read 0.44–0.60.
- **Stress.** 87/87 on all 29 `best-v1` cells, max 2.96 s. This was the
  first all-cell threaded run of the copy code.

## Done definition

| # | Item | State | Evidence |
| --- | --- | --- | --- |
| 1 | single-thread `< 1.0`, coverage, claims | **pass** | plan 4 0.9791 (booked); re-read 0.9860, 20/20 |
| 2 | held-out ≤ strong + 0.15, coverage | **pass** | 0.9424 (plan 4), 0.9407 here, 5/5 |
| 3 | guard ≤ 1.05 | **pass** | 0.9417, 0.9439 |
| 4 | determinism | **pass** | `tree-v1` 48/48, guard repeats identical on `close`; plans 2–4 counters equal on every A/B cell |
| 5 | goal kept ≤ 0.5 | **pass** | 0.2448, 24/24; held-out 0.2420 |
| 6 | closure | **pass** | this report; audits [9](../../audits/audit9.md), [10](../../audits/audit10.md), [11](../../audits/audit11.md); status, ledger and scoreboard updated |

## Audits

- **Audit 9 (code):** clean. One `unsafe`, no new panic site, and every
  file under budget (`model_guide.rs` split). C1 (Medium): the shipped
  `bundled-data` build's tests run in no make target. Backlog item.
- **Audit 10 (docs):** 0 dead links. D2 (the dashboard's answered tail)
  and D3 (the status line) are fixed. D1 (Medium, second time):
  `decisions.md` 25.9 KB and `bench.md` 31.1 KB need a budget-rule
  decision. That is follow-up option 2.
- **Audit 11 (workflow):** W1 (Medium). In three of four noise misses,
  the plan's own A/A had already failed the keep bar. The one process
  change: read every keep clause on the A/A first, then resize it or drop
  it there.

## Scope changes

- **`tail18985` step** (Detail): 30 default runs per binary on one cell,
  added after the goal row because `18985` read 1.225. It is a diagnostic
  and no gate reads it.
- Dashboard: the answered questions are cut to one pointer (audit 10 D2).
  `initiative.md`: the status is one line (D3).
- `env` ran after `build-close`, because it needs the binary.

## Problems, open parts, missing tests

- A multi-thread score can move 7% on one cell's thread tail. The goal
  score passes with a wide margin, but a later plan comparing goal scores
  should read `18985` apart or with more repeats.
- The one-thread margin is 1.4% on this host, so a 1.5% regression on the
  long positions would erase it.
- Not run here: `cargo test --features bundled-data` (audit 9 C1). Not
  measured: cold page cache, a `hugetlb = 0` host, x86.

## Next steps

**Question 15 (Goal): the next goal.** Gate 5 read 0.986, below 0.99, so
the plan's rule recommends (a).

| Option | Case for | Case against | Cheapest decisive experiment |
| --- | --- | --- | --- |
| **(a) `proof-db`** (recommended) | the next milestone in `PD4`'s order; `nf3-d6` and `start` need runs that keep their proofs | no score yet; the headline needs a new ruler | a warm against a cold `goal-v1` run with stored proofs |
| (b) widen the one-thread margin (long positions 1.16) | 1.4% can be lost by one change | not a milestone; near-noise levers (audit 8 W2) | report 2's 2 MB-aligned section: a file-backed huge-page probe |
| (c) tighten the goal on a fixed core count | 0.245 is twice the margin the goal asks for | today's number moves with the host's cores | `best-v1` at `--threads 4` and 8 under one ruler |

The one-thread line stays the headline until the next initiative defines
its score. Backlog items from this closure:

1. the noise-flag tool fix (report 4);
2. `make test-full` with `bundled-data` (audit 9 C1);
3. the docs budget decision (audit 10 D1);
4. A/A-first keep bars (audit 11 W1).
