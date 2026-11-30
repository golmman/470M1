# Report 5 — `G8`: the child scan, and the duplicate that is not there

**Plan:** [`plan5.md`](plan5.md) (`G8`). **Session:** execution, 2026-11-30.
**Elapsed time:** ~20 min (first baseline build 19:06 UTC, last gate 19:24
UTC; the host is fast and the plan-4 tree rebuilt bit-identically). **Status:**
executed. **No adoption, no row.** The pre-registered gate 3 failed on every
route; the plan's stop rule applied. No search, data, guide or default change.

## Goal and verdict

The plan asked to classify each pseudo-legal move once — `plain`, `legal` and
`effect` — and clear `core` instructions by **≤ −2.0%**, then book one
`matched-v1` row if it did.

**Not met.** Three routes were implemented and measured on `core` at the same
callgrind command. The best is **+0.06%**; the sanctioned `EffectContext` route
is **+22.5%**, and the fused crate derivation a wishlist would ask for is
**+5.6%**. All three are tree-invariant (same counters, mates, `.pvr`), so the
loss is per-node cost, not trajectory. The plan's 44.8% is not removable
duplicate work; the finding is that `guided` plan 4's census read it as such.

## Evidence

All under [`measurements/plan5/`](measurements/plan5/README.md). One host
(`237ca30af7ae`), one session, cap 10 s, 192 MB, `N = 1`, seed 0. Baseline
`git archive HEAD` (`9e11ac4`) at `/tmp/470M1-base-plan5`, bundled binary
sha256 `ea18febc…0882` — bit-identical to guided plan 4's final tree, so the
plan-4 baseline is reproduced exactly; the guard and model counters, mates
and `.pvr` match plan4's `baseline/` on all eight cells.

| Route | `core` Ir | Delta |
| --- | ---: | ---: |
| baseline (`Mover::legal`, then `Mover::effect`) | 498,860,356 | — |
| `EffectContext::effect_and_post` + `hash_after_with(Legal)` | 611,086,634 | **+22.50%** |
| legality inside a fused `child_effect` (`/tmp` crate prototype) | 526,932,790 | **+5.63%** |
| two-pass path behind one scan + `for_each_pseudo_legal` + `plain` into `evaluate` | 499,166,986 | **+0.06%** |

Command: `valgrind --tool=callgrind <bin> prove <core FEN> --evals 200000
--guide model --memory 192 --seconds 10`, binaries built
`CARGO_PROFILE_RELEASE_DEBUG=1 --features bundled-data`. All four runs find no
win after 13,559 nodes. The EffectContext build was pinned against the
baseline on three guard and five model cells, three interleaved repeats:
counters, mates and `.pvr` sha256 identical on all 8 × 3 (`tree-pin/`).

## Gates

1. **Correctness.** `make test-full` is green on the restored tree: `fmt`,
   clippy, licence, fast and slow tests, `unsafe-feature`, veto (9/9
   accepted, control rejected). No row was booked, so there is no claim to
   checker-accept. The unadopted builds passed the scan-vs-old-path
   differential they carried.
2. **Tree invariance.** The EffectContext build kept counters, mates and
   `.pvr` bytes identical on the guard and model cells, three repeats; the
   fused prototype had identical counters on `core` at `--evals 200000`.
3. **Hot path.** **Failed, pre-registered.** No route is ≤ −2.0%; the best is
   +0.06%. Below the bar: no adoption, no row; the probe and the ceiling are
   reported here.
4. **Guard (`PD14`).** Not run: with nothing adopted there is no guard wall
   to measure. Counter and `.pvr` parity was measured instead.
5. **Row.** None. No `matched-v1` or `goal-v1` run was started.
6. **Measurement protocol.** Cap 10 s, 192 MB, `N = 1`, one host and session,
   three interleaved repeats for the tree pin; no earlier row rewritten.
7. **Scope and provenance.** The working tree is restored to `HEAD`; no
   source, data, guide, model, default, flag, set, cap, thread, tablebase,
   checker or proof-format change, no dependency or pin change. Nothing was
   copied. **No `wishlistN.md`:** a fused `child_effect`/legality derivation
   is exactly what the `/tmp` prototype measured, and it is slower; the crate
   is not the blocker, the economics are.

## Findings

- **The scan premise is false.** Per expansion (`core`, `--evals 200000`) the
  loop calls `plain` 40.6×, `legal` 79.2× and `effect` 30.0×; on
  `18985b7b1ff9`, 46.0× / 47.2× / 28.3×. `effect` is already asked only for a
  legal non-plain move. The remaining legality calls are mostly settled by
  `Mover::legal`'s quiet fast path — `quiet` plus one `tested` bit test — so a
  fused derivation replaces a fast path with a full child view.
- **`EffectContext` is a diagnostic path, not a hot-loop substitute.** It
  builds a whole child `PositionView` per move (`child_view` ≈ 39M of the
  +112M on `core`) and classifies checks the search never reads.
- **Even a perfect fuse loses.** Moving legality into
  `child_effect_with_occupancy` — the shape an upstream ask would take —
  removes the separate pass but adds an attacker query per move that
  `LegalityContext` had precomputed per node. Measured: +5.6%.
- **The only real duplicate is ≈0.06%.** `evaluate`'s second `plain` and
  `quiet` in `plain`+`legal` are the duplicates the source actually has; the
  loop refactor removes both and reads +306,630 instructions, below the
  instrument's gate.
- **The 16.03% legality share is not duplication.** It is the genuinely hard
  legality judgement (captures, king moves, in-check nodes) that every
  derivation must pay. The 28.75% child generation is the child derivation
  the search needs for its effect. The next lever is tree shape, not node
  cost. **The per-node ceiling is reached:** the existing two-pass path is
  already the cheapest of the four measured, so no scan is adopted and no row
  is booked.

## Scope changes and problems

- The plan's step 2 probe became the measured comparison of the three named
  routes (implemented, then measured); that is more decisive than a call
  count and it is what the stop rule needed.
- The plan's census attribution ("legality 16.03%", "child generation
  28.75%") is corrected above; no measurement depends on the plan's reading.
- The `/tmp` fused prototype patches a copy of `atomic-movegen` 2.11.0 to add
  `ChildEffect::is_legal`. It is a probe, is not committed, and does not
  change the pin.

## Missing tests

- Nothing adopted, so no new test remains. The scan-vs-old-path differential
  (movegen conformance cases, the seeded play-outs, the fixture sweep) was
  written and run against the unadopted builds and reverted with them; its
  readings are in `instructions.json`.

## Open parts and next steps

- The lever is the tree: the plan's reframe (grade the defender's replies
  with the network that grades the attacker's plain group) is the cheapest
  decisive experiment for plan 6 — `--grade-defences` on `deep-win` and the
  three longest-proof `strong` cells, one session; continue only if coverage
  is not worse and the common-cell geomean is `< 0.97`.
- Milestone coverage is still 19/20; `1051b3d28a27` is a tree/search
  question, and plan 4's row stands at **1.5924** (19/20).
- L1 (placement) still has no memory-neutral slot; L3 (inference cost) is the
  next node-cost lever after the tree, per the initiative's own order.

## Addendum (2026-12-01)

The 44.8% is not ours. On the same two census cells the reference pays
**48.4%** (`core`) and **44.0%** (`18985…`) in child generation plus
legality, so the share is the search's shape, not a duplicate to remove. The
only per-node gap left against the reference is the guide (35.95% vs 28.75%
on `core`), which is L3. Diagnostic, one run each: no verdict above changes,
no row is booked. Evidence:
[`measurements/plan5/reference-census/`](measurements/plan5/reference-census/README.md).
