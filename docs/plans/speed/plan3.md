# Plan 3 — V4: the children layout

**Item:** V4 ([initiative](initiative.md)), report 2 next step 1
([report2](report2.md)). **Session:** plan 2026-12-12, HEAD `e888966`.
**Status:** executed; V4 negative; no row, the guard diagnostic is recorded. **Report:** [`report3.md`](report3.md); evidence in `measurements/plan3/`.

## Goal

Cut the time per node of `combine` on the long band by making the child
list read less, without moving a counter or a proof byte, or record V4
negative with evidence and hand the next lever to V3.

**Readback.** Goal: the fastest win prover, twice as fast as provari at
its best. Headline: **0.8263x** provari's time on one thread, read on the
CPU-4 host (`0aa5dec9aa8f`); the guard reads **1.1021x**, above its 1.05
target on this host. This plan moves time per node only; the guard is
re-read, not fixed.

**Expected.** `Child` is 40 bytes; `combine` reads 8 bytes of it per
child (`value.numbers`) and the rest only on ties or settled children.
A split hot array can cut the lines `combine` touches by up to 5x, but
the old host's `combine` gap is only 0.115 vs 0.092 us/node (6.9% self),
and the plan's risk is that it does not reproduce here (V2's did not).
Estimate: long band **0.985–0.998** (0.2–1.5%), headline ~0.82; confidence
low. A step-1 probe below 2% of the long band ends the plan negative.

## Probes (read-only, this session)

| Fact | Value |
| --- | --- |
| Host | `0aa5dec9aa8f`, 8 CPUs (0–3 Icestorm, 4–7 Firestorm), 16 KB pages; pin CPU 4 |
| `Child` | **40 bytes** by layout (`Move` 2, `hash` 8, `counter` 4, `Value` 16, `score` 4, five flags); `combine` reads `value.numbers` (8) every child, `score`/`hash` on ties, `cycle`/`fifty` on settled refutations |
| `combine` on the opening-probe host (`0a94a44e9403`) | 6.93% self, 0.115 us/node (provari 5.95%, 0.092); `mid` self here is 0.311/0.321 us/node |
| Baseline binary | `f803b6aa…` from `make release` on `pgo/aarch64.profdata` (`146acf88…`), 0 mismatch warnings |
| Tree | `tree-v2` 48/48 at CPU 4 ([plan 2](plan2.md)) |
| V2 | negative on this host; its other-host revisit is a separate `plan2a`, not this plan ([note](../../notes/ideas.md)) |

## Design (Detail, recorded)

1. **Pin.** Single-thread runs use `taskset -c 4`; the goal-score row uses
   `0-7`; a row whose runs are not so pinned is invalid. If the plan runs
   on another host, step 0 re-probes the CPU map and re-reads the three
   lines at that host's pin before any lever (`PD19`); the CPU-4 numbers
   are the reference, not a cross-host comparison.
2. **Probe first.** `bench/profile.py record` on `dfc0` and `1051`, both
   sides, 5 repeats, CPU 4; compare `combine`/`mid` self. Add an
   observation-only counter of children per expansion and combine calls
   per node, identity-gated to counters equal. Verdict: layout or not.
3. **Candidate A (split).** Keep the search's `Vec<Child>` and add a
   parallel dense `Vec<Numbers>` (or a `ChildList` with `numbers` and
   `rest`), so `combine` reads 8 bytes per child from a hot array and
   touches `score`, `hash`, `cycle` and `fifty` only when it already does.
   Iteration order and every tie-break stay exactly as today; a child
   update writes both arrays.
4. **Candidate B (shrink), only if A is too invasive.** Pack the five
   flags into one `u8` and narrow `counter` to `u8` (0–100) so `Child` is
   32 bytes; `score`, `cycle`, `hash` and `move` keep their widths. No
   semantic change.
