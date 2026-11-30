# Report 3 — `G8`: the lever after the port, measured and not adopted

**Plan:** [`plan3.md`](plan3.md) (`G8`). **Session:** execution, 2026-11-30.
**Elapsed time:** ~40 min (first baseline build 16:50 UTC, last gate 17:22
UTC). **Status:** executed. The grade port is correct and opt-in; the L2
measurement gate fails, L1 is dropped on placement, and **no ledger row** is
booked. The profile and census are the result.

## Goal and verdict

The plan asked for the L1 census, then the L2 port (`--guide model --grade`)
and its measurement, with at most one adopted lever and one `matched-v1` row.
It asked to keep `--guide hand` byte-identical and `--guide model` ungraded by
default.

**Met on correctness and scope, not on speed.** The grade port is bit-exact,
default-off is byte-identical, and the hand guard holds. On `strong`, old
(ungraded) against new (`--grade`) reads coverage 19/20 and geomean
**1.0353**, above the pre-registered `<= 0.97`; `deep-win` also worsens
(1.1598 wall, proof length 20 -> 25). Gate 5 fails, so the matched row and the
held-out reading were not run. L1's census passes (1.30–1.51) but the memo has
no memory-neutral slot; it was dropped before coding. The model guide is
**34.61%** of `core` instructions at `--evals 200000`, below the reframe's
60% line.

## Evidence

All under [`measurements/plan3/`](measurements/plan3/README.md). One host
(`237ca30af7ae`, container UTS name), one session, cap 10 s, 192 MB per
search, `N = 1`, seed 0. Baseline binary `dd99f0f2…5065b` (plan2's, built
from `git archive HEAD`); final candidate `828b3d64…3a42`.

| Reading | Result |
| --- | --- |
| `baseline/guard` | counters and `.pvr` sha256 exactly plan2's recorded row |
| `baseline/model`, `default-off/*` | model default on `core`, `deep-win` and three strong cells: identical counters, mates and `.pvr` |
| `hand-guard/` | `--guide hand` old vs new: 3/3, counters identical, geomean **1.0113**; callgrind `core` **+0.0059%** (`instructions.json`) |
| `census/` | `expansions / distinct hashes`: `core` 1.303, `deep-win` 1.355, strong 1.325–1.514; `distinct_keys` equal |
| `smoke/graded/` | first graded search: mates 13 / 25, every proof accepted by `470MI check` and `provari check` |
| `l2-ungraded-vs-graded/` | old model vs `model --grade`, `strong`, 3 interleaved repeats: **19/20**, geomean **1.0353**; `deep-win` 1.1598 |
| `profile/` | callgrind `core`, `--evals 200000`, no `--json`: 499,909,491 Ir; guide **34.61%** |

The L2 common-cell factors range 0.837–1.215; grading shortened some proofs
(`18985…` 28 -> 23, `1eb80…` 23 -> 15, `b9a7…` 31 -> 26) and lengthened
others (`61e7…` 29 -> 40, `8ac9…` 27 -> 49, `deep-win` 20 -> 25). The
censored cell is still `1051b3d28a27` on both sides.

## Gates

1. **Correctness.** `make test-full` is green: `fmt`, clippy, licence, fast
   and ignored tests, `unsafe-feature`, veto (9/9 accepted, control rejected),
   differential 0/0, model parity bit-exact. `tests/grade_parity.rs` checks
   the quiet `update_quiet -> transform_for -> output_for` chain against
   `Network::evaluate(pos.play(m))` on both sides, castling, legal en passant
   and explosion-adjacent FENs, bit-exact. The graded smoke proofs were
   accepted by both checkers. No ledger row was booked, so no row claim is
   outstanding.
2. **Hand (`PD14`).** Counters and `.pvr` bytes identical to step 1 on all
   three guard cells; guard geomean **1.0113** (`<= 1.05`); `core`
   instructions +0.0059% (`<= +0.5%`).
