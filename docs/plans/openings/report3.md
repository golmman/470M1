# Report 3 — O3: resumable long runs, checkpoints and warm segments

**Plan:** [plan3](plan3.md). **Session:** execution, 2026-12-17.
**Elapsed time:** ~95 min (preflight/tests 10, seam and format 35, app and DB
prefix 25, cost probe 8, identity/regression 22, report/docs 5). **Status:**
executed; gates 1–6 pass; no product score, ruler, default search or claim
moved.

## Owner summary

1. **Did it work?** Yes. Opt-in full-state checkpoints resume the same
   search exactly, recover from a torn tail, and leave the no-option program
   unchanged.
2. **Where are we?** Headline **0.735x** provari's time on one thread
   (previous 0.735x, target below 1.0x, met), goal **0.235x** all cores
   (target 0.5x or less, met here), guard **0.940x** (target 1.05x or less,
   met). This plan moves no score.
3. **Surprise.** A snapshot is about as large as the memory plan: 1.08 GB at
   1024 MB and 4.30 GB at 4096 MB; writing and syncing it took 3.09 s and
   12.32 s (the first unbuffered version took 121 s at 1024 MB).
4. **Needed from you.** Nothing. If you say nothing, plan 4 for O4 (`nf3-d6`)
   starts on the capacity recipe: 4096 MB, a real-disk database, checkpoints
   and chained warm segments.
5. **Next.** Plan 4 for O4 (`nf3-d6`): long run(s) on the chosen mechanism,
   export through the store, recheck with both checkers and record evidence;
   the solve wall remains unbounded by the plan-1 probe.

## Goal and verdict

Goal: build report 1's hybrid without changing the default search — opt-in
full-state checkpoint/resume for exact one-thread pause/resume, warm
proof-database segments as the capacity remedy, measured snapshot cost and an
interval chosen from it, typed validation and torn-tail recovery, and progress
across restarts on `nf3-d6`. **Met.** No rules, table algorithm, `.pvr`/JSONL,
checker, store format, default search, bench set, ledger row or score changed.
No win was claimed; checkpoints and database entries are never claims.

Readback: goal the fastest win prover, twice provari at its best; headline
**0.735x** one thread, goal **0.235x** all cores, guard **0.940x**. No number
moved. Evidence: [`measurements/plan3/README.md`](measurements/plan3/README.md),
[`env.json`](measurements/plan3/env.json),
[`checks.json`](measurements/plan3/checks.json), and the parsed JSON files
beside them.

## What was built

- **Checkpoint seam (`dfpn/checkpoint/`).** An opt-in explicit-frame descent
  mirrors `mid` exactly (`solve_or_pause`) and is used only when
  `--checkpoint`/`--resume` is active; the default recursive search path is
  untouched. A pause happens only at the existing wall tick; the frame stack,
  path, histories, counters, root/live numbers, budget limits, seed, table
  and proof-table slots (including filter state, work bits and replacement
  slots), `mates_kept`, and the learned guide's frames, refresh cache, memo
  entries and counters are captured and restored exactly.
- **Format and crash safety (`checkpoint/codec`).** Versioned header (magic
  `470M1CKP`, version 1, generation, FNV-1a config fingerprint, total length),
  four checksummed sections (metadata, state/frames/guide, table, proofs) and
  a footer; 1 MiB buffered streaming I/O. Files are written to a temporary in
  the target directory, synced, then renamed with a directory sync, keeping
  the previous valid generation as `PATH.prev`. A truncated or stale tail
  falls back to `.prev` and reports it; bad magic/version, header
  fingerprint, section checksum or interior damage is a typed error.
- **Validation and configuration.** `--checkpoint PATH`, `--resume PATH` and
  `--checkpoint-seconds S` with TOML keys, default < file < flag, effective
  values in `--json` and bad values exit 2. Checkpoints carry root FEN,
  attacker, guide, model/network digests, grade, seed, memory and table/
  proof/memo split, eval and move limits, DB path and DB committed prefix;
  mismatches exit 2 naming the field and remedy. Asking above `--threads 1`
  is exit 2. Wall caps restart on resume and are reported, never claimed as
  wall identity.
- **Database prefix.** With `--db`, the checkpoint records the committed
  prefix the run's warm snapshot came from; resume validates that prefix,
  disables compaction on that open and reads only that prefix, so extra facts
  appended later cannot move the resumed trajectory. Checkpoints never write
  `.pvr` or the database.
