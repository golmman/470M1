# Plan 2 — T2: adopt `EF_B`

**Item:** T2 ([initiative](initiative.md)), report 1 next step 1
([report1](report1.md)). **Session:** plan 2026-12-09, HEAD `46d39ff`.
**Status:** executed; `EF_B` 8 adopted after 16 failed gate 6 ([report2](report2.md)). **Report:** `report2.md`; evidence in `measurements/plan2/`.

## Goal

Ship T1's lever as the compiled default, at 8 or at a larger value that
beats 8 on fresh seeds, if it lowers the single-thread score with
`470MI` defaults; read every ruler of the done definition.

**Readback.** Goal: the fastest win prover, twice as fast as provari at its
best (0.207x here, met). Headline: **0.887x** provari's time on one thread
(8-core VM); the long positions read 1.047 = nodes 1.080 × time per node
0.972. This plan cuts the nodes and should bring the headline to ~0.80.

**Owner answers.** Question 16 (Direction): yes, by the kickoff.

**Expected.**
- Value: 8 kept, ~60%; 10–16 beats it, ~40% (T1's trend was monotone).
- Keep A/B, new vs today's program: long ~0.85 (0.78–0.95), short
  ~0.99, strong ~0.91. Seed 0 was never tuned on; tie luck alone gives
  the long band a standard error of ~0.06.
- Headline **~0.80** (0.76–0.86); goal score ~0.19–0.21; held-out
  0.75–0.95 (unseen); guard 0.72–0.88 (the hand guide reads `EF_B` too,
  never probed). Adoption ~80% likely.

## Probes (read-only, 2026-12-09)

| Fact | Value |
| --- | --- |
| Host | `930c8996c999`, plan 1's: 8 CPUs, cgroup 8 GiB |
| Binaries | `pgo` `657ec343…` (today's product, `make release` at HEAD), `tune` `d935450e…` (plan 1's scratch), `close` `a7844942…` |
| Patch | `tune.patch` applies to HEAD; HEAD changed no product code since `ff4447c` |
| `EF_B` reach | `scale` in `dfpn/numbers.rs`: the model path multiplies fresh attacker proof numbers and fresh defender disproof numbers by (1 + `EF_B`) × the model factor; steps 0 and 2 and the hand guide use EF-PN's formula |
| Pinned counters | none in `cargo test` (`bench_cells` repeats its own); `tree-v1` and the A/B pin them |

## Design (Detail, recorded)

1. **Base** is today's product, `pgo`, not `close`: the done definition's
   "same session's `close` reading" meant the shipped program, which is
   now the profile-guided build. A direct A/B against it replaces a second
   ruler row.
2. **Value pick.** Plan 1's `tune` binary and cells, `sweep.py` as plan 1
   ran it (`--seconds 40 --memory 192 --threads 1`, base 280M, arms at
   3 × base evals). Arms `EF_B` = 8, 10, 12, 16. Long pairs are plan 1's
   (fixed by its selection base), a lost run counts 3.
3. **Tool** (`PD22`: plan 1's `decide.py` is a one-off; a second use makes
   a tool). `bench/sweep_score.py DIR [--long-from DIR]`: per arm, the
   geomean of arm/base nodes over long pairs, per group and short, lost
   runs, lost cells; JSON out, no verdict. Stub tests in `test_tools.py`
   check it against `decide.py` on plan 1's two sweeps; a README row.
4. **Code.** `const EF_B` = the picked value; its doc comment says `tune`
   fitted it and the other constants are provari's. One unit test in
   `numbers.rs`: `scale` at step 1.0 (model path, logit 0) turns a fresh
   attacker proof number 4 into 4 × (1 + `EF_B`). Nothing else in
   `crates/` or `src/`.
5. **Build.** `make pgo` (the stale-profile rule: `dfpn/` changed), then
   `make release` → `ef`. Both `pgo/aarch64.*` files are rewritten.
6. **Golden.** `identity.py --write bench/golden/tree-v2.json` from `ef`;
   `tree-v1` stays as history. `bench/README.md` and the `speed`
   initiative's same-search gate name `tree-v2`.
7. **Readings script.** `measurements/plan2/readings.sh` copies `speed`
   plan 1's `env`, `aa`, `ab`, `guard`, `threaded`, `rows` steps with
   `pgo` as base and `ef` as candidate. Shape: long cells 5 repeats, the 7
   short ones 20, `--claim`, `taskset -c 1`, one process at a time.
8. **If not kept,** the code edit is undone by hand and `pgo/` restored
   with `git show HEAD:…`; `tree-v2` is not written.

## Steps

0. **Preflight (15 min).** `env.json` (`PD19`); `make test`; `pgo` and
   `tune` digests as probed, else rebuilt (`make release` at HEAD;
   `build_bin.sh tune HEAD tune.patch`, gate 3's identity decides).
1. **Tool (40 min).** Design 3.
2. **Value pick (30 min).** Seeds 7–9: base + four arms on S + U; gate 2.
   Seeds 10–12 only if gate 2 asks.
3. **Code and build (30 min).** Design 4–5; `make test`; gate 3.
4. **Golden (10 min).** Design 6; gate 4.
5. **A/A (15 min).** `pgo` vs `pgo`, goal-v1 strong; gate 5.
6. **Keep A/B (30 min).** `pgo` vs `ef`, same shape; the hand guard pair;
   the threaded pair (`best-v1` strong, defaults, 5 repeats); gate 6.
7. **Rows (40 min, only if kept).** Gate 7; `stress.py`, defaults, the 29
   `best-v1` cells × 3.
8. **Report (40 min).** `report2.md`, measurement README, history, status,
   dashboard, scoreboard, ledger row.

## Gates (pre-registered, in order)

1. **Correctness.** `make test-full` green with `ef` in place; every claim
   and stress proof of steps 5–7 accepted by `470MI check` and `provari
   check`. A veto stops the plan and goes to the owner.
2. **Value.** Seeds 7–9: if `EF_B` 8 scores above 1.00, stop and report
   (T1's gain did not repeat). Let v be the lowest-scoring arm. Adopt 8
   unless v ≠ 8 and score(v) ≤ score(8) − 0.03; then seeds 10–12 (base,
   8, v) and adopt v iff score(v) ≤ score(8) − 0.02 there, U(v) ≤ 1.00 and
   at most one lost cell; else 8. A neutral v passes both ~1 in 25.
3. **Build.** `git diff` in `crates/`: the constant, its comment, the test.
   `build.json` `pgo_mismatch_warnings` 0. `TUNE_EF_B=<value>` on `tune`
   gives `ef`'s counters on all 48 `tree-v2` searches (the shipped code is
   the probed arm).
4. **Tree.** `ef` mismatches `tree-v1` (the change is live); `--expect
   tree-v2` 48/48 on a second run; `--repeat` on the guard cells identical.
5. **Host resolution** (audit 11 W1). A/A strong and long `|r − 1| ≤ 0.01`,
   short `≤ 0.02`, at most 5 unstable cells. A miss: one resize to 20
   repeats everywhere, else no A/B on this host, a negative result.
6. **Keep.** Adopt iff `ef`/`pgo` strong-20 `≤ 0.97`, long `≤ 0.95`, short
   `≤ 1.05`, coverage 20/20; threaded `≤ 1.02` with `18985` read apart and
   no more stalls than `pgo`. The hand pair is a diagnostic: gate 7's
   guard decides.
7. **Rows.** `goal-v1` strong vs `m1t`, `--threads 1`, 3 repeats: coverage
   `≥` the reference's; held-out `≤` strong + 0.15; guard `≤ 1.05`; goal
   score `best-v1` defaults `≤ 0.5`, 5 repeats, `18985` apart, then its
   held-out. The report gives the long band's nodes × time per node, proof
   length beside the reference's mate, and `3004`, `d5fc`, `ca6a` apart
   (T1's three risers).

**Effort** ~4 h. Overrun: drop seeds 10–12 (adopt 8) and the threaded
pair to 3 repeats; never gates 1–7.

## Owner question

None. Recorded for veto: the base is today's program (design 1); the value
may exceed 8 by gate 2; the golden becomes `tree-v2`.

## Risks and non-goals

The initiative's, plus: seed 0 and the held-out cells meet `EF_B` here
for the first time; the hand guide's trees were never probed; one host,
x86 unread. Interactions with the other nine constants and values past
16 are T3's. Blind spot: on the model path `EF_B` is a uniform (1 +
`EF_B`) weight on fresh numbers against explored ones; the real lever may
be that ratio, which a later formulation could fit on its own.
