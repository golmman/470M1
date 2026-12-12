# Plan 2 — V2: the `change_rows` gap

**Item:** V2 ([initiative](initiative.md)). **Session:** plan 2026-12-12.
**Status:** executed; V2 negative; the re-baseline is booked. **Report:** `report2.md`.

## Goal

Cut the time per node of the learned guide's first-layer update on the long
band, without moving a counter or a proof byte, or record V2 as negative
with evidence and hand the next lever to V4/V3.

**Readback.** Goal: the fastest win prover, twice as fast as provari at its
best. Headline: 0.738x provari's time on one thread, read on the 8-core VM
(`340fc781148c`); this host is a new container on the same CPU shape, so
the line is re-read first (`PD19`). This plan moves time per node only.

**Expected.** V2 as written — `change_rows` at 16 NEON registers — is
**0.3%** on the long band, measured ([probe](measurements/plan2/probe/README.md)).
The 50% gap to provari (0.140 vs 0.093 us/node) is not the tile width and
not the widening step, which the compiler already emits. A call-structure
lever is worth **1–3%** if the probe finds one; otherwise the plan is
likely negative. Confidence low: one host, six long cells, five repeats.

## Probes (read-only, this session)

Host `0aa5dec9aa8f`, `taskset -c 4` (Firestorm), six long `goal-v1` strong
cells, five interleaved repeats, evidence in [`probe/`](measurements/plan2/probe/README.md).

| Fact | Value |
| --- | --- |
| 16 registers vs 8 | **0.9969** long band; per cell 0.995–1.001; counters identical |
| Widening add/sub (`vaddw_s8`) | byte-identical binary: `vmovl_s8` + `vaddq_s16` is already fused |
| Provari's kernel | the same macro at `8, 16`, no runtime feature check |
| `change_rows` cost | 0.140 us/node vs 0.093; 6.9–8.05% inclusive on long cells |
| Identity at `-c 1` / `-c 4` | 37/48 + 11 censored / **48/48**, same binary |
| Host | cpu0–3 Icestorm, cpu4–7 Firestorm; 16 KB pages; 8 CPUs, quota 8, 8 GiB |

The pin is host-relative: the documented `taskset -c 1` ruler lands on an
efficiency core here. This session pins **CPU 4** and says so in `env.json`.

## Design (Detail, recorded)

1. **Pin.** Single-thread runs use `taskset -c 4`; the multi-thread row uses
   `taskset -c 0-7`. A row whose runs are not so pinned is invalid.
2. **Profile.** A candidate touching `guide/` is built with a profile
   trained on its own tree (`make pgo`, after `rustup component add
   llvm-tools`, installed); the baseline keeps the committed profile, which
   was trained on HEAD's tree. `build.json`'s mismatch count must be 0; a
   non-zero count retrains the baseline too before the A/B. On adoption the
   committed `pgo/aarch64.{profdata,json}` is retrained on the adopted tree
   and its provenance row is replaced, deliberately.
3. **Re-baseline.** The three lines are re-read on this host before any
   lever (`PD19`), at the CPU-4 pin, and the scoreboard/dashboard carry the
   new host. That is a per-host reading, not a search change.
4. **Candidate order.** (a) specialise the one-row case, skipping the tile
   loop when `removed.len() + added.len() == 1`; (b) update in place when
   the caller can spare `from`; (c) the 16-register kernel, 0.3%, only as a
   fallback. Each keeps wrapping `i16` arithmetic, so counters must not move.

## Steps

0. **Preflight (45 min).** `make test-full`; `make release` and the digest
   (`f803b6aa…` on rustc 1.100.1); `identity.py --expect
   bench/golden/tree-v2.json --cpu 4` 48/48; oracle, tablebases, `env.json`.
   `make test` fails here on `test_bench.CellRepeatsTests.test_row_cell_repeats`:
   the stub's wall is Python startup (12–28 ms), so the 0.20 spread flag
   marks both cells unstable. Fix the stub's timing in this step (a fixed
   sleep, test-only; 0.2 s reads both cells claimed), then re-run.
1. **Re-baseline (2 h).** `goal-v1` strong vs `m1t` at `--threads 1` (the
   headline), the hand guard, and the goal score (`best-v1` strong then
   held-out, defaults), `--claim`, both checkers. Book the rows with the new
   host label.
2. **Where the gap is (45 min).** `bench/profile.py record` on `dfc0` and
   `1051` for both binaries; compare `change_rows` self and its callers. Add
   an observation-only counter of (calls per node, rows per call), identity-
   gated to counters equal. Verdict: kernel or call structure.
3. **Candidate (45 min).** Only if step 2 names `>= 2%` of the long band.
4. **A/A then keep A/B (60 min).** 20 repeats on the long band, 5 on the
   short; `run_bench.py --baseline-bin`; gate 6.
5. **Report (45 min).** `report2.md`, measurement README, history, dashboard,
   scoreboard, backlog if negative.

**Effort** ~5 h. Overrun: step 3 falls back to the 16-register kernel only;
never gates 1–5.

## Gates (pre-registered, in order)

1. **Correctness.** `make test-full` green (including the stub-timing fix in
   step 0); every claim accepted by `470MI check` and `provari check`;
   `tree-v2` 48/48 at `--cpu 4`; `.pvr` bytes equal on the A/B cells and the
   guard cells. A veto stops the plan.
2. **Same search.** Every A/B cell has the baseline's `found`, `mate`,
   `nodes`, `child_evals` and `expansions`. A difference stops the plan.
3. **Host.** `env.json` names the CPU map and the pin; every row's runs
   record `cpu` 4 (or `0-7`); the `-c 1` identity result is recorded as the
   pin finding, not a tree failure.
4. **Profile.** Candidate and baseline `build.json` both show 0 mismatch
   warnings and name their profile digest.
5. **A/A.** Baseline vs itself: long `|r − 1| <= 0.004`, short `<= 0.02`, at
   most 5 unstable cells. A miss resizes the repeats once (audit 11 W1).
6. **Keep.** Adopt iff the 20-repeat long band `<= 0.98`, no cell worse than
   1.01, counters identical, and the headline not worse. Below the bar, V2
   is recorded negative and V3/V4 is named next.
7. **Rows.** The re-baseline is booked whether or not V2 is kept; a kept V2
   adds its own row and re-reads the headline in the same session.

**Stop rule.** A step-2 verdict of "kernel only" ends the plan at gate 6 with
V2 negative: the 0.3% is not adopted, because the A/A band cannot resolve it.

## Owner questions

None. Direction is pre-registered: if V2 is negative, `speed` continues with
V4 (children layout) and V3 (the upstream ask) in that order, then
`proof-db` (`PD28`). Detail recorded for veto: the CPU-4 pin and the
re-baselined scoreboard.

## Risks and non-goals

The initiative's, plus: the 0.140 vs 0.093 attribution may not be
comparable, so step 2 may find nothing. No change to nodes, proofs, the
checker, the ruler's reference/set/cap, or any default flag; no x86 tuning;
no `atomic-movegen` fork.
