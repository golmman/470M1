# Report 8 — V7 profile refresh (negative at the bar)

**Plan:** [plan8](plan8.md). **Session:** execution, 2026-12-16.
**Elapsed time:** ~1 h 40 min (preflight 20 min, profile and builds 15,
host re-read 15, A/A and A/B 30, guard/defaults/proofs 10, gates and docs the
rest). The plan's 2.5 h negative estimate held.
**Status:** executed; **V7 refresh negative at gate 5**. `pgo/` untouched,
no ledger row.

## Owner summary

1. **Did it work?** No. The refreshed profile cuts the long band by about
   4.9%, but misses the required 5.0% bar by 0.1 points, so the committed
   profile stays.
2. **Where are we?** On this host's re-read the baseline is **0.790x**
   provari's time on one thread (booked 0.735x was plan 6 on the older
   host), goal **0.240x**, guard **1.03x**; targets are below 1.0, 0.5 and
   1.05. Re-baselined: previous host -> this host.
3. **Surprise.** The refresh is worth 0.9512, just above the bar rather than
   the expected 0.90–0.95; the stale profile's 49 warnings cost little here,
   and the pre-registered bar still keeps the old profile.
4. **Needed from you.** Nothing. Commit the measurement evidence and docs if
   wanted (Detail); no Direction question remains. If you say nothing, the
   openings initiative is next.
5. **Next.** No profile, row or score changed. The proof database is closed;
   the next milestone is the openings line (`nf3-d6`).

## Goal and verdict

Goal: replace the committed profile with one trained on the current tree
after proofdb closure, keeping the search unchanged, only if the long band
is `<= 0.95` and the headline does not regress; otherwise record the refresh
negative and leave `pgo/` untouched.

**Not kept.** Gate 5's long-band bar missed: the 12-cell × 20-repeat A/B
reads **0.95119**, above the pre-registered **0.95** ceiling by 0.00119.
Every other clause is green: all 12 cells are better (worst 0.95763), every
counter and `.pvr` byte is identical, short is 0.92250 (`<= 1.05`), guard
candidate/old is 0.92797 (`<= 1.02`), and defaults candidate/old is 0.9539
(`<= 1.02`) with 0 stalls on both sides. By the stop rule the refresh is
negative: `pgo/` is untouched and no ledger row is booked.

## Results

Evidence: [`measurements/plan8/`](measurements/plan8/README.md); gates in
[`gates.json`](measurements/plan8/gates.json).

| Reading | Value | Evidence |
| --- | ---: | --- |
| Host / pin | `2dfe37a03b4b`, CPU 4; HEAD `495a6060` | [`env.json`](measurements/plan8/env.json) |
| Preflight | `make test-full` green, differential 0/0, `make release` `065cf6d2…`, `tree-v2` **48/48** | [`builds/preflight.json`](measurements/plan8/builds/preflight.json) |
| Baseline / candidate | `065cf6d2…` / `0eb4443d…` | [`builds/`](measurements/plan8/builds/) |
| Stale profile | `72a4722e…`, baseline 49 mismatch warnings | [`builds/base.json`](measurements/plan8/builds/base.json) |
| Fresh profile | `805dbb6b…`, 10 runs/10 `.profraw`, train `c110f844…`, 0 warnings | [`builds/trained-profile.json`](measurements/plan8/builds/trained-profile.json) |
| Identity, base / cand | **48/48 / 48/48** at CPU 4 | [`identity/`](measurements/plan8/identity/) |
| A/A long, 20 repeats | **1.00048**, max \|r−1\| 0.00048 | [`aa/long.json`](measurements/plan8/aa/long.json) |
| A/A short, 5 then 20 | 1.0278 then 1.0479 (recorded) | [`aa/`](measurements/plan8/aa/) |
| **A/B long, 20 repeats** | **0.95119**, worst 0.95763 (`8896`) | [`ab/long.json`](measurements/plan8/ab/long.json) |
| A/B short, 5 repeats | 0.92250 | [`ab/short.json`](measurements/plan8/ab/short.json) |
| Guard candidate/old | 0.92797 | [`guard/cand-vs-base.json`](measurements/plan8/guard/cand-vs-base.json) |
| Guard candidate/provari, 5 repeats | 0.93196 | [`guard/cand-vs-provari.json`](measurements/plan8/guard/cand-vs-provari.json) |
| Defaults candidate/old, `0-7` | 0.9539, 0 stalls both (11/24 claimed) | [`threaded/`](measurements/plan8/threaded/summary.json) |
| Headline baseline, re-read | **0.7904** (17/20) | [`rebased/goal-strong-old`](measurements/plan8/rebased/goal-strong-old/summary.json) |
| Guard baseline, re-read | **1.0262** (3/3) | [`rebased/guard-old`](measurements/plan8/rebased/guard-old/summary.json) |
| Goal baseline, re-read | **0.2397** (16/24) | [`rebased/best-strong-old`](measurements/plan8/rebased/best-strong-old/summary.json) |

