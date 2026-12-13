# Report 5 — V3: the `atomic-movegen` ask

**Plan:** [plan5](plan5.md). **Session:** execution, 2026-12-13.
**Elapsed time:** ~2.5 h (preflight 15 min, probe build and profile 35,
census and prototype 60, wishlist and docs the rest).
**Status:** executed; **V3 closes with one measured ask**. Gates 1, 2, 4, 5
and 6 pass; gate 3 is a recorded miss. No ledger row, no product change.

## Owner summary

1. **Did it work?** Yes: V3 found one measured `atomic-movegen` ask and filed
   it; no product number moved.
2. **Where are we?** Headline **0.755x** on one thread, goal **0.240x** with
   all cores, guard **0.955x**; unchanged, and all three are at or below
   target.
3. **Surprise.** A debug-info build of the release tree cannot reproduce the
   profile-guided binary here (it is **10.5%** slower), so the sampled re-read
   is symbol-only; the inlined crate costs were measured with callgrind
   instead.
4. **Needed from you.** Direction: integrate the ask by an owner-triggered
   `M7` plan now, or after `proof-db`? Recommendation: after `proof-db`; the
   expected gain is small and `proof-db` is the next milestone.
5. **Next.** `proof-db`; a cheap `V8` profile train-list A/B is proposed
   beside it.

## Goal and verdict

Goal: name the `atomic-movegen` costs the refreshed binary shows on the long
band, set a measured per-call target for a castling-rights fast path, and file
`wishlist4.md`; no product source, pin, profile or row change.

Met. The release binary's symbol-only profile sees only **0.67%** of self time
in `atomic_movegen::*` because the hot crate functions are inlined into our
frames. The callgrind census separates them: `castling_rights_after` is
**18.32** instructions per call at **13.26** calls per node, and
`child_effect_with_occupancy` is **35.48** at **81.20** calls per node. A local
prototype of the proposed rights fast path removes the out-of-line helper
(inlined), lowers the effect call to **30.61** instructions on the no-PGO
debug builds, and lowers the two functions' instructions by **13.84%** with
identical nodes. `W11` is filed in
[`../movegen/wishlist4.md`](../movegen/wishlist4.md).

## Results

Evidence: [`measurements/plan5/`](measurements/plan5/README.md); commands in
`readings.sh`, gates in `gates.json`.

| Reading | Value | Evidence |
| --- | ---: | --- |
| Host / pin | `0aa5dec9aa8f`, 8 CPUs, 16 KB pages; CPU 4 | `env.json` |
| Release digest | `01343361…fd2c32`, 0 warnings | `builds/release.json` |
| Profile | `52cd23a5…`, commit `483b30e` | `builds/release.json` |
| Identity, release / probe | **48/48 / 48/48** at CPU 4 | `identity/` |
| Proofs, 3 probe cells | counters and `.pvr` bytes equal; 3/3 accepted by both checkers | `proofs.json` |
| Probe build wall vs release | **1.1052** (gate 3 bar 0.004) | `builds/probe-ab.json` |
| Probe build counters | identical on all 3 cells; 0 mismatch warnings | `builds/probe.json` |
| Symbol-only profile, `atomic_movegen::*` self | **0.67%** aggregate (`dfc0` 0.59, `1051` 0.64, `db6a` 1.03) | `profile/symbols.json` |
| `castling_rights_after` | **18.32** Ir/call, **13.26** calls/node | `census/census.json` |
| `child_effect_with_occupancy` | **35.48** Ir/call, **81.20** calls/node | `census/census.json` |
| Census reproduction | **0.0%** on both facts, two passes | `census/census.json` |
| `dfc0` share | castling **1.16%**, child effect **11.10%** of instructions | `census/prototype.json` |
| Prototype: castling | inlined, no out-of-line call | `census/census-prototype-fast.json` |
| Prototype: effect call | **33.15 -> 30.61** Ir/call (no-PGO current -> fast) | `census/prototype.json` |
| Prototype: two functions | **235.67M -> 203.06M** Ir, **-13.84%**, same nodes | `census/prototype.json` |
| Crate tests on the prototype | **196 passed** | `census/prototype.json` |

