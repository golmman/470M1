# Report 6 — B6: warm and cold readings

**Plan:** [plan6](plan6.md). **Session:** execution, 2026-12-16.
**Elapsed time:** ~20 min (preflight 4, tool 5, cold 3, prefill 1, warm 3,
regression 2, docs 2). **Status:** executed; gates 1–4, 6–7 pass; gate 5
missed its pre-registered 20/20 root-hit bar at 18/20 each configuration.

## Owner summary

1. **Did it work?** Partly. Warm and cold runs are recorded and every found
   proof passed both checkers, but the root-hit pass got 18 of 20 roots, not
   the planned 20 of 20.
2. **Where are we?** Headline **0.735x** provari's time on one thread
   (previous 0.735x, target below 1.0x, met), goal **0.235x** all cores
   (target 0.5x or less, met here), guard **0.940x** (target 1.05x or less,
   met). This plan books no score.
3. **Surprise.** Cold runs with a fresh empty database find 20/20 cells with
   all cores but only 18/20 on one thread: the two misses (`8ac94bdaadd9`,
   `c2bf494a61e0`) have no stored root fact, so their warm root-hit runs
   search from inner hits, add entries and change their copy.
4. **Needed from you.** Direction — accept the recorded 18/20 root-hit result
   and continue closure, or make the cold `--db` overhead a fix plan first?
   Recommendation: continue closure and record the overhead as a finding.
   If you say nothing, continue closure with the result recorded as is.
5. **Next.** B7 closure and the three audits; the cold-store overhead becomes
   a backlog finding, not a weakened gate.

## Goal and readback

Goal: run the B1 §5 warm and cold workloads on one host and report them
apart; cold `goal-v1` strong 20 with a fresh empty database per cell; a
compacted prefill from the 20 one-thread cold databases; warm `best-v1`
held-out 5 and a warm root-hit pass on the 20 at defaults and `--threads 1`;
every found proof accepted by both checkers; add a reusable bench driver;
no product-code change, score, factor or ledger row. **Partly met:** tools,
cold, prefill and held-out warm readings are done; root-hit is 18/20 per
configuration, not 20/20.

Readback: goal the fastest win prover, twice provari at its best; headline
**0.7345x** one thread (host `0aa5dec9aa8f`), goal **0.2354x** all cores,
guard **0.9396x**. No default, score, ledger row or headline moved.

## Results

Evidence: [`measurements/plan6/`](measurements/plan6/README.md), host probe
[`env.json`](measurements/plan6/env.json), build/data/oracle
[`build.json`](measurements/plan6/build.json), cold
[`cold/results.json`](measurements/plan6/cold/results.json) and
[`cold/proofs/`](measurements/plan6/cold/proofs/), prefill
[`prefill.json`](measurements/plan6/prefill.json), warm
[`warm/results.json`](measurements/plan6/warm/results.json) and
[`warm/proofs/`](measurements/plan6/warm/proofs/), no-regression
[`identity.json`](measurements/plan6/identity.json) and
[`fresh-db.json`](measurements/plan6/fresh-db.json). Preflight: clean tree at
`d9752d6`; `make test`, `make doc`, `make oracle` green; plain bundled release
`fdec2a30…1c866b3` (same digest as plan 5), data digests recorded.

**Tool (Detail).** [`bench/proofdb.py`](../../../bench/proofdb.py) adds
`cold`, `prefill` and `warm`. It uses `runs.cells` and run helpers, runs one
process at a time, pins one-thread runs to CPU 4 and leaves defaults
unpinned on all available CPUs, records effective `config.threads` and
refuses a mismatch, runs both checkers on every found proof (a rejection or
disagreement is an exit), checks v1 headers/frame boundaries before unioning
(never concatenates opaque files), and writes descriptive walls/work/db
counters only with no factor or geomean field. `bench/test_tools.py` adds
stub `ProofdbTests` (86 tests total green) and `bench/README.md` has the row.

**Cold.** 20 cells × 2 configurations, fresh empty `--db` per cell,
`--seconds 10 --memory 192 --seed 0`, default learned guide. Defaults found
**20/20**, one thread **18/20** (`8ac94bdaadd9`, `c2bf494a61e0` unproved at
the cap, recorded coverage, never retried). All 38 found proofs passed
`470MI check` and `provari check`; all 40 databases exist and verify with
`entries_added > 0`, `root_hits = 0`, `entries_used = 0`,
`ignored_tail_bytes = 0`; no factor.

**Prefill.** All 20 one-thread source DBs verified; frames unioned in sorted
cell order behind one header into a scratch database; union verified; first
compact preserved the live union (3,085,165 entries from 3,800,998 records,
715,833 dead dropped, 76,031,468 → 61,703,348 bytes); second compact was
byte-identical (`08f7ad2a…eccf`); stats health ok.

