# Report 6 — V3 integration: `atomic-movegen` 2.11.1 (`W11`)

**Plan:** [plan6](plan6.md). **Session:** execution, 2026-12-13/14.
**Elapsed time:** ~2 h 50 min (preflight 20 min, pin and tests 25, profile
and builds 15, A/A 28, A/B 27, census 5, guard/defaults 10, rows 35, docs and
gates the rest). The plan's ~6 h estimate was generous.
**Status:** executed; **2.11.1 adopted as a speed win**. Gates 1–9 pass. A
ledger row is booked.

## Owner summary

1. **Did it work?** Yes. The castling-rights patch is adopted: the long band
   is **0.9909**, the two crate functions' instructions fall **14.0%**, and
   every one-thread counter and proof byte is unchanged.
2. **Where are we?** Headline **0.735x** provari's time on one thread (was
   0.755x; target below 1.0), goal **0.235x** with all cores (was 0.240x;
   target 0.5), guard **0.940x** (was 0.955x; target 1.05). All three are
   below target.
3. **Surprise.** The gain is at the top of the estimate and the goal number
   rose slightly although the binary is not slower: the new row claims two
   more cells, and on the 15 common cells it is 0.9995 of the old.
4. **Needed from you.** Commit the pin tree and the fresh profile (Detail).
   No Direction question remains: the pre-registered adopt-on-neutral
   question is answered by the measurement, which **is** a speed win (0.9909,
   bar 0.995). If you say nothing, `proof-db` is next.
5. **Next.** `proof-db`. Commit the pin tree and the fresh profile; `W11`
   stays open upstream only for its missed absolute child-effect target.

## Goal and verdict

Goal: pin and adopt `atomic-movegen` 2.11.1, the wishlist-4 castling-rights
fast path, with the search unchanged; retrain the profile because the pin
changes hot crate code; keep only if the mechanism gate passes and the long
band is not worse.

Met, and adopted as a speed win. The A/B long band is **0.99094** (12/12
cells better, worst 0.99353), every counter and `.pvr` byte is identical, the
census falls **14.01%** with the helper inlined, and the fresh profile
reproduces the measured binary. Headline **0.7345**, goal **0.2354**, guard
**0.9396**.

## Results

Evidence: [`measurements/plan6/`](measurements/plan6/README.md); commands in
`readings.sh`, gates in `gates.json`.

| Reading | Value | Evidence |
| --- | ---: | --- |
| Pin | **2.11.1**, `12099e6e…`, checksum `0052e1fa…`, MIT | `builds/` |
| Baseline / candidate | `01343361…` / `4a5d7e5b…`, 0 warnings | `builds/base.json`, `builds/cand.json` |
| Fresh profile | `72a4722e…`, 10 runs, train `c110f844…` | `builds/trained-profile.json` |
| Identity, base / cand | **48/48 / 48/48** at CPU 4 | `identity/` |
| A/A long, 20 repeats | **1.00052**, max \|r−1\| 0.00052 | `aa/long.json` |
| A/A short, 5 then 20 | 1.1751 then 1.0756 (recorded) | `aa/short*.json` |
| **A/B long, 20 repeats** | **0.99094**, worst cell 0.99353 | `ab/long.json` |
| A/B short, 5 repeats | 0.8964 | `ab/short.json` |
| Guard candidate/old | 0.9880 | `guard/cand-vs-base.json` |
| Guard candidate/provari, 5 repeats | 0.9306 | `guard/cand-vs-provari.json` |
| Defaults candidate/old, `0-7` | 0.9881, 0 stalls both | `threaded/` |
| Census: castling | **inlined, no call** (was 18.32 Ir/call) | `census/cand.json` |
| Census: child effect | 33.15 -> **30.55** Ir/call (target ≤31) | `census/cand.json` |
| Census: two functions | 235.67M -> **202.66M** (**-14.01%**) | `census/` |
| **Headline, old / new** | **0.7442 / 0.7345** (18/20 each) | `rows/goal-strong-*` |
| Headline, 18 common cells | 0.7442 -> 0.7345 (**0.9870**) | same |
| Headline long band | 0.8429 -> 0.8350 = nodes 0.878 × time/node **0.9684 -> 0.9594** | same |
| Held-out, new | **0.8832** (4/5; bar 0.8845) | `rows/goal-held-out-new` |
| **Goal score, old / new** | **0.2326** (15/24) / **0.2354** (17/24) | `rows/best-strong-*` |
| Goal score, 15 common cells | 0.2326 -> 0.2324 (**0.9995**) | same |
| Guard row, 3 repeats | **0.9396** (`1eb8` 1.0656, `core` 0.9024, `db6a` 0.8626) | `guard/row/` |
| Product build | `make release` reproduces `4a5d7e5b…`, 0 warnings | `builds/release-adopted.json` |

