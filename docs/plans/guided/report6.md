# Report 6 — `G8`: the defender is graded, and the grade is unaffordable

**Plan:** [`plan6.md`](plan6.md) (`G8`). **Session:** execution, 2026-11-30.
**Elapsed time:** ~20 min (first baseline build 20:25 UTC, reverted-tree
`make test-full` 20:42 UTC; the host is fast). **Status:** executed. Gate 3
failed; no adoption, no row. The experimental flag, seam, grade body, tests
and driver flag were reverted; the default tree is bit-identical to plan 4's.

## Goal and verdict

The plan asked for a new opt-in flag that gives the defender's replies the
network grade the attacker's plain group already gets, then for a four-cell
gate: both arms prove every cell and the common-cell geomean is `< 0.97`.
Below the bar: no adoption, no row, restore the tree, report the delta.

**Not met.** The graded arm proves **1/4** cells; the other three cut at
10 s. On the one common cell it is **4.5768×** slower, and the common-cell
geomean is the same 4.5768 (bar `< 0.97`). The diagnostic `core` repeat is
**5.2531×** slower. The candidate does *fewer* nodes and child evaluations on
both cells, so this is per-reply inference cost, not a larger tree. The
lever is a finding, not an adoption.

## Evidence

All under [`measurements/plan6/`](measurements/plan6/README.md). One host
(`237ca30af7ae`), one session, cap 10 s, 192 MB, `N = 1`, seed 0. Baseline
`git archive HEAD` (`208b9c6`) at `/tmp/470M1-base-plan6`, bundled binary
sha256 `ea18febc…0882` — bit-identical to plan 4's final tree and plan 5's
baseline. The experimental flag build is `c4a4e42e…a273`; it is not in the
repository. Final rebuilt bundled binary: `ea18febc…0882` again.

Baseline guard, model and four-cell counters, mates and `.pvr` sha256 match
plan 4/plan 5 exactly over three repeats. The four-cell baseline proof
lengths are 20 / 37 / 37 / 34.

| Cell | Base median [s] | Cand median [s] | Factor / bound | Base mate | Cand mate |
| --- | ---: | ---: | ---: | ---: | ---: |
| `db6a741c723f` (`deep-win`) | 1.5446 | 7.0693 | **4.5768** | 20 | 20 |
| `c2bf494a61e0` | 7.7753 | 10.0147 | censored, bound 1.2861 | 37 | — |
| `1afa6ba696a7` | 5.8278 | 10.0374 | censored, bound 1.7159 | 37 | — |
| `dfc0cc9f9cf8` | 4.9699 | 10.0319 | censored, bound 2.0121 | 34 | — |

The proved cell keeps mate 20, so proof length did not move there; the other
three have no candidate proof to compare. `db6a` searched **557,394 nodes /
7,576,685 child evals** against the baseline's **610,730 / 8,025,821** and
was still 4.58× slower.

Diagnostic, one repeat each, not in the gate:

| Cell | Base [s] | Cand [s] | Factor | Base evals | Cand evals |
| --- | ---: | ---: | ---: | ---: | ---: |
| `core` | 0.7652 | 4.0197 | **5.2531** | 3,929,183 | 3,998,015 |
| `1051b3d28a27` | 10.0093 | 10.0245 | both censored | 54,205,233 | 10,195,251 |

## Gates

1. **Correctness.** `make test-full` was green on the experimental tree
   (lint, licence, fast and slow tests, `unsafe-feature`, veto 9/9 accepted,
   control rejected; new move-chain parity, grade contract, default-off and
   determinism tests passed). It is green again on the restored tree. No row
   was booked, so there is no claim to checker-accept.
2. **Default / guard (`PD14`). Passed on the flag build.** `--guide hand`
   counters and mates are identical on the three guard cells and `.pvr`
   sha256 identical to the baseline; guard wall geomean **1.0087**
   (`<= 1.05`). `--guide model` without the flag has identical counters,
   mates and `.pvr` on plan 4's five model cells. `core` hand instructions
   **299,070,531 → 299,081,957**, **+0.0038%** (`<= +0.5%`).
3. **Decisive experiment. Failed, pre-registered.** Candidate coverage 1/4;
   common-cell geomean **4.5768**, not `< 0.97`.
4. **Row.** None: step 5 was not entered. No `matched-v1` or held-out run.
5. **Measurement protocol.** Cap 10 s, 192 MB, `N = 1`, one host and session,
   three interleaved repeats for the gate; the two cell sets and the data
   digests are driver-gated; no earlier row was rewritten.
6. **Scope and provenance.** The working tree is restored to `HEAD`: no
   guide, data, default, flag, set, cap, thread, tablebase, checker or
   proof-format change, no dependency or re-pin. Nothing was copied beyond
   the existing adapted port, so no new `PROVENANCE.md` row was needed and
   none was added. No `wishlistN.md`. Measurement evidence is kept.

## Findings

- **Per-defence inference dominates the tree effect.** Grading every fresh
  defender reply pays a full `Network::update` plus transform and dense
  stacks at every defender expansion. The candidate visits fewer nodes and
  child evaluations yet is 4.6–5.3× slower; wall, not tree size, is the
  binding constraint.
- **The tree does move, but not usefully.** On the two cells that still
  proved, the mate is unchanged (20 and 15) while the wall grows. Three of
  the four largest cells lose coverage outright, so the ordering signal
  cannot pay for its inference cost.
- **The default-off seam is free.** The guard wall moved +0.87% (inside the
  wall gate), the hand instruction count +0.0038%, and every counter, mate
  and `.pvr` byte stayed identical.
- **The experiment’s cheap form is the right form.** `deep-win` alone would
  have shown the 4.58× loss in a fraction of the session; the three long
  strong cells confirmed that it also costs coverage.

## Scope changes and problems

- The flag, seam, grade body, driver flag and their tests were implemented
  and measured, then reverted with the failed gate, as step 5 and the
  deliverable rule require. The report and measurements stay; the code does
  not.
- `--candidate-grade-defences` was added to the driver before gate 3 (the
  plan puts it in step 5); it was reverted with the rest, so no command-shape
  change remains.
- The plan estimated 5–6 h; the actual session is ~20 min because the
  baseline rebuilt bit-identically and the gate failed early. That is a
  timing correction, not a scope change.

## Missing tests

- The experimental parity and contract tests (move-chain parity over both
  sides, castling, legal en passant, promotions and explosion-adjacent
  positions; only `fresh` disproofs change; default off) passed and were
  reverted with the code. No adopted behaviour needs a new test.
- The four-cell gate is evidence, not a test: a 10 s row is too slow for
  `cargo test`. The deterministic 1-thread property of the reverted tree is
  already pinned by the baseline suite.

## Open parts and next steps

- The milestone is still **19/20**; `1051b3d28a27` is unproven at 10 s on
  both arms in the diagnostic. Plan 4's row **1.5924** stands.
- The defender-reply grade is a closed speed lever: do not re-open it with a
  full per-reply network pass. If revisited, grade only a measured subset
  after the tree has been pruned, and profile inference before the row.
- Plan 7 chooses between the coverage-first reframe (`1051…` as the fifth
  experiment cell) and L3 (inference share, 35.95% of `core`). This plan
  makes that choice cheaper: the defender-grade route is out, and the
  remaining tree question is coverage, not ordering.