**Warm.** Held-out 5 at both configurations: **5/5** found each, every proof
accepted by both checkers, root hits 3/5 (`61e7a0c5244b`,
`9a8566095b1f`, `db6a741c723f`) and inner hits for the other two
(`285455b84001`, `c2bf494a61e0`). Root-hit pass: **18/20** at each
configuration, all 40 found and accepted by both checkers, with the two
cold-missed cells (`8ac94bdaadd9`, `c2bf494a61e0`) recording `root_hits = 0`,
positive `entries_added`, a changed copy and warm search nodes; their warm
proofs are still accepted. The base prefill sha256 was unchanged after all
warm runs. Warm runs are reported apart: no warm-vs-cold or warm-vs-provari
factor, no mixed geomean, no ledger row.

**No regression.** `make test-full` green (including slow tests,
unsafe-feature gate and veto); `bench/identity.py --expect
bench/golden/tree-v2.json --cpu 4` matched **48/48**; one-thread
`4445f150cfad` no-db and fresh `--db` have identical counters (mate 14,
nodes 11,631, `child_evals` 128,079, expansions 7,177) and `.pvr` bytes, with
the fresh database adding 2,705 entries and verifying.

## Gates

| Gate | Result | Evidence |
| --- | --- | --- |
| 1 Boundary | pass: only `bench/proofdb.py`, `bench/test_tools.py`, `bench/README.md`, docs and `measurements/plan6/` changed; no product/format/checker/rules/default/dependency/`Cargo.lock` change; `make test`, `make doc`, licence green | `git status`; test logs |
| 2 Tool | pass: 86 tests green; both configurations, argv/CPU pinning, thread mismatch, checker disagreement, frame-union order and non-header rejection, 38/38 checker verdicts; no ratio/geomean fields | `ProofdbTests`; `cold/results.json`, `warm/results.json` |
| 3 Cold | pass: exactly 20×2 runs, fresh DB each, fixed cap/memory/seed, all found proofs accepted by both checkers, every DB verifies with `entries_added > 0`, zero hits/used/tail; coverage 20/20 defaults and 18/20 one thread recorded | [`cold/results.json`](measurements/plan6/cold/results.json), [`cold/proofs/`](measurements/plan6/cold/proofs/) |
| 4 Prefill | pass: 20 sources and union verify; counts add up; two compacts with the second byte-identical; stats health ok; sha256/bytes/reports recorded | [`prefill.json`](measurements/plan6/prefill.json) |
| 5 Warm | **missed root-hit bar**: 18/20 root hits at each configuration, not 20/20 (4 violations in `warm/results.json`); held-out 5/5 both configurations, every found proof accepted by both checkers, base sha256 unchanged, no factor/geomean/ledger row | [`warm/results.json`](measurements/plan6/warm/results.json), [`warm/proofs/`](measurements/plan6/warm/proofs/) |
| 6 No regression | pass: `make test-full` green including slow/unsafe-feature/veto; identity 48/48; one-thread no-db vs fresh-DB counters and `.pvr` bytes equal; no default or score change | [`identity.json`](measurements/plan6/identity.json), [`fresh-db.json`](measurements/plan6/fresh-db.json) |
| 7 Closure | pass: report, measurement README, env/build/results/prefill/proofs, initiative history/status and dashboard updated | this report; docs |

## Scope changes

- **None in product scope.** Detail files added: `bench/proofdb.py`, three
  `ProofdbTests`, `bench/README.md` row, `measurements/plan6/` README,
  env/build/results/prefill/proofs, identity and fresh-db evidence.
- **Closure status wording.** Gate 5 is recorded as missed, not weakened:
  closure notes plan 6 executed with the 18/20 root-hit result; B7 remains
  next.

## Problems

- **Root-hit bar missed (18/20).** The prefill is built from the 20
  one-thread cold databases by plan; the two cells that did not finish on one
  thread at the 10 s cap have no root fact. Warm search from inner hits finds
  both proofs in 2.6–5.3 s and both checkers accept them, but the runs add
  entries, change their copies and are not root hits. This is a real
  consequence of the cold coverage, not a checker or export defect.
- **Cold `--db` per-node cost.** A one-thread cold run with `--db` is slower
  than the same run without it: `c2bf494a61e0` proves in ~7.1–7.8 s with no
  database but exceeds 10 s with a fresh database (both plain and a fresh
  scratch PGO build); accepted proofs go through the coordinator/store path.
  Worth a later store/speed plan; out of this plan's boundary.
- **Committed PGO profile is stale after plans 4–5.** `make release` with
  `pgo/aarch64.profdata` prints 49 mismatch warnings (search/app control-flow
  changes since the profile was trained). Evidence here uses the plain
  bundled release as plans 4–5 did; the profile was not changed (boundary).

## Open parts and missing tests

- **Open:** B7 closure (three audits and closing report). A Direction
  question above asks whether to keep the 18/20 result as recorded or open a
  cold-store fix plan first.
- **Missing tests:** warm root-hit violations are recorded, not asserted as
  success by a stub test beyond the tool's exit; a future test could pin the
  violations field shape. Process-kill/power-loss durability remains B3's
  blind spot; one host, one binary, one cap, no timing factor.

## Next steps

Plan 6's non-root gates are green. If the owner accepts the recorded 18/20
root-hit result, run B7 closure (code/architecture, documentation and
workflow audits, closing report, status and warm/cold evidence). Otherwise a
Direction-approved follow-up plan addresses the cold `--db` overhead before
closure.