3. **L1 census and placement.** The census gate passes, the placement gate
   fails: a `Slot` is 16 B in a 64 B `Cluster`, with no free 12 B. A
   hash-tagged memo would grow the slot or add a side table and change the
   192 MB split/table geometry. L1 was dropped before coding.
4. **L2 port.** Grade parity is bit-exact; default off changes no counter,
   mate or `.pvr` on `core`, `deep-win` and three strong cells; `--grade`
   gives legal values (`grade: true` in `--json`) and accepted proofs.
5. **L2 measurement.** Coverage 19/20 is not worse than 19/20, but the
   common-cell geomean **1.0353** misses `<= 0.97` and `deep-win` worsens.
   No `matched-v1` row and no held-out reading, per the plan.
6. **Measurement protocol.** Cap 10 s, 192 MB, `N = 1`, one host and session,
   three interleaved repeats; medians and spreads are in `summary.json`; sets
   and digests were driver-gated; no earlier row was rewritten.
7. **Scope and provenance.** One new `PROVENANCE.md` row for the grade
   fragment (source sha256 at `b87d179`), an upstream notice in the new
   modules; no training, new data, threads, tablebases, default switch,
   checker/proof-format change, set edit, cap change or re-pin.

## Findings

- **Grading is a tree lever, not a wall lever here.** It often shortens the
  proof and occasionally wins wall (`18985…` 0.953, `b9a7…` 0.939, `c2bf…`
  0.942), but the extra inference per opened group costs more overall
  (1.0353) and lengthens several proofs. It fails the pre-registered bar.
- **L1's ratio is real but its placement is not.** Positions are re-expanded
  1.30–1.51 times, so a memo would save work; the current table has nowhere
  to keep one without moving the tree. This is a placement problem, not a
  census problem.
- **Inference is 34.61%, not the dominant cost.** Search, rules and app are
  65.39%; dense stacks 13.24%, first layer 9.57%, transform 6.85%, model step
  and the two layer dots 4.95%. The reframe's SIMD plan (>= 60%) is not
  supported by this profile.
- **`--json` is not a search measurement.** A `--json` call spends ~87% of
  its instructions hashing the 69 MB network; the profile omits it, as the
  blind spot note says.

## Scope changes and problems

- `ModelGuide` moved from `dfpn/guide.rs` to `dfpn/model_guide.rs`, with the
  grade body in `dfpn/model_guide/grade.rs`, to keep every file under the
  budget. This is a move plus the new fragment, recorded as one provenance
  row.
- The first graded smoke used the wrong sign for the network's mover view
  (kept the worst instead of the best moves); the grade-parity fixture still
  passed, so the error was caught by the tree reading, not parity. Corrected
  before the L2 row; no measurement uses the wrong build.
- No raw callgrind or transcript is committed; `profile/apportion.json` and
  the README hold the parsed result and the command.

## Missing tests

- Default-off counters and `.pvr` bytes are pinned by the `measurements/plan3`
  probe runs, not by a committed slow fixture: a 10 s `deep-win` model search
  is too slow for `cargo test` and the `.pvr` fixture needed a new committed
  file. Grade parity, the flag/config contract and the default-`false`
  `--json` field are committed tests.
- No test yet covers a model file whose `"grade": true` is overridden by a
  future `--no-grade`; no such flag exists (`--grade` only turns grading on).

## Open parts and next steps

- L2 is closed as a measured miss; no row, no default change, `--grade` stays
  an opt-in experiment.
- L1 needs a separate plan if wanted: a memo encoding that fits the existing
  slot (8 free `meta` bits are too few) or a deliberate table-geometry change
  with its own counter/`.pvr` gate, not a silent 192 MB re-split.
- The profile says the next lever should look at search/rules (65.39%) before
  SIMD; the model guide's inference cost is real but secondary.
- The `guided` initiative remains open; no milestone claim moved.
