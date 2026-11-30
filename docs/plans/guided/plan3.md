# Plan 3 — G8: the first lever past the port — grade, after the memo census

**Item:** G8. **Session:** plan 2026-11-30 → execution. **Status:** executed
2026-11-30; L2 gate missed, no row. **Report:** [`report3.md`](report3.md).

## Goal

Decide and execute the next lever after the bit-exact model port: first the
L1 census (is re-expansion frequent enough to memoise?), then L2
(`--guide model --grade`, the network ordering the delayed plain-move group).
Keep `--guide hand` byte-identical and `--guide model` ungraded by default.
Book **one** `matched-v1` row for the lever adopted, or none if both fail.
State the inference share for plan 4. The plan 1 gap is
**3.4348** (19/20); a material cut is a result, not a milestone claim.

## Probes (read-only, 2026-11-30, HEAD `9af5312`)

| Fact | Value |
| --- | --- |
| Baseline | plan 2 binary `dd99f0f2…5065b`; plan 1: 3.4348, held-out 3.3336, guard 0.9443 |
| Grade status | `Model::grades()` is parsed and unused; the published model says `"grade": false` |
| Grade source | provari `b87d179` `src/dfpn/atomic.rs`: `GRADED/UNGRADED = 3`, `grade()` 790–849; `update_quiet`, `transform_for`, `output_for` ported |
| L1 placement | `Slot` 16 B in 64 B `Cluster`; no free ≈12 B. A memo must be memory-neutral or it moves the tree |
| File budget | `dfpn/guide.rs` 10,148 B non-test; touching it forces a split (`PD14`) |
| Driver | `--candidate-*` flags exist; no grade; `--baseline-bin` shares argv |
| Defaults | model is opt-in; the model file's `grade` is false; hand is untouched |

## Steps

1. **Baseline.** `git archive HEAD` to `/tmp/470M1-base-plan3`, release
   build, sha256; guard counters and `.pvr`; `core`/`deep-win` model counters
   and `.pvr`. A mismatch with plan 2 stops the plan and is reported.
2. **L1 census (no implementation yet).** A temporary instrumented build
   (reverted, not committed) counts `expansions`, distinct expanded hashes and
   distinct `(hash, remaining)` on `core`, `deep-win` and three strong model
   cells. Test whether a hash-tagged ≈12 B memo (net value plus both layer
   dots) fits without changing the 192 MB split or table geometry. Report the
   ratio.
3. **L2 port.** Split `ModelGuide` out of `dfpn/guide.rs` into
   `dfpn/model_guide.rs`; add `Guide::grade` (default no-op) and the body: the
   best `GRADED` plain moves by the network after each quiet move, the rest at
   `UNGRADED` times their proof number. `Hand`/`NoGuide` stay no-ops. Add
   `--grade`/`[prove] grade`, driver `--candidate-grade` (candidate side only,
   so an old binary is the ungraded baseline) and `grade` in `--json`. Default:
   the model file decides; the published model stays ungraded.
4. **L2 experiment.** Same session, `N = 1`, 10 s, 192 MB, three interleaved
   repeats: old binary (`model`, ungraded) against new binary (`model
   --grade`) on `strong`, then `deep-win`; record proof length beside the
   same-session reference mate. If gate 4 holds, run the `matched-v1` row
   against provari `--guide model --threads 1`, then the fixed held-out five
   after strong, with claims.
5. **L1 only if L2 fails.** If gate 3 passed and L2 failed, add the memo as an
   internal model-guide cache, gated on identical counters, mates and `.pvr`
   (`core`, `deep-win`, three strong cells) and a same-session wall win
   `<= 0.97`; otherwise drop it with a finding.
6. **L3 profile (diagnostic).** Callgrind on `core` at fixed
   `--evals 200000`, `--guide model`: apportion instructions among search,
   first layer, transform, dense stacks, layer dots and the model step. State
   the blind spot (instructions, not cache misses or wall).

7. **Adopt at most one lever, book at most one row**, then `report3.md` with
   elapsed time. If neither passes, no ledger row; the profile and census are
   the result.

## Tests

- **Grade parity:** for a fixed FEN/move set (both sides, castling, legal en
  passant, explosion-adjacent), the quiet update → transform → `output_for`
  chain equals `Network::evaluate` of `pos.play(m)`, bit-exact; mismatch is a
  veto.