5. **Profile.** V4 touches `dfpn/`: train the candidate with
   `PGO_DIR=/tmp/470M1-plan3-pgo scripts/pgo_train.sh aarch64 worktree`,
   then build it with that profile; the committed `pgo/` is untouched and
   the baseline keeps the profile trained on HEAD. Both `build.json`s
   must show 0 mismatch warnings. On adoption the committed profile is
   retrained on the adopted tree and its provenance row is replaced.
6. **Guard.** Re-read the guard in the same session at the CPU-4 pin and
   record it as a diagnostic. A hand-path `EF_B` is the separate `tune`
   backlog row; this plan does not change the hand path.

## Steps

0. **Preflight (30 min).** `make test-full`; `make release` and digest
   `f803b6aa…`; `identity.py --expect bench/golden/tree-v2.json --cpu 4`
   48/48; oracle, tablebases, `env.json`.
1. **Probe (60 min).** Design 2; gate 3. If `combine` is below 2% of the
   long band or the gap to provari is below 0.01 us/node, stop at gate 6
   with V4 negative.
2. **Candidate (60 min).** Design 3, or 4 if the diff is too large; `make
   test`; gate 2.
3. **Build (20 min).** Design 5; gate 4.
4. **A/A then keep A/B (60 min).** 20 repeats on the long band, 5 on the
   short; `run_bench.py --baseline-bin`; gate 5.
5. **Rows (45 min, only if kept).** Gate 7.
6. **Report (45 min).** `report3.md`, measurement README, history,
   dashboard, scoreboard, backlog if negative.

**Effort** ~5 h. Overrun: candidate B is dropped; never gates 1–5.

## Gates (pre-registered, in order)

1. **Correctness.** `make test-full` green; every claim accepted by
   `470MI check` and `provari check`; `tree-v2` 48/48 at `--cpu 4`;
   `.pvr` bytes equal on the A/B and guard cells. A veto stops the plan.
2. **Same search.** Every A/B cell has the baseline's `found`, `mate`,
   `nodes`, `child_evals` and `expansions`. A difference stops the plan.
3. **Probe.** `combine` self is at least 2% of the long band and its gap
   to provari at least 0.01 us/node; otherwise V4 is negative (gate 6).
4. **Profile.** Candidate and baseline `build.json` show 0 mismatch
   warnings and name their profile digest.
5. **A/A.** Baseline vs itself: long `|r − 1| <= 0.004`, short `<= 0.02`,
   at most 5 unstable cells. A miss resizes the repeats once (audit 11 W1).
6. **Keep.** Adopt iff the 20-repeat long band `<= 0.98`, no cell worse
   than 1.01, counters identical, and the headline not worse. Below the
   bar, V4 is recorded negative and V3 is named next.
7. **Rows.** If kept: headline `goal-v1` strong vs `m1t` at `--threads 1`,
   held-out `<=` strong + 0.15, guard `<= 1.05`, goal score `best-v1`
   defaults `<= 0.5`; both checkers. If negative, no row; the guard
   diagnostic is still recorded.

## Stop rule

A step-1 probe below gate 3 ends the plan at gate 6 with V4 negative; the
candidate is not built. A veto at gate 1 stops everything. The V2
other-host revisit is not part of this plan; it is `plan2a` and its note
is in [`notes/ideas.md`](../../notes/ideas.md).

## Owner questions

None. Direction is pre-registered: V4, then V3, then `proof-db` (`PD28`).
Detail recorded for veto: candidate A (split hot numbers) is the default;
candidate B (32-byte `Child`) is a fallback; the keep bar is 0.98.

## Risks and non-goals

The initiative's, plus: the opening-probe host's `combine` gap may not reproduce
here (V2's did not), so the plan is likely negative; the split may move
tie order, which gate 2 catches; a profile retrain changes the binary, so
the baseline and candidate are built in the same session; a 0.2–1.5%
lever sits near the A/A's resolution. No change to nodes, proofs, the
checker, the ruler's reference/set/cap, the hand path, or any default
flag; no x86 tuning; no `atomic-movegen` fork.
