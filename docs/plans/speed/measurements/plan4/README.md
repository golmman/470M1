# Plan 4 evidence — V7: the profile refresh

Execution session, 2026-12-13 (UTC), host `0aa5dec9aa8f`
([`env.json`](env.json)): aarch64, 8 CPUs (0–3 Icestorm, 4–7 Firestorm),
16 KB pages, rustc 1.100.1. Cap 10 s, 192 MB, seed 0, one process at a time;
single-thread runs pin **CPU 4**, defaults rows pin `0-7`. Commands are in
[`readings.sh`](readings.sh) (`env preflight train builds aa ab guard proofs
identity rows adopt gates`). [`gates.py`](gates.py) and
[`proofs.py`](proofs.py) are one-offs that read this plan's files; they book
no row.

The trained profile replaced the stale pair on adoption: `pgo/aarch64.profdata`
is now `52cd23a5…` in the worktree (was `146acf88…`), `pgo/aarch64.json` records
`source.commit` `483b30e`, no dirty field, train digest `c110f844…`, 10 runs
([`builds/trained-profile.json`](builds/trained-profile.json)). The old pair's
JSON is kept as [`builds/old-committed.json`](builds/old-committed.json); the
old profile bytes stay in git history (the pre-plan commit).

## Builds

| Name | Source | Profile | Binary | Mismatch |
| --- | --- | --- | --- | ---: |
| `plan4-base` | HEAD `483b30e` | `pgo/aarch64.profdata` `146acf88…` | `f803b6aa…c2d8a2` | 0 |
| `plan4-cand` | HEAD `483b30e` | temp `52cd23a5…` | `01343361…fd2c32` | 0 |
| `make release` (adopted) | HEAD `483b30e` | `pgo/aarch64.profdata` `52cd23a5…` | `01343361…fd2c32` | 0 |

[`builds/base.json`](builds/base.json), [`builds/cand.json`](builds/cand.json),
[`builds/release-adopted.json`](builds/release-adopted.json). The baseline
reproduces speed plan 2's `f803b6aa…`; a second candidate build from another
profile path ([`builds/cand-alt.json`](builds/cand-alt.json)) gives the same
digest, so the digest depends on the profile content, not its path.

## Gates

| Gate | Reading | Evidence |
| --- | --- | --- |
| 1 correctness | `make test-full` green; `tree-v2` 48/48 both binaries; 19/19 `.pvr` byte-equal and accepted by both checkers | [`identity/`](identity/), [`proofs.json`](proofs.json) |
| 2 same search | every A/B and guard cell has identical `found`/`mate`/`nodes`/`child_evals`/`expansions`; 19/19 `.pvr` bytes equal | [`ab/`](ab/), [`proofs.json`](proofs.json) |
| 3 profile | commit `483b30e`, no dirty, train `c110f844…`, 10 runs/10 `.profraw`, LLVM 23.1.5, temp `52cd23a5…` ≠ `146acf88…`, 0 warnings | [`builds/`](builds/), [`gates.json`](gates.json) |
| 4 host and A/A | CPU 4; long 12 cells 20 repeats **0.99972** (max `|r−1|` 0.00470, diagnostic); short 5 → **0.9756**, resized 20 → **1.0784**, 3/4 unstable | [`aa/`](aa/), [`env.json`](env.json) |
| 5 keep | long **0.9060**, worst cell 0.9125, counters identical; short **0.9685**; guard cand/old **0.8703**; defaults cand/old **0.9137**, 0 stalls | [`ab/`](ab/), [`guard/`](guard/), [`threaded/`](threaded/) |
| 6 product build | `make release` on the adopted profile = `01343361…` | [`builds/release-adopted.json`](builds/release-adopted.json) |
| 7 rows | headline **0.7551** (17 claimed, 20/20 found) vs same-session old **0.7828** (19 claimed; 0.8280 on the 17 common cells); held-out **0.8932** (4/5); goal score **0.2404** (17/24; old 0.2471); guard **0.9549** (3/3) | [`goal-strong-new/`](goal-strong-new/), [`goal-strong-old/`](goal-strong-old/), [`goal-held-out-new/`](goal-held-out-new/), [`best-strong-new/`](best-strong-new/), [`best-strong-old/`](best-strong-old/), [`guard/row/`](guard/row/) |

`gate5`'s defaults clause is [`threaded/`](threaded/): `best-v1` strong,
defaults, 5 repeats, old vs new; 13/24 claimed (11 unstable on the base side,
4 censored), 0 stalls on either side. The plan's A/A bar is the band geomean;
the long band's largest per-cell deviation (0.00470, `61e7`) is recorded
beside it, as in plan 3.

## Readings

- **A/A long:** geomean 0.99972, spreads ≤3.8%, counters identical
  ([`aa/long.json`](aa/long.json)).
- **A/B long:** 12 cells × 20 repeats, geomean **0.9060**, every cell better
  (worst 0.9125), all counters identical ([`ab/long.json`](ab/long.json)).
- **A/B short:** 5 repeats, **0.9685**; `ae87` 1.1217 is unstable on the
  base side (spread 59%), so the band cannot carry a factor
  ([`ab/short.json`](ab/short.json)).
- **Guard:** candidate/old **0.8703** (`1eb8` 0.8854, `core` 0.8679,
  `db6a` 0.8580), counters identical; vs provari 5-repeat **0.9396**, the
  3-repeat row **0.9549** (`1eb8` 1.0690, `core` 0.9281, `db6a` 0.8777)
  ([`guard/`](guard/)).
- **Headline:** old 0.7828 / new 0.7551; on the 17 cells both rows claim,
  old 0.8280 → new 0.7551 (0.912). Long band W 0.9309 → **0.8427** =
  node ratio 0.878 × time per node **1.0697 → 0.9682**.
- **Goal score:** old 0.2471 / new 0.2404; on the 15 common cells 0.2471 →
  0.2306 (0.933). Long 0.2365 → 0.2205. 4 cells censored on the reference
  side, no stalls on ours.
- **Held-out:** 0.8932 (4/5; `faee` unstable), strong + 0.15 = 0.9051.

## Blind spots

One host and CPU family; the profile is trained on six `high200` cells
outside every set, so held-out is the generality check. The short band is
below this host's resolution. The headline's old/new rows claim different
cell sets (17 vs 19), so the like-for-like comparison is the 17 common
cells. No PMU; no x86 profile.