- **Gate 1 (correctness).** `make test-full` green; `tree-v2` 48/48 for the
  release and the probe binary; the three probe proofs are byte-equal and
  accepted by `470MI check` and `provari check`.
- **Gate 2 (same search).** `found`, `mate`, `nodes`, `child_evals` and
  `expansions` are identical on all three probe cells; `.pvr` bytes equal.
- **Gate 3 (probe build): miss.** The debug-info copy has identical counters,
  zero mismatch warnings and the committed profile digest, but its wall is
  **1.1052** of the release binary, not within 0.004. The profile-guided
  codegen is not effective with debug info on this toolchain; the sampled
  re-read is therefore symbol-only on the release binary and the blind spot is
  recorded. The callgrind census on the debug copy remains exact for
  instructions and calls.
- **Gate 4 (census).** Both facts have per-call counts and calls per node; the
  two passes are identical (0.0% difference, bar 1%). `dfc0` gives the share
  on the node time: castling 1.16%, effect 11.10% of instructions.
- **Gate 5 (ask rule).** `W11` passes: it is `atomic_movegen::*`, has a
  measured cost (18.32 per call, 13.26 per node, 1.16% of `dfc0`), and a
  cheaper shape with no semantic change is measured. No second item:
  `is_pseudo_legal` is 0.34% aggregate (0.64% on `db6a`) but has no measured
  cheaper shape; `legal_in` is 0.22%, below the 0.3% bar. The list has one
  item, not three padded ones.
- **Gate 6 (deliverable).** `wishlist4.md` states the measured cost, target,
  acceptance, priority and decisive experiment, and says it is a request, not
  a plan. `git diff` outside `docs/` is empty; the pin, `PROVENANCE.md` and
  `pgo/` are untouched; no ledger row.

## Scope changes

- **`HEAD` is the docs commit (Detail).** The plan names `6c00f47`; the owner
  committed the plan as `8189b0c`, docs-only. `git archive HEAD` is the
  measured tree and `make release` still reproduces `01343361…`.
- **Probe build gate miss (Detail).** The plan assumed a debug-info copy with
  the committed profile would time like the release binary. It does not on
  this toolchain (1.1052); the plan's fallback is followed: the sampled
  profile is symbol-only on the release binary and the blind spot is recorded.
  The census uses the debug copy, where instructions and calls are exact.
- **Prototype is local (Detail).** The fast-path measurement is a `/tmp` copy
  of `atomic-movegen` 2.11.0 with the patch in `census/fast.patch`; it is
  evidence for the target, not product source. The crate's 196 unit tests
  pass. No prover-side diagnostic code is committed (`MD5`).
- **No ledger row (Detail).** The plan moves no product number and changes no
  search, proof or configuration. It is a measurement and a request, not a
  row.

## Problems and open parts

- The debug-info build's wall miss means the sampled profile cannot attribute
  the inlined crate fragments on this toolchain. The callgrind census is the
  substitute; it counts instructions, not time, and runs on a no-PGO debug
  build for the prototype comparison.
- The prototype's `child_effect_with_occupancy` call count moved 81.20 ->
  82.60 per node when the helper was inlined; nodes were identical. The
  per-call figures are diagnostics, not a wall claim.
- The expected wall gain is small (~0.3–1.0% of the long band). The ask is
  filed with a measured instruction target; its wall value is decided by the
  owner-triggered integration plan, not here.
- One host, one CPU family, no PMU.

## Missing tests

- No whole-binary long-band A/B of the prototype: the plan is an ask, not an
  integration. That A/B belongs to the `M7` plan.
- No x86 profile or x86 per-call census.
- No second host for the ten-FEN census.

## Next steps

1. **`proof-db`** (`PD28`), the next milestone.
2. **`V8` — pin `--threads` in `pgo/train.json`.** A cheap profile train-list
   A/B, expected 0–0.5%; proposed after this report, not part of plan 5.
3. **`W11` integration** only by an owner-triggered `M7` plan/report with the
   pin and `PROVENANCE.md` update and a same-session row.
