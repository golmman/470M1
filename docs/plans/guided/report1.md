# Report 1 — the learned guide port and the first held-out reading

**Plan:** [`plan1.md`](plan1.md) (`G1`–`G7`). **Session:** execution,
2026-11-30. **Elapsed time:** ~85 min (first probe ~14:30 UTC, last row
15:54 UTC, including a final rerun after the file split). **Status:** port and measurements executed; the pre-registered
port gate **fails** on speed (expected finding), not on correctness.

## Goal and verdict

The plan asked to port provari `v0.5.0`'s provability model and pruned-SFNNv20
inference behind an opt-in `--guide model`, keep `--guide hand`
byte-identical, pin `serde_json`, add the missing driver tests, and measure a
guard row, the first `matched-v1` strong row and the first held-out reading.

**The port is done and bit-exact.** The model, the 15 features, the network's
first layer and dense stacks, the prior-centred step, the odds perturbation,
the `10^(±0.25·logit)` scale and the typed load errors are in place.
`tests/model_parity.rs` matches the pinned source's network value,
`Transformed` bytes and both sides' `predict` f32 bits on the fixed FEN set.
`--guide hand` is byte-identical to the pre-plan binary on the three guard
cells. The rows are booked; `matched-v1` strong is **3.435** (19/20), above
the plan's **1.5** port gate, so the lever beyond the port (L1/L2) is needed.

## Evidence

Everything below is under
[`measurements/plan1/`](measurements/plan1/README.md); the one host is
`237ca30af7ae` (container UTS name), one session, cap 10 s, 192 MB, `N = 1`,
3 interleaved repeats.

| Reading | Result |
| --- | --- |
| `guard/` | 3/3, geomean **0.9443** (`<= 1.05` gate holds) |
| `guard-identical/` | `nodes`, `child_evals`, `mate`, `root` and `.pvr` sha256 identical on all 3 cells |
| `instructions/` | callgrind `core` at `--evals 200000`: 299.018M / 298.500M = **+0.17%** (`<= +0.5%`) |
| `port-stop/` | `deep-win` model seed 0: **1.86 s** process wall, mate 20, both checkers accept (`< 2.5 s` gate holds) |
| `matched-model-strong/` | **19/20**, geomean **3.4348**, censored `1051b3d28a27` (bound 1.5679) |
| `matched-model-held-out/` | 5/5, geomean **3.3336**, delta **−0.1012** vs strong (gate `<= +0.15` holds) |
| `goal-model/` | 19/20, distance **3.4298**, `1051…` bound 1.5447 |

The ledger row is `docs/bench.md` (`guided plan1`, `matched-v1`, 19/20,
3.435); held-out and goal distance sit in its footnote, never in the row's
geomean. Candidate binary sha256 `4a740d95…ee4d92`; pre-plan baseline
`7f990f40…54d24`.

## Gates

1. **Provenance:** every copied file or fragment has an upstream notice and a
   `PROVENANCE.md` row (source sha256 at `b87d179`); `data/network.nnue`
   (`3d76258c…5c40b1`) and `data/model.json` (`51be8f47…31882b`) are fetched,
   digest-checked, in `.gitignore` and not committed; `make test`'s licence
   gate is green; nothing from `/tmp` is committed. The parity fixture has a
   generator under `measurements/plan1/generate_parity.py`.
2. **Correctness:** `make test-full` is green (lint, licence, all tests,
   slow tests, unsafe-feature gate, veto). Parity fixtures are bit-exact.
   Every candidate claim in strong, held-out and goal was accepted by
   `470MI check` and `provari check`; every reference proof by
   `provari check`. No disagreement.
3. **Hand:** counters, mates and `.pvr` bytes identical on the three guard
   cells; `core` instructions +0.17%; guard geomean 0.9443 (`<= 1.05`).
   `perf` exposes no hardware events in this container, so callgrind program
   totals stand in for `instructions:u`; the metric is stated in
   `measurements/plan1/instructions/results.json`.
4. **Determinism:** `tests/model_guide.rs` runs three 1-thread model searches
   at `--evals 20000`; `found`, `mate`, `nodes`, `child_evals`, `expansions`
   and `root` repeat identically. Censored 10 s cells were not used as
   counter fixtures.
5. **Port stop:** passes — see the table.
6. **Measurement:** guard passes; matched strong geomean **3.4348** is above
   the `1.5` port-failure line and coverage **19/20** is below the reference's
   20/20; held-out holds (`5/5`, `3.3336`, delta −0.1012); the nine
   `foundation`-claimed common cells remain **1.95–10.40**, all above 1.5, a
   finding. Goal distance is 3.4298 over 19 claimed cells.
7. **Scope:** opt-in only, default `hand`; no set edit, cap change, thread
   change, training or earlier row rewritten; `make test-full` green.

## Findings

- **Port closure, not speed.** With the same learned guide on both sides the
  candidate is **3.43×** the reference; the guide difference is gone but the
  per-node inference cost is large. The portable (non-SIMD) first layer and
  dense stacks are the first suspect, not the port's values: parity is
  bit-exact.
- **Coverage is one cell short.** `1051b3d28a27` is censored at 10 s; its
  bound is 1.55. The reference proves it on all three repeats.
- **Held-out does not regress.** The fixed five read 3.3336, −0.1012 from
  strong, inside the pre-registered +0.15 band and with full coverage.
- **The nine common cells are a finding.** They range from 1.95 to 10.40;
  none reaches the 1.5 line. No cell was re-selected or capped differently.
- **Goal distance is 3.4298.** The goal reference (3-4-5 tablebases) finds
  20/20; the candidate finds 19/20, with `1051b3d28a27` censored (bound
  1.5447).

## Scope changes and problems

- None to the bench set, cap, memory, `N`, proof format or checker.
- One implementation choice: the `--json` data digests use a small
  dependency-free SHA-256 (`src/app/digest.rs`) instead of adding a crate;
  known vectors pin it. No new dependency was added.
- The network is loaded once at the edge and is not counted in the 192 MB
  search budget; hash computation is part of the process wall in `--json`
  rows and is stated here as a blind spot.
- `perf` could not count `instructions:u`; callgrind totals are the
  substitute. SIMD kernels were not ported (portable only), which is a
  deliberate scope choice but plausibly dominates the 3.43× wall.

## Open parts and next steps

- **L1 (cheapest):** count expansions against distinct expanded positions on
  `core` and `deep-win`; if the ratio is `< 1.2`, drop L1 before coding.
  Otherwise memoise the position-pure network term at the table entry and
  re-run the guard, strong and held-out rows.
- **L2:** try `--guide model --grade` on `deep-win` and strong; continue only
  if coverage is not worse and the common-cell geomean falls.
- **L3:** profile the model step and the portable first layer; consider the
  SIMD kernels only after parity, with their own guard row.
- No default change; the model stays opt-in until a passed stack gate. The
  initiative remains open; plan2 should be the L1/L2 experiment, not a
  re-selection or a cap change.
