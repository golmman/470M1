# Initiative: `openings` — long runs, checkpoints and the two opening proofs

**Serves:** milestone `nf3-d6` (a `.pvr` for the position after `1. Nf3 d6`,
White to move, accepted by both checkers) and then `start`; the growth path
combines `parallel` and `proofdb`
([`architecture.md`](../../architecture.md#growth-paths)).
**Opened:** 2026-12-17. **Status:** open; plans 1–3 executed (scale probe
and estimate, [report1](report1.md); interruptible runs and inspection,
[report2](report2.md); resumable checkpoints and warm segments,
[report3](report3.md)); next plan 4 (O4 `nf3-d6` proof).
**Direction (2026-12-17, owner):** `nf3-d6` is an intermediate towards
solving the starting position, where checkpoints will be needed. The
workstreams are a measurement and estimate of the size of the endeavour,
resumable checkpoints, interruptible runs, and statistics and inspection.
Recommended and accepted order: measure first, then interruptible runs and
inspection, then the resume design sized by the probe, then the proofs.

## Goal

Prove both opening milestones — first `nf3-d6`, then `start` — on top of
`parallel` and `proofdb`, while making long searches survivable and
inspectable: a run can be interrupted without loss, resumed across process
restarts from durable state, and its progress and stored facts read while it
runs and after it stops. A found win exports a `.pvr` that both checkers
accept; a database entry or checkpoint is never a claim.

## Evidence at opening

- `proofdb` closed 2026-12-16 ([report8](../proofdb/report8.md)): durable
  crash-safe facts, warm reads, exports checked. It stores proven facts only,
  not search state; resumable search and checkpoints were an explicit
  non-goal.
- `g1f3 d7d6` is the position after `1. Nf3 d6`, White to move
  (`rnbqkbnr/ppp1pppp/3p4/8/8/5N2/PPPPPPPP/RNBQKB1R w KQkq - 0 2`); it is a
  child of the starting-position tree, so its proven facts reuse warm.
- The search stops when its proof table fills (`proofs_full`). At 192 MB the
  proof share is 63 MB at the 10 s split, about 5M entries, while the proof
  database gathered 3.86M records over 20 ten-second runs; long runs meet a
  memory ceiling before a wall ceiling, and a checkpoint alone does not lift
  it.
- Existing instruments: one-second progress lines (nodes/s, root
  proof/disproof, table/proof fill, iteration, proofs full), final JSON
  counters, `db stats/verify/compact/export`, `line`. No signal handling, no
  partial-result capture, no search-state snapshot or resume, and no
  move-limit flag on the CLI.

## Done definition

Every claim and export is accepted by `470MI check` **and** `provari check`;
a disagreement stops.

1. **Scale and estimate (O1).** A measured probe of both target positions
   records rates, fill and root-number growth and states an order-of-magnitude
   estimate for search size, wall time and memory, the capacity verdict
   (`proofs_full`), the resume-design recommendation and the remaining effort.
2. **Interruptible runs and inspection (O2).** SIGINT/SIGTERM stops a search
   at the next tick, drains the proof database, writes the proof only if a
   win was found, prints a partial result (root numbers, fill, counters,
   database state) and exits cleanly; a kill leaves the database and any
   written proof intact. Progress carries the fields the probe needed; flags
   and TOML keys follow FR1 with effective values in `--json`. Normal
   completion keeps the current search trajectory.
3. **Resumable long runs (O3).** The mechanism chosen by O1 — full-state
   checkpoint/resume, bounded warm segments on the proof database, or both —
   survives interruption and restart, validates its format and configuration
   with typed errors, recovers from torn or corrupt tails without corrupting
   earlier state or proofs, and makes progress across restarts on a probe
   position. The capacity remedy is chosen and shown. At `--threads 1` a
   checkpointed completed run has the same total counters and `.pvr` bytes as
   an unchecked run, and resume continues the same trajectory; logging and
   checkpointing never move an uninterrupted trajectory.
4. **`nf3-d6` (O4).** A `.pvr` for `g1f3 d7d6`, White to move, accepted by
   both checkers, exported through the store and rechecked; evidence records
   host, wall, memory, facts and segments. No wall cap for the milestone;
   bench rows keep their own caps, and no ledger row is booked unless a speed
   default changes.
5. **`start` (O5).** A `.pvr` for the starting position, White to move,
   accepted by both checkers, reusing stored facts where valid; evidence as
   O4.
6. **Regression guard.** Without the new options the program is the current
   one: `tree-v2` 48/48 at one thread, one-thread counters and `.pvr` bytes
   identical, default and guard searches unchanged, `make test-full` green,
   licence gate green.
7. **Closure (O6).** Closing report, the three audits, status and evidence;
   architecture and growth path updated.

## Non-goals

Changing the search, node order, defaults, `.pvr`/JSONL, checker, rules or
`atomic-movegen` (a resume or checkpoint path may add opt-in state, never a
different search); a speed ledger factor or ruler/set/cap change;
distributed, network or shared-multi-process search; exact resume of a
thread interleaving at more than one thread; training-data export;
scheduler or corpus features.

## Items

| # | Item | Content |
| --- | --- | --- |
| O1 | **Scale probe and estimate** | plan 1: read-only long-run probes of `nf3-d6` and `start`; rates, fills, root trend, database facts, warm-segment comparison; estimate and resume recommendation |
| O2 | **Interruptible runs and inspection** | graceful stop on signal, drain and partial result, progress fields, tests; no trajectory change |
| O3 | **Resumable long runs** | design and build the mechanism O1 recommends; format, crash safety, capacity remedy, resume validation, one-thread identity gate |
| O4 | **`nf3-d6` proof** | long run on the chosen mechanism; export `.pvr`; both checkers; evidence |
| O5 | **`start` proof** | same, reusing stored facts |
| O6 | **Closure** | audits, docs, status, evidence |

## Risks

| Risk | Mitigation |
| --- | --- |
| A resumed run finds or exports a false win | exports walk stored facts and both checkers decide; an entry or checkpoint is never a claim; one-thread resume identity pinned by counters and `.pvr` bytes |
| Checkpoint or pause corrupts state or changes the tree | atomic temp-and-rename writes with checksums and recovery tests; snapshot under pause; unchecked and checkpointed trajectories compared at one thread |
| The proof table fills before the proof is found | O1 measures fill time and memory need; O3 chooses larger memory, reload into larger tables or database-backed segments |
| Snapshot size or write cost stalls the search | measure snapshot bytes and wall at the chosen memory; set the checkpoint interval from that, not a guess |
| Warm segments redo too much work | O1 compares a continuous run with a chained warm-segment run; the recommendation follows the reading |
| Long runs cost days with no estimate | O1 is a bounded probe that stops at its cap and reports uncertainty; a longer decisive probe is a new pre-registered plan |
| Scope drifts into search speed | openings adds capabilities only; scoreboards and ledger rows stay untouched unless a default changes |

## History

| Date | Session | Result |
| --- | --- | --- |
| 2026-12-17 | opening | opened on the owner's Direction; `nf3-d6` is an intermediate toward `start`; probe-first order approved; plan 1 drafted ([plan1](plan1.md)) |
| 2026-12-17 | execution | plan 1 executed: no win found; 192 MB hits `proofs_full` at 229 s / 290 s, 4096 MB not full in 600 s (proofs 19% / 22%); warm segments cut work ~33% but change the trajectory; hybrid resume recommended; no finite solve estimate; next plan 2 (O2) ([report1](report1.md)) |
| 2026-12-17 | execution | plan 2 executed: signals stop/drain/result exit 0; progress fields and final stop line; `--progress-seconds`; kill safe; tree-v2 48/48 and counters/proof bytes equal; no score moved; next plan 3 (O3) ([report2](report2.md)) |
| 2026-12-17 | execution | plan 3 executed: opt-in full-state checkpoint/resume with explicit frames, versioned checksummed format, `.prev` torn-tail recovery, DB prefix validation, typed mismatches, 300 s default interval from 1.08 GB/3.06 s at 1024 MB and 4.30 GB/12.33 s at 4096 MB; exact one-thread identity incl. model memo, stop+resume, 10 generations; two chained 4096 MB real-disk warm segments; no win/score moved; next plan 4 (O4) ([report3](report3.md)) |