- **Correctness.** `make test-full` green; the full differential is 0/0 with
  EP 87/0/0; `tree-v2` 48/48 for both binaries; 18/18 A/B and guard `.pvr`
  files are byte-equal and accepted by `470MI check` and `provari check`;
  every row's claims are accepted (`claims.json`). `make unsafe-feature`
  runs the pinned crate's own suite in the shipped feature shape and passes.
- **Why it wins.** The A/B long band is 0.9909 with identical counters, so the
  gain is per-node time, not a smaller tree. The census isolates the release:
  the helper is inlined and the two functions' instructions fall 14.01% with
  the same 80,304 nodes. The headline long band's node ratio is unchanged
  (0.878) and its time per node falls 0.9684 -> 0.9594.
- **Coverage moves the goal number.** The new goal row claims 17 cells, not
  15; the two joined cells are `4445` and `ae87`. On the 15 cells both rows
  claim the new binary is 0.9995 of the old, so the headline's small rise from
  0.2326 to 0.2354 is coverage, not a slowdown. The headline claims the same
  18 cells in both rows and reads 0.9870 on them.
- **Session drift.** Plan 4 booked 0.7551 / 0.2404 / 0.9549. This session's
  old rows read 0.7442 / 0.2326 / 0.9549 (the guard diagnostic reads 0.9396
  at 5 repeats). The booked comparison is the same-session one.

## Scope changes

- **Pin commit is in a scratch clone (Detail).** Agents do not commit
  (`PD8`), and `pgo_train.sh` needs a clean pinned tree, so the pin was
  committed at `/tmp/470M1-plan6-pin` (`4604d5b`, parent `afd3509`). The
  product worktree holds the same six files uncommitted. The candidate built
  from the product worktree is byte-identical to the scratch build
  (`4a5d7e5b…`), so the profile applies; the owner's commit will have a
  different hash but the same tree.
- **A/B band uses `ab.py` (Detail).** The plan names
  `run_bench.py --side cand --baseline-bin` for the 12+4 band cells, but that
  driver has no cell-subset flag. The band was measured with `bench/ab.py`,
  plan 4's pattern; the keep rule and bands are unchanged.
- **Census script is a one-off (Detail).** `bench/profile.py` aggregates by
  source area, not per symbol, so plan 5's per-call census shape is reused in
  `measurements/plan6/census.py` (`PD22`). It treats two zero-call passes as
  reproduced, which is the inlined-helper case.
- **Short A/A missed after one resize (Detail).** 1.1751 at 5 repeats,
  1.0756 at 20. The plan says the short band is recorded and cannot carry a
  factor; the long A/A passes.
- **Preflight release digest (Detail).** `make release` reproduced
  `01343361…` before the pin. A later `cargo test --release` rebuilt
  `target/release/470MI`; the preflight record keeps the pre-pin digest, and
  the adopted build was re-measured after the profile copy.

## Problems and open parts

- The profile's `source.commit` names the scratch pinned commit, not the
  product repo HEAD. The trained tree is byte-identical (proved by the
  matching candidate digest), but after the owner commits the pin the
  provenance hash will differ; a later re-train is the clean fix if the owner
  wants the hash to match.
- The short band is unstable on this host (A/A 1.0756 at 20 repeats), so the
  A/B short 0.8964 is a diagnostic, not a factor.
- The goal score's headline rises slightly on coverage. The common-cell
  reading is the lever's own number (0.9995), and the long band is neutral
  there because the threaded row mixes short and mid cells.
- One host, one CPU family, no PMU; the census counts instructions, not time.

## Missing tests

- No x86 profile, census or A/B.
- No second host for the ten-FEN census.
- No re-read of the pinned tree's profile after the owner's commit (the
  profile is trained on the identical tree, not on the commit object).

## Next steps

1. **`proof-db`** (`PD27`, `PD28`), the next milestone.
2. **Owner commit** of the pin tree and the fresh `pgo/` pair.
3. **`V8` — pin `--threads` in `pgo/train.json`**, still a cheap profile
   train-list A/B; not part of this plan.
