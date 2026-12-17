# Plan 8 measurements — V7 profile refresh (negative)

Execution session, 2026-12-16, host `2dfe37a03b4b` ([`env.json`](env.json)):
aarch64, 8 CPUs (0–3 Icestorm, 4–7 Firestorm), 16 KB pages, rustc 1.100.1,
LLVM 23.1.5. Cap 10 s, 192 MB, seed 0, one process at a time; one-thread runs
pin CPU 4, defaults rows `0-7`. Commands are in [`readings.sh`](readings.sh);
gates in [`gates.py`](gates.py) / [`gates.json`](gates.json).

**Outcome:** **V7 refresh negative at gate 5.** The 20-repeat long band reads
**0.95119** against the pre-registered **0.95** bar (a miss of 0.00119);
every counter and `.pvr` byte is identical and 12/12 cells are better, but
the rule is a hard ceiling. `pgo/` stays untouched and no ledger row is
booked.

## Preflight, profile and builds

- `make test-full` green (lint, licence, tests, ignored, `unsafe-feature`,
  `veto`); full differential **0/0** mismatches, 27,088 positions, 540,383
  legal moves, EP child 87/0/0.
- `make release` at HEAD `495a6060` with the committed stale profile builds
  `065cf6d2…` (49 mismatch warnings, the staleness recorded in report 6);
  `tree-v2` **48/48** at CPU 4. The baseline `build_bin.sh` reproduces the
  same digest `065cf6d2…`.
- Fresh profile: `source.commit` == HEAD `495a6060`, no `dirty` field, train
  digest `c110f844…`, 10 runs / 10 `.profraw`, LLVM 23.1.5 == rustc's;
  `805dbb6b…`, 1,439,752 B (differs from committed `72a4722e…`,
  1,198,144 B) ([`builds/trained-profile.json`](builds/trained-profile.json)).
- Candidate build: `0eb4443d…`, fresh profile `805dbb6b…`, **0** mismatch
  warnings; `tree-v2` **48/48** at CPU 4
  ([`builds/cand.json`](builds/cand.json)).
- Profile gate note: the plan's gate 3 says both `build.json`s show 0
  mismatch warnings, which is incompatible with its own baseline (the
  committed profile's 49 warnings are the documented staleness the refresh
  exists to remove). The refreshed candidate is gated at 0; the baseline's
  49 are recorded as the stale-profile diagnostic.

| Artifact | Value | Evidence |
| --- | --- | --- |
| Baseline (stale profile) | `065cf6d2…`, profile `72a4722e…`, 49 warnings | [`builds/base.json`](builds/base.json) |
| Candidate (fresh profile) | `0eb4443d…`, profile `805dbb6b…`, 0 warnings | [`builds/cand.json`](builds/cand.json) |
| Fresh profile | `805dbb6b…`, 10 runs/10 `.profraw`, train `c110f844…` | [`builds/trained-profile.json`](builds/trained-profile.json) |
| Preflight | green; differential 0/0; release `065cf6d2…` | [`builds/preflight.json`](builds/preflight.json) |

## Host re-baseline (PD19 diagnostics)

The host differs from plan 6's `0aa5dec9aa8f`; baseline binary `065cf6d2…`
was re-read first, all claims accepted ([`rebased/`](rebased/)):

| Diagnostic | Reading | Coverage |
| --- | ---: | --- |
| Headline `goal-v1` strong, `--threads 1`, CPU 4 | **0.7904** | 17/20 (3 unstable, 20/20 found) |
| Guard `--guide hand`, CPU 4 | **1.0262** | 3/3 |
| Goal `best-v1` strong, defaults, `0-7` | **0.2397** | 16/24 (4 capped, 4 unstable) |

## Bands (CPU 4)

| Reading | Value | Evidence |
| --- | ---: | --- |
| A/A long, 20 repeats | **1.00048**, max \|r−1\| 0.00048 | [`aa/long.json`](aa/long.json) |
| A/A short, 5 then 20 repeats | 1.0278 then 1.0479 (recorded; no factor) | [`aa/short.json`](aa/short.json), [`aa/short-resized.json`](aa/short-resized.json) |
| **A/B long, 20 repeats** | **0.95119**, worst cell 0.95763 (`8896`) | [`ab/long.json`](ab/long.json) |
| A/B short, 5 repeats | 0.92250, worst cell 1.0662 | [`ab/short.json`](ab/short.json) |
| Guard candidate/old | 0.92797 | [`guard/cand-vs-base.json`](guard/cand-vs-base.json) |
| Guard candidate/provari, 5 repeats | 0.93196 | [`guard/cand-vs-provari.json`](guard/cand-vs-provari.json) |
| Defaults candidate/old, `0-7` | 0.9539, 0 stalls both (11/24 claimed) | [`threaded/summary.json`](threaded/summary.json) |

Every A/B cell has identical `found`, `mate`, `nodes`, `child_evals` and
`expansions`; `.pvr` bytes are equal and accepted by both checkers on all
18 distinct cells covering the 12 long, 4 short and guard cells
([`proofs.json`](proofs.json), [`claims.json`](claims.json)).

## Blind spots

One host and CPU family; no PMU; the short band is unstable on this host and
carries no factor; the long bar is decisive. No product code changed, so
there is no census or profile-symbol attribution for this refresh; the
result is wall time only.
