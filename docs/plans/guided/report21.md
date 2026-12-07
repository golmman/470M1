# Report 21 — `G13`: reusable measurement tools

**Plan:** [plan21](plan21.md). **Session:** execution, 2026-12-07. **Elapsed
time:** ~3.5 h: ~2.7 h for the tools, their tests and runs, then review, one
rework pass and the docs. **Status:** executed; every gate passed. No product
change, no row.

## Owner summary

1. **Did it work?** Yes. The measuring scripts that plans kept rewriting are
   now five tested tools, and each reproduced a reading already on file.
2. **Where are we?** **1.0477x** provari's time on one thread, 20/20 proved,
   unchanged as expected; target below 1.0x.
3. **Surprise.** Removing the extra work from our longer mates alone would
   now reach only about 1.01x, not the 1.065x quoted before plan 20's
   speed-up; removing that and the wider-tree extra work reads 0.99x. On
   all four longer-mate positions our proof leaves provari's after only 2 to
   5 shared moves.
4. **Needed from you.** Nothing.
5. **Next.** Plan 22, the longer-mate work, planned from this evidence and
   measured with these tools.

## Goal and verdict

1. **Four tools, each reproducing a reading on file:** met
   ([gates](#gates)). They are `scripts/build_bin.sh`, `bench/runs.py` +
   `bench/ab.py`, `bench/identity.py` with `bench/golden/tree-v1.json`,
   `bench/census.py` and `bench/divergence.py`; `bench/test_tools.py` holds
   16 stub-binary tests.
2. **The reuse rule:** met. `workflow.md` Measurements, one `AGENTS.md`
   line, [`PD22`](../../decisions.md#pd22--measurement-tools), the `G13`
   row in [`initiative.md`](initiative.md).
3. **Plan 22's starting evidence:** met, read from plan 20's stored proofs
   with no new search ([evidence README](measurements/plan21/README.md)).

## Gates

| # | Gate | Reading | Verdict |
| --- | --- | --- | --- |
| 1 | Owner answer | recorded in the plan; no new question | pass |
| 2 | No product change | nothing under `src/`, `crates/`, `Cargo.*`, `tests/` changed; the two builds are byte-identical and equal plan20's adopted `0a0969a7` | pass |
| 3 | Tests | `make test` green before and after; 16 new tests, 26 bench tests in 0.6 s; none needs an oracle, data or a network | pass |
| 4 | Reproduction: census | plan19's row reproduces `census.json` with max difference 0.0 | pass |
| 4 | Reproduction: identity | `--expect tree-v1.json` 48/48, 0 censored; `--repeat` model and hand `core`/`18985` identical counters and proof bytes | pass |
| 4 | Reproduction: allocation | `e026` 0.362 ms, 219 faults; `4445` 0.485 ms, 3 faults (bars 1.5 ms, 250) | pass |
| 4 | Reproduction: divergence | root excess 4 and 7 equal the mate differences; at the divergence the moves differ and ours lasts longer (13/8, 26/19); every path move accepted by both proofs | pass |
| 5 | Docs | `workflow.md` 8,190 bytes; every figure here is in `measurements/plan21/` | pass |

## Plan 22's evidence

**Census on plan 20's row** ([`census.json`](measurements/plan21/census.json)):
six cells at factor ≥ 1.15, four *longer* (`61e7`, `889`, `c2bf`, `dfc0`)
and two *wider* (`b9a7`, `dd3f`); log node excess longer **0.742**, wider
**0.434**. Removing the excess reads longer **1.0095**, wider **1.0252**,
both **0.9879**. The node ratios are plan 19's; the row is lower because
plan 20 removed the fixed cost, so L4 on its own is now worth about 3.6%,
not enough for `< 1.0`. Only both classes together cross it.

**Divergence** (`divergence-*.json`): following, at each shared move, the
defence where our proof lasts longest relative to provari's, the proofs
part after 4, 5, 2 and 4 shared attacker moves: `61e7` Nf7 (13) against
Qh5+ (8); `889` e3 (26) against c3 (19); `c2bf` Bb5 (35) against c3 (23);
`dfc0` dxc8=Q (30) against dxc8=B (28). In `889` and `dfc0` the whole root
excess sits at that one choice; in `61e7` and `c2bf` the line reaches a
larger local excess (5, 12) than the root's (4, 1). Each is one position
from which plan 22 can compare the two searches directly.

## Results

| Item | Reading | File |
| --- | --- | --- |
| Host | new container `671199e55456`, same VM type, kernel and page size as plans 19–20 | [`env.json`](measurements/plan21/env.json) |
| Builds | `0a0969a7…d2318d` twice | [`build.json`](measurements/plan21/build.json) |
| Short A/A, 7 cells, 10 repeats | 1.0038, per cell 0.9964–1.0173 (diagnostic) | [`aa-short.json`](measurements/plan21/aa-short.json) |
| Allocation pair | above | [`ab-alloc.json`](measurements/plan21/ab-alloc.json) |
| Tree identity | above | `identity-*.json` |

**Minutes per tool** (approximate): setup 10, `build_bin.sh` 15, `runs.py` +
`ab.py` 45, `identity.py` + golden 40 (mostly the 48 searches), `census.py`
10, `divergence.py` 15, tests and README rows 25.

## Scope changes

- `identity.py --write NEW` writes the next golden from a run and refuses
  when any search is censored, so a tree-changing plan does not rewrite the
  method (Detail).
- `ab.py` reports per-cell median deltas and failed-run counts beside the
  ratios, so the allocation cost reads straight from its output (Detail).
- `divergence.py --prove S` exists and is tested on a stub but was not used:
  goal 3 says no new search (Detail).

## Problems

- `build_bin.sh` broke on an empty patch list; fixed before the gate runs.
- Review found four small defects, fixed in one pass with tests: `--write`
  could drop censored searches, `ab.py` did not count failed runs,
  `divergence.py` checked fens with an `assert`, and an unused import.

## Open parts and missing tests

- `build_bin.sh` has no automated test; the two-build comparison is its
  check.
- `docs/decisions.md` is 19.7 KB, over the 8 KB standing-doc budget before
  this plan too; the next documentation audit should split it.
- No instruction-count wrapper or host probe tool; the next plan that needs
  one promotes it (`PD22`).

## Next steps

1. Plan 22 (`G8`, L4): why our search settles on longer mates, starting at
   the four divergence positions, measured with `ab.py` and `identity.py`.
2. A tree-changing plan writes `bench/golden/tree-v2.json` with
   `identity.py --write`.
