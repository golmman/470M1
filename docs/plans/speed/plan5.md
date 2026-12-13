# Plan 5 — V3: the `atomic-movegen` ask

**Item:** V3 ([initiative](initiative.md)), report 4 next 1
([report4](report4.md)). **Session:** 2026-12-13, HEAD `6c00f47`.
**Status:** done; `W11` filed; gate 3 miss. **Report:** [`report5.md`](report5.md); evidence `measurements/plan5/`.

## Goal

Name the `atomic-movegen` costs the refreshed binary shows on the long band,
set a measured per-call target for a castling-rights fast path in the child
effect, and file `wishlist4.md` with those targets. No product source, pin,
profile or row change; integration stays an owner-triggered plan (`M7`).

**Readback.** Goal: the fastest win prover, twice as fast as provari at its
best. Headline **0.7551x** on one thread (host `0aa5dec9aa8f`), goal **0.2404x**
all cores, guard **0.9549x** at target. This plan moves no product number: its
gain lands only after a release and an integration plan.

**Expected.** The pre-refresh sampled profile (12 long cells, `probe-lt`)
names `child_effect_with_occupancy` **2.50%** self and `castling_rights_after`
**1.23%** plus **0.70%** inlined; the crate's own frames are **2.10%** by
area, and inlined fragments land in ours, so they do not add. A rights fast
path at half the helper's cost is **~0.5–1.0%** of long-band wall; the crate
ceiling is **~1–2%**. Confidence medium on the cost, low on the saving.

**Notebook questions.** *Per-host profiles:* no. The profile holds
branch counts, not timings; at `--threads 1` the same commit and arguments
give the same weights on every aarch64 machine, so one per CPU family is the
rule ([gotchas](../../gotchas.md)). The one host-dependent ingredient is the
two default-thread runs in `pgo/train.json`; pinning `--threads` there is a
separate lever (candidate `V8`). *Restore the m4 profile:* no; the old
profile is stale by tree (`8e5134c`, dirty 10), not by host, and read 0.9075
against the refreshed 1.0 long, so restoring costs ~9%. *Revisit plans 2 and
3:* V4 is already answered by report 3's isolation build — split layout with a
refreshed profile 0.9093 against the refresh alone 0.9075, **+0.2%**, still
negative. V2's negative is host-specific; its re-read belongs on the other
host as the noted `plan2a`.

## Probes (read-only, this session)

| Fact | Value |
| --- | --- |
| Host | `0aa5dec9aa8f`, 8 CPUs (0–3 Icestorm, 4–7 Firestorm), 16 KB pages; pin CPU 4; defaults `0-7` |
| HEAD / binary | `6c00f47`, docs-only after the profile's `483b30e`; release `01343361…fd2c32` = plan 4's adopted digest |
| Committed profile | `pgo/aarch64.profdata` `52cd23a5…`, commit `483b30e`, 10 runs, 0 mismatch warnings |
| Old sampled profile | [`measurements/probe/profile/functions.md`](measurements/probe/profile/functions.md), `probe-lt` (pre-refresh, line tables); shares above |
| Crate child effect | `child_effect_with_occupancy` is allocation-free and view-copy-free; the cost is the rights helper (four `from` + four capture `to` tests, up to six `piece_on` reads on a capture), the key delta and the capture blast |

## Design (Detail, recorded)

1. **Pin and session.** Single-thread runs `taskset -c 4`; defaults `0-7`;
   one process at a time. A host change re-probes and re-reads the lines first
   (`PD19`).
2. **Re-read the sampled profile on the adopted binary.** Build a debug-info
   copy of the release tree with the committed profile (`52cd23a5…`, 0
   mismatch warnings), gate it by counters and wall against `01343361…`, then
   `bench/profile.py record` on `dfc0`, `1051`, `db6a`, 5 repeats, CPU 4. List
   `atomic_movegen::*` self and the per-call costs; the tool is tested
   (`PD22`) and the line-tables copy is plan 3's gated probe shape.
3. **Per-call census.** On the ten-FEN probe, `callgrind` counts instructions
   for `castling_rights_after` and `child_effect_with_occupancy` per call and
   calls per node, as wishlist 2 did. The target is those facts at the
   proposed shape's cost: a rights table indexed by origin (one load and one
   AND for a non-capture), an early return when the rights are already zero,
   and the existing capture/post-blast path.
