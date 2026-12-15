# Report 7 — V5: the child-list cache (negative at the probe)

**Plan:** [plan7](plan7.md). **Session:** execution, 2026-12-14.
**Elapsed time:** ~35 min (preflight 5, host re-baseline rows 18, probe
build and census 10, profile split 5, gates/docs the rest). The plan's
6.5 h estimate included a candidate, A/A, A/B and rows that the probe stop
skipped.
**Status:** executed; **V5 negative at gate 3**. Candidate reverted,
`pgo/` untouched, no ledger row.

## Owner summary

1. **Did it work?** No. The child-list cache probe misses its hit-rate bar:
   at the 4 MB cap it hits 49–58% of revisits, below the required 60%.
2. **Where are we?** On this host's re-read the baseline is 0.746x provari's
   time on one thread (booked 0.735x was plan 6 on the older host), goal
   0.221x (15/24), guard 0.940x (3/3); all three remain below target.
   Re-baselined: previous host -> this host.
3. **Surprise.** Revisits are common (28–31%) and moves are modest
   (median 12–14), but a full template still costs 12 bytes per move, so a
   4 MB direct-mapped table holds only 8,192 positions with a 32-move cap —
   too few for the 60% hit floor.
4. **Needed from you.** Nothing. Commit the measurement evidence if wanted
   (Detail); no Direction question remains. If you say nothing, `proof-db`
   is next.
5. **Next.** `proof-db`. V5 is recorded negative, the candidate is reverted
   and no proof, profile, ledger row or score changed.

## Goal and verdict

Goal: measure V5's child-list cache probe first; adopt only if the three
long cells pass gate 3 and the keep A/B. **Not met:** gate 3's hit-rate rule
missed on all three cells (best 4 MB hits: `dfc0` 51.3%, `1051` 48.8%,
`db6a` 58.1% of re-expansions, bar 60%). The stop rule records V5 negative
and reverts the candidate. Gate 1's preflight is green; gates 4–8 were not
run after the probe stop.

## Results

Evidence: [`measurements/plan7/`](measurements/plan7/README.md), gates in
[`gates.json`](measurements/plan7/gates.json).

| Reading | Value | Evidence |
| --- | ---: | --- |
| Host / pin / build | `59e85b8531f6`, CPU 4; `4a5d7e5b…`, profile `72a4722e…` | [`env.json`](measurements/plan7/env.json), [`builds/`](measurements/plan7/builds/) |
| Preflight | `make test-full` green, differential 0/0, `make release` reproduces `4a5d7e5b…`, `tree-v2` **48/48** | [`builds/preflight.json`](measurements/plan7/builds/preflight.json) |
| Probe build | counters equal release on 3/3 cells, 0 mismatch warnings | [`probe/build.json`](measurements/plan7/probe/build.json) |
| Re-expansion share | **28.4% / 30.9% / 28.6%** (`dfc0` / `1051` / `db6a`) | [`probe/census.json`](measurements/plan7/probe/census.json) |
| Move counts | median **14 / 12 / 14**, max **51 / 48 / 44** scored moves | same |
| Template layout | 16 B header + **12 B/move**, cap 32 => **400 B/slot** | same |
| 4 MB slots | 8,192 | same |
| 4 MB re-expansion hits | **51.3% / 48.8% / 58.1%** (bar **>= 60%**) | same |
| 1 / 2 MB re-expansion hits | 37.7–41.4% / 43.1–48.8% | same |
| Overall expansion hit, 4 MB | **14.6% / 15.1% / 16.6%** | same |
| Pure rule-module Ir share (upper bound) | **44.9–48.7%** (plus pure lines in expand/evaluate 1.1–1.2%) | [`probe/profile/split.json`](measurements/plan7/probe/profile/split.json) |
| **Gate 3** | **failed (hit rate); V5 negative** | [`gates.json`](measurements/plan7/gates.json) |

**Why it misses.** The full template must carry the child's 64-bit hash and
its move + pure-facts word per legal scored move: 12 bytes, as compact as
the exact-match design allows. Median 12–14 moves but max 44–51 means a
fixed slot at cap 32 (400 bytes) fits only 8,192 slots in 4 MB; the reuse
distribution needs more capacity than that to hit 60%. Shrinking the cap
raised slot count but skipped more positions and fell to 43% hit. The
fallback of caching fewer pure facts would still need the per-move hash and
is wider with an Effect, not narrower.

**Position-pure work.** Callgrind on 1M child evals attributes 44.9–48.7%
of Ir to the pure rule modules (`atomic-movegen`, `moves/`, `board.rs`,
`types.rs`), plus 1.1–1.2% pure lines directly in `expand.rs`/`evaluate.rs`.
That is an upper bound on cacheable work because pure rules are also called
from replay, simulation and open-group. Gross would clear 2.0% even so
(0.45 × 0.15 ≈ 6.8%), but gate 3 requires both clauses and the hit-rate one
failed.

## Host re-baseline (PD19, diagnostics only)

The baseline binary `4a5d7e5b…` was re-read on this host before any probe:
all claims accepted by both checkers ([`rebased/`](measurements/plan7/rebased/)).

| Line | Reading | Coverage |
| --- | ---: | --- |
| Headline `goal-v1` strong, `--threads 1`, CPU 4 | **0.7464** | 17/20 (3 unstable, 20/20 found) |
| Guard `--guide hand`, CPU 4 | **0.9395** | 3/3 |
| Goal `best-v1` strong, defaults, `0-7` | **0.2210** | 15/24 (4 capped by provari, 5 unstable) |

Long band: 0.8350 = node ratio 0.878 × time per node 0.9595; the search
tree and per-node cost agree with plan 6 on the new host. No row is booked.

## Scope changes

- **None in product code.** The candidate implementation was written and
  then reverted whole (`git diff` clean outside `measurements/plan7/`), as
  the stop rule requires; `pgo/` was never copied or retrained.
- **Probe layout is one choice (Detail).** The plan left the template
  encoding to the execution; the simulation used a compact 16 B header +
  12 B/move layout, cap 32, fixed slots, and the direct-mapped power-of-two
  slot rounding that the candidate would use. The recorded simulation also
  includes the other caps and sizes in `probe/census.json`.
- **Profile split is an upper bound (Detail).** Callgrind self Ir by source
  module; pure rules outside `children`/`evaluate` are included, so the
  gross figure is not presented as a net estimate.

## Problems and open parts

- The plan's expected 1–4 MB hit range (40–65% of revisits) is reproduced
  at the low half (49–58% at 4 MB); the gate's 60% floor assumed a narrower
  entry than a full exact-match template allows.
- A variable-length/arena cache or storing a smaller child key would change
  the pre-registered design and was not tried; the stop rule forbids growing
  past 4 MB.

## Missing tests

- None added: the probe stop came before candidate implementation was kept;
  correctness/identity gates were not extended with a cache contract.

## Next steps

1. **`proof-db`** (`PD27`, `PD28`), the next milestone.
2. **Owner commit** of the plan 7 measurement evidence and docs.
3. No V5 retry is proposed; a future revisit would need a different cache
   shape (e.g. a smaller per-entry footprint) and its own probe.