- **Guide contract:** `Hand`/`NoGuide::grade` do nothing; `grade:false` is
  ungraded; `--grade` turns only the model's group grading on; the
  prior-centred `step` is unchanged.
- **Default off:** new binary `--guide model` gives plan 2 counters, mates and
  `.pvr` bytes on `core`, `deep-win` and three strong cells.
- **Config/CLI:** `--grade` and `[prove] grade` resolve default < file < flag;
  unknown keys and bad values error; `--grade` with `hand`/`none` is an error.
- **Driver:** `python3 -m unittest discover -s bench -p 'test_*.py'`: baseline
  argv omits `--candidate-grade`, candidate argv includes it, command shape
  and digest gates still bite.
- **Determinism:** three completed 1-thread graded searches repeat counters;
  proof collection/logging do not move the tree.

## Gates (pre-registered)

1. **Correctness.** `make test-full` green: lint, licence, fast and slow
   tests, `unsafe-feature`, veto, differential 0/0, model parity bit-exact.
   Every candidate claim accepted by `470MI check` and `provari check`; a
   disagreement is a veto.
2. **Hand (`PD14`).** `--guide hand` counters and `.pvr` bytes identical to
   the step-1 baseline; guard geomean `<= 1.05`; instructions within +0.5%.
3. **L1 census and placement.** Implement L1 only if
   `expansions / distinct expanded positions >= 1.2` on at least one of
   `core`/`deep-win` **and** the memo is memory-neutral (no table/proof
   geometry change, no 192 MB split change). Otherwise drop L1 before coding;
   the census and placement are a finding.
4. **L2 port.** Grade parity is bit-exact; default off changes no counter,
   mate or `.pvr`; `--grade` produces legal values and accepted proofs. If
   either fails, no row.
5. **L2 measurement.** Ungraded vs graded on `strong`: coverage not worse
   than 19/20, common-cell geomean `<= 0.97` (three repeats; the reference
   spread is the noise scale), `deep-win` also improves. Only then run the
   `matched-v1` row: coverage `>=` the reference's (20/20), geomean booked even
   if `> 1.0`, every claim accepted, held-out coverage `>=` the reference's
   and geomean `<=` strong + 0.15, run after strong.
6. **Measurement protocol.** Cap 10 s, 192 MB, `N = 1` (`PD13`), one host,
   one session, three interleaved repeats; medians, spreads, coverage, proof
   length and cap stated with every geomean; sets and digests driver-gated;
   no earlier row rewritten.
7. **Scope and provenance.** One new `PROVENANCE.md` row for the grade
   fragment (source sha256 at `b87d179`); upstream notice in the new module;
   no training, new data, threads, tablebases, default model switch,
   checker/proof-format change, set edit, cap change or re-pin.

## Reframe (the option that changes the formulation)

If the profile puts the guide's inference at **>= 60%** of model-run
instructions, 3.43× is primarily a per-node cost problem: no memo or grade
closes it, and plan 4 should port provari's SIMD kernels behind the existing
parity fixtures. Estimated gain: the measured guide share (up to that
ceiling), not a guess. Cheapest decisive experiment: the step-6 profile plus a
scalar-vs-SIMD microbench on one `Transformed` and one `1024→32→32→1` stack.

## Effort, split rule, risks

~4–5 h: baseline and census ~0.5 h, L2 port and tests ~1.5 h, experiment and
row ~1.5 h, profile and report ~1 h. If the L2 port overruns, stop after the
parity tests and write `report3.md` with the gates that ran.

Non-goals: L3 implementation, training, new data, a default switch, threads,
candidate tablebases, a proof/checker change, a set/cap change, a re-pin, or a
second ledger row.

| Risk | Mitigation |
| --- | --- |
| L1 memo changes the table and the tree | memory-neutral placement or drop; counters/`.pvr` gate |
| Grade is ported with a different value | bit-exact quiet-chain parity; veto |
| Grade lengthens proofs and loses the wall | proof-length companion; coverage and common-cell gate |
| Baseline gets a flag it does not know | `--candidate-grade` only on the candidate side; driver test |
| One plan tries to book two levers | one adopted lever, at most one row; the other is a diagnostic |