4. **Ask rule.** A second item is filed only if it is `atomic_movegen::*`, has
   a measured self share `>= 0.3%` of node time (or a material per-call
   cost), and a cheaper shape is plausible without a semantic change. At most
   three items. Parity with provari is recorded as "no ask", not padded.
5. **Write `wishlist4.md`.** Home:
   [`../movegen/wishlist4.md`](../movegen/wishlist4.md) (the `M7` protocol's
   home; cross-linked here). Each ask: why, proposal, acceptance (exact
   equality on the differential corpus and seeded play-outs, a per-call
   instruction target, no key or `ZOBRIST_VERSION` change), priority and
   decisive experiment. It is a request, not a plan; integration only by an
   owner-triggered plan.
6. **No product change.** No source, pin, `PROVENANCE.md`, profile or ledger
   row. No prover-side diagnostic copy: it would be `MD5` material; the
   wishlist states the crate-side shape only.

## Steps

0. **Preflight (20 min).** Clean tree; `make test-full`; `make release`
   digest `01343361…`; `identity.py --expect bench/golden/tree-v2.json --cpu
   4` 48/48; oracle, tablebases, `env.json`.
1. **Probe (75 min).** Design 2–3; gates 3–4.
2. **Other costs (30 min).** Design 4; gate 5.
3. **Wishlist (45 min).** Design 5; gate 6.
4. **Report (45 min).** `report5.md`, measurement README, initiative history,
   dashboard status; no ledger row.

**Effort** ~3.5 h. Overrun: drop `db6a` and the third ask; never gates 1–4.

## Gates (pre-registered, in order)

1. **Correctness.** `make test-full` green; `tree-v2` 48/48 for the release
   and probe binaries at CPU 4; every claim accepted by `470MI check` and
   `provari check`; `.pvr` bytes equal on the probe cells. A veto stops the
   plan.
2. **Same search.** The probe binary has the release binary's `found`, `mate`,
   `nodes`, `child_evals` and `expansions` on every probe cell; `.pvr` bytes
   equal. A difference stops it.
3. **Probe build.** The debug-info copy's counters are identical and its
   5-repeat wall is within 0.004 of the release binary on the probe cells; 0
   mismatch warnings; profile `52cd23a5…`. A miss profiles by symbol only and
   records the blind spot.
4. **Census.** `castling_rights_after` and `child_effect_with_occupancy` have
   per-call instruction counts and calls per node; the counts reproduce within
   1% on a second pass. A miss is recorded, not estimated.
5. **Ask rule.** Every item passes design 4 and has a decisive experiment; at
   most three; no item without a measured cost. A wishlist that fails the
   rule is cut.
6. **Deliverable and report.** `wishlist4.md` states for each ask the
   measured cost, target, acceptance and priority, and says it is a request,
   not a plan. `git diff` outside `docs/` is empty; the pin, `PROVENANCE.md`
   and `pgo/` are untouched; no ledger row. `report5.md` carries the owner
   summary, measured costs, targets, wishlist and next step.

## Stop rule

If no crate cost passes the ask rule, V3 closes with a "no ask" finding and
`proof-db` is next. A tree difference at gate 2 stops the probe build. No pin
change, no source change, no row. The train-list pin (`V8`) is not part of
this plan.

## Owner questions

**Direction — V3 or the profile train-list pin first?** Recommendation:
**V3**, as pre-registered. The notebook's questions are answered above: one
profile per CPU family, no m4 restore, no V4/V2 re-read on this host. The one
real profile defect is the two default-thread runs in `train.json`; pinning
`--threads` and retraining is a separate data lever (candidate `V8`, expected
0–0.5%, cheap A/B) that can follow V3 or wait. If you say nothing, plan 5 is
V3; `V8` is proposed after report 5.

## Risks and non-goals

The initiative's, plus: the sampled shares are pre-refresh; the execution
re-reads them on the adopted binary. The per-call census is a target, not a
measured win; the wishlist may be a single item and its gain is small. No
change to nodes, proofs, the checker, the ruler, the profile or any default;
no x86 tuning; no fork or path dependency of `atomic-movegen`.