- **Correctness.** `make test-full` green; full differential 0/0 with EP
  87/0/0; `tree-v2` **48/48** for release, baseline and candidate; all 18
  distinct proof cells (12 long, 4 short, guard; `db6a` shared) have equal
  `.pvr` bytes and identical counters, and both `470MI check` and
  `provari check` accept every proof; every row and threaded claim is
  accepted ([`proofs.json`](measurements/plan8/proofs.json),
  [`claims.json`](measurements/plan8/claims.json)).
- **Why it misses.** The fresh profile is a real per-node gain with an
  unchanged tree (every counter and proof byte identical), but its 4.88%
  long-band cut is just short of the 5% keep bar. The short, guard and
  defaults diagnostics all point the same way (0.92 / 0.93 / 0.95), yet the
  pre-registered long band alone decides and it is above 0.95.
- **Host re-baseline.** The plan's comparison host was `0aa5dec9aa8f`
  (plan 6: 0.7345 / 0.2354 / 0.9396). This host's same-binary re-read is
  0.7904 / 0.2397 / 1.0262; all three remain below their targets. No row is
  booked for the re-read.

## Scope changes

- **None in product code.** No source file changed; `pgo/` is untouched
  (`aarch64.profdata` still `72a4722e…`, provenance pair unchanged). No
  ledger, scoreboard or pin row was added because the refresh is negative.
- **Gate 3 wording (Detail).** The plan says both `build.json`s show 0
  mismatch warnings, but its own baseline uses the committed stale profile,
  which report 6 and the plan's probe table record as printing 49 mismatch
  warnings (and our baseline build confirms 49). The refreshed candidate
  build is gated at 0 warnings; the baseline's 49 are recorded as the
  stale-profile diagnostic rather than a stop. This is a wording conflict in
  the plan, not a product change.
- **A/B tool (Detail).** The band A/B used `bench/ab.py` on the 12+4 cell
  list, as in plans 4 and 6; `run_bench.py --baseline-bin` has no
  cell-subset flag. The keep rule and bars are unchanged.

## Problems and open parts

- The refresh lands at 0.95119, just above the 0.95 bar; the rule keeps the
  stale profile. A future retry would need a new pre-registered bar or a
  changed profile/training design, not a silent reinterpretation here.
- The 49 mismatch warnings in the baseline build are expected from the
  documented stale profile, but they do make the plan's "both 0 warnings"
  gate impossible as written; the report records the conflict.
- The short band is unstable on this host (A/A 1.0479 after resize) and
  carries no factor.
- One host and CPU family; no PMU; no census attribution was needed since no
  code changed.

## Missing tests

- None added: no product code changed and the candidate was not adopted.
- No x86 retrain or second host; the profile stays per CPU family as before.

## Next steps

1. **Openings initiative (`nf3-d6`)**, the next milestone after `proofdb`
   closure.
2. **Owner commit** of the plan 8 measurement evidence and docs if wanted.
3. A profile-refresh retry is not proposed here; it would need a new plan
   with its own pre-registered bar.