- **Interval and capacity.** Snapshot cost was measured at 1024 then 4096 MB
  on `nf3-d6` (1.08 GB / 3.09 s and 4.30 GB / 12.32 s; splits 512/511/1 and
  2048/2047/1 MB). The default interval is **300 s**, giving 4.11% stall at
  4096 MB (rule: at most 5% and at least 60 s). Capacity stays 4096 MB with a
  real-disk database and bounded warm segments; no automatic loop was added.

## Evidence and gates

| # | Gate | Result |
| --- | --- | --- |
| 1 | Boundary | pass: changes are the opt-in checkpoint seam/format, app prove/checkpoint/DB-prefix plumbing, tests and docs; no rules, algorithm/table, proof/store format, checker, default search, bench set, ledger or score change; `make test`, `make doc`, licence green; no new `unsafe`; `Cargo.toml`/`Cargo.lock` unchanged |
| 2 | Snapshot cost | pass: 1024 MB 1,078,417,198 B, 3,090 ms; 4096 MB 4,299,642,670 B, 12,320 ms (two runs each, default model guide, splits recorded); default interval 300 s gives 1.03% / 4.11% stall; `cost.json` |
| 3 | Format and crash safety | pass: header/fingerprint/checksum and field-mismatch tests; truncated/corrupt tails recover the prior generation and report it; bad magic/version/checksum typed exit 2; SIGKILL during a temp write left the earlier checkpoint byte-identical and resumable; DB prefix required, extra facts ignored; checkpoints never write proof/DB |
| 4 | Exact resume and neutrality | pass: at `--threads 1` core completes with identical nodes, child evals, expansions, root numbers, memo counters and `.pvr` bytes for unchecked, checkpointed uninterrupted (10 generations) and stop+resume; model memo state and digest mismatch tested; logging and alternate intervals leave counters identical; `--threads 2` requests exit 2 |
| 5 | Capacity and progress | pass: two chained 4096 MB real-disk segments on `nf3-d6`: segment 1 added 1,858,779 facts (37.2 MB), segment 2 loaded 1,858,767 prior entries and added 214,742 facts; both verified clean with tail 0, no win and no proof; roots/fills recorded in `segments.json` |
| 6 | Regression, licence and closure | pass: baseline/candidate match counters and `.pvr` bytes on three guard cells and default model `core`; `identity.py` tree-v2 48/48; `make test-full` green including veto (9 accepted, 1 control rejected); `make doc` and licence green; no score/ledger/milestone claim; measurements free of raw transcripts and large files; report, history, status and dashboard updated |

## Scope changes, problems and open parts

- Cost probes used `--seconds 1` and `--checkpoint-seconds 0.001` with the
  default learned guide to write one generation then stop at the cap, so the
  measured splits use `needed = 2 MB`; the measured bytes match the memory
  plan plus header/state/filter overhead.
- The first codec wrote the large sections through an unbuffered generic
  writer and took 121 s for 1.08 GB; wrapping the file in 1 MiB buffered I/O
  fixed it (3.09 s / 12.32 s). This affects only the opt-in checkpoint path.
- The two warm segments above are bounded by a 10 s stop cap, not
  `proofs_full` (report 1 puts 4096 MB fill at ~41–47 min); they demonstrate
  loading prior facts, adding new facts and clean verification, not a full
  capacity cycle. `proofs_full` stop/drain itself is existing `prove --db`
  behaviour.
- The PGO profile was not retrained: no speed A/B or score row is booked and
  the boundary fixes the tree; the release build shows profile warnings on
  the changed guide-error/checkpoint functions. Snapshot cost was measured
  with this release binary itself.
- Snapshot size plus a same-size temporary during replacement needs about
  8.6 GB free for 4096 MB checkpoints; the previous-generation file is a hard
  link (same inode), so it does not double steady-state storage.
- Multi-thread exact resume remains a non-goal (exit 2); multi-thread survival
  uses the existing DB warm segments.

## Missing tests and next steps

No missing tests for O3. Open: the solve wall of both target positions is
still unbounded; the next evidence is O4 (`nf3-d6`) on the chosen mechanism,
then O5 (`start`). Next plan: plan 4 for O4.
