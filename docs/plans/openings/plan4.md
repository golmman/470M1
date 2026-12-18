# Plan 4 — O7: decomposed-proving feasibility

**Item:** O7 ([initiative](initiative.md), `PD29`).
**Session:** plan 2026-12-18, HEAD `2f5a5c3`. **Status:** planned.
**Report:** [`report4.md`](report4.md); evidence in `measurements/plan4/`.

## Goal

Measure, without product code, what O8–O10 must be built to: whether a
manually split proof joins into one `.pvr` both checkers accept when every
job is too small for a single run, at what work against one run and warm
segments; how hard `nf3-d6`'s two-ply leaves are; how much RAM the store
costs per fact; and how large a root proof gets against the checkers' 20M
position limit. Correct report 1's memory split.

**Readback.** Goal: fastest win prover, twice provari at its best. Headline
**0.735x** one thread (target <1.0x, met), goal **0.235x** all cores (target
<=0.5x, met here), guard **0.940x** (target <=1.05x, met). No score moves;
serves O7, then O8–O10 and O4.

**Expected.** The split joins on the bench position at 1.5–3x one run's
nodes; the store costs 70–94 B of RAM per fact; most `nf3-d6` two-ply leaves
stay unproven in 5 min at 4096 MB, so the top tree must grow deeper than two
plies. A failed join or a near-root leaf difficulty is a result, not a stop.

## Scope (Detail, recorded)

- **Binary.** Fresh `make release` (the built binary predates plan 2).
  All job runs pin `--seconds` so the split is fixed.
- **Bench position.** `c2bf494a61e0`
  (`rnb1kbnr/ppppq1pp/8/4ppN1/3P4/8/PPP1PPPP/RNBQKB1R w KQkq - 0 1`),
  `--threads 1 --seconds 120`. The plan-session probe on the old binary
  read: proofs full at 4 and 8 MB, proved at 16 MB (mate 29, 3.26M nodes).
  Rule: `M_job` is the largest of {4, 8} MB that stops on `proofs_full`,
  `M_one` the smallest of {16, 32, 64} that proves; if none fits, take
  `8ac94bdaadd9` by the same rule.
- **Arms on the bench position**, each on a fresh scratch store:
  one run at `M_one`; warm segments at `M_job` until found (cap 20);
  split at `M_job`. Split: the attacker move is the one-run proof's root
  move; every defence gives a leaf (attacker to move), each a
  `prove --db` job. A leaf that stops unproven gets one warm re-run, then
  is split: its attacker moves in `legal_moves` order, each with all
  defences as leaves, until one move has every leaf proven. Caps: 6 plies,
  500 jobs. Join: `prove ROOT --db` at `M_job --proofs join.pvr`, then
  `db export ROOT`; both checkers on both files.
- **`nf3-d6` leaves.** Triage: every White move and every Black reply, each
  leaf `--memory 1024 --seconds 5`, default threads, one store. `W*` is the
  White move with the most proven replies, ties by the lowest sum of
  log2 root proof numbers. Deep: each unproven reply under `W*` as one
  4096 MB job on the same real-disk store, default threads,
  `--seconds 300`, with `--proofs`.
- **RAM.** `nf3-d6`, 4096 MB, `--seconds 600`, default threads, with and
  without a fresh real-disk `--db`; poll `/proc/PID/status` `VmHWM` and
  `VmRSS` every second.
- **Driver.** One-off `measurements/plan4/driver.py` (PD22: no tool runs
  jobs over a top tree; it is O9's prototype). Moves and child FENs come
  from a scratch `children` binary over `atomic_470m1::position`,
  `legal_moves`, `play`, `to_fen` and `status` (our rules layer; no Python
  chess library is installed and a third rules implementation could
  disagree); its source is kept in `measurements/plan4/children/`, built
  outside the workspace. Parsed JSON only; scratch
  stores, proofs and logs under `/workspace/plan4-scratch`, deleted after
  recording.
- **Non-goals.** Any change under `src/`, `crates/`, `bench/`, `scripts/`
  or the workspace `Cargo.toml`;
  a manager, store index or checker change; an `nf3-d6` claim; a score,
  ledger or default change.

## Steps

0. **Preflight (20 min).** Clean tree apart from docs; `env.json` (PD19:
   host, cgroup limit, disk); `make test`, `make release`, `make oracle`;
   digests.
1. **Split correction (15 min).** Recompute report 1's splits with the
   `× threads` term (`prove.rs:45`) and check them against its runs'
   `memo_mb`; add a dated correction line to report 1 pointing to report 4.
2. **RAM (25 min).** The two 600 s runs; bytes per fact = (with-db
   `VmHWM` − without) / facts added.
3. **Bench position (90 min).** Confirm `M_job`/`M_one`; run the three arms;
   record per arm runs or jobs, nodes, evals, wall, peak RAM, store entries,
   plies used, join result, `.pvr` positions and both verdicts.
4. **`nf3-d6` leaves (130 min).** Triage, choose `W*`, run deep jobs; record
   per leaf found, mate, root numbers, fills, stop, facts, `.pvr` positions
   and both verdicts for each found leaf.
5. **Proof size (15 min).** Positions written per `.pvr` against facts and
   nodes, from step 3, step 4 and the veto fixtures; a lower bound for the
   `nf3-d6` root proof against 20M.
6. **Report (30 min).** `report4.md` with owner summary; history, status,
   dashboard; O8–O10 scope adjusted by the verdicts.

**Effort** ~5.5 h. Overrun: triage at 3 s, deep jobs on the 10 replies with
the lowest proof numbers; never cut a checker run or the join.

## Gates (pre-registered)

1. **Boundary.** Only `docs/` and `measurements/plan4/` change; `make test`
   green; no raw transcripts, stores or `.pvr` files committed.
2. **Integrity.** Every run exits 0 with its config recorded; every store
   passes `db verify` with tail 0 before deletion; no panic or OOM kill,
   or the kill is recorded with its RAM reading.
3. **Correctness.** Every `.pvr` written goes to both checkers. The checkers
   disagreeing stops the plan. Both rejecting a joined proof is a finding
   (cycle or counter), recorded with the reason. No milestone claim.
4. **Verdicts.**
   - *Join:* **works** if both accept the joined proof and split nodes are at
     most 3x one run's; **works, costly** above 3x; **fails** if unproven
     within the caps or rejected.
   - *Warm segments:* proved within 20 segments or not, with nodes against
     one run.
   - *Leaves:* **two plies viable** if at least half of `W*`'s replies prove
     in 300 s; **deeper tree** if fewer, with the unproven leaves' root
     numbers below a tenth of report 1's `nf3-d6` root at 600 s; **leaves as
     hard as the root** otherwise.
   - *RAM:* **store must leave RAM (O8)** above 16 B per fact.
   - *Size:* the lower bound below 20M, or not.
5. **Closure.** Report, measurement README/env/checks, history, status and
   dashboard updated; next plan named.

**Stop rule.** A checker disagreement, a lost committed store entry, or a
boundary breach stops. No cap is raised to rescue a verdict; no win is
claimed from a leaf, an entry or a partial join.

## Owner questions

None. Positions, sizes, caps, the split rule and the driver are Detail; the
owner may veto. Next: plan 5 for O8 (disk-indexed store), shaped by this
plan's verdicts.
