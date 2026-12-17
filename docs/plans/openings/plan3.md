# Plan 3 — O3: resumable long runs, checkpoints and warm segments

**Item:** O3 ([initiative](initiative.md)).
**Session:** plan 2026-12-17, HEAD `605ea2e`. **Status:** planned.
**Report:** [`report3.md`](report3.md); evidence in `measurements/plan3/`.

## Goal

Build report 1's hybrid without changing the default search: opt-in full-state
checkpoint/resume for exact pause/resume within a segment, and bounded warm
proof-database segments as the capacity remedy across restarts when proofs
fill. Measure snapshot bytes and write cost at 1024 MB then 4096 MB, and set
the interval from that reading. Resume validates format/config with typed
errors, recovers torn or corrupt tails without corrupting earlier state or
proofs, and advances `nf3-d6` across restarts. At `--threads 1` a
checkpointed completed run has the same total counters and `.pvr` bytes as an
unchecked run, resume continues its trajectory, and checkpointing/logging
never move an uninterrupted trajectory. No score, ruler, default or claim
changes.

**Readback.** Goal: fastest win prover, twice provari at its best. Headline
**0.735x** one thread (target <1.0x, met), goal **0.235x** all cores (target
<=0.5x, met here), guard **0.940x** (target <=1.05x, met). No score moves;
serves O3, then O4–O5.

**Expected.** Positive capability, no speed gain; snapshot cost is unmeasured
and may be high, so the interval follows measurement.

## Scope (Detail, recorded)

- **Checkpoint seam (search, app wires).** The descent is a Rust call stack,
  not serialisable frames; `Dfpn` keeps table, proofs, filter, path, history,
  counters, guide/memo. Add an opt-in snapshot at the existing wall tick only:
  stop/pause and capture complete state, including explicit descent frames;
  no per-node read or default change. Exact resume is at `--threads 1`; asking
  above that is exit 2, and multi-thread survival uses warm DB segments.
- **Config and CLI.** Add opt-in `--checkpoint PATH`, `--resume PATH`,
  `--checkpoint-seconds S` with TOML keys, default < file < flag, `--json`
  effective values, bad values exit 2. Checkpoints carry root identity,
  attacker, guide/model/network digest or hand/none, grade, seed, memory split
  and move/eval limits; mismatch names field and remedy. Wall caps restart and
  are reported, never claimed as wall identity.
- **Format and crash safety.** Versioned header, config fingerprint,
  generation and checksummed sections; atomic temp-and-rename with file/dir
  sync, keeping the previous valid generation. A torn/corrupt tail recovers
  the last complete generation and reports it; interior corruption, bad
  version/magic or checksum is a typed error. Checkpoints never write `.pvr`
  or DB. With `--db`, they record its committed prefix and resume requires it,
  so extra warm facts cannot change the trajectory.
- **Interval.** Measure bytes and stop-to-resume wall at 1024 then 4096 MB
  on a bounded `nf3-d6` probe; set the default interval so the stall is at
  most 5% of it (at least 60 s), recording cost and choice; flag overrides it.
- **Capacity.** Choose 4096 MB memory with a real-disk DB and bounded warm
  segments: a segment ends on `proofs_full` (or checkpoint/stop), drains,
  writes `.pvr` only on a win and exits 0; the next `prove --db` loads
  committed facts into a fresh table. Show progress across two chained
  segments on `nf3-d6`, claiming no win without both checkers; no automatic
  loop or search change.
- **Evidence.** Integration tests plus a one-off driver under
  `measurements/plan3/` (PD22: no tool covers this; promote if reusable): cost
  probe, identity/rejection, torn/corrupt tails, crash during write, signal
  plus resume, two warm segments. No scratch files in git; record host, sizes,
  costs, digests.
- **Non-goals.** Exact multi-thread resume; changing search, defaults,
  `.pvr`/JSONL, checker, rules, `atomic-movegen`, DB format, scoreboards,
  ruler or ledger; distributed search; automatic infinite loops.

## Steps

0. **Preflight (25 min).** Clean tree; `env.json` (PD19); `make test`,
   `make doc`, `make oracle`; release/data digests; RAM/disk for 4096 MB and
   scratch DBs.
1. **Seam and format (90 min).** Explicit descent frames, encoder/decoder,
   atomic generations and validation; tests first for torn tail, corruption,
   mismatch and crash safety; default path untouched.
2. **Resume and segments (70 min).** CLI/TOML/JSON, typed errors, continue at
   one thread, DB prefix validation, immutable proofs/DB; tests for signal
   plus resume and two chained segments.
3. **Cost and interval (35 min).** Bounded `nf3-d6` probes at 1024 then
   4096 MB; measure snapshot bytes, encode/write/fsync and stop-to-resume
   wall; set the interval by the rule; if 4096 MB is too costly, record it and
   choose the longer interval or explicit boundary; never guess.
4. **Identity gates (40 min).** At `--threads 1`, compare unchecked,
   checkpointed-uninterrupted and stop+resume on a deterministic completed
   fixture: identical nodes, evals, expansions, memo counters, root numbers
   and `.pvr` bytes; multiple generations; logging and interval neutrality.
5. **Progress evidence (40 min).** One-off driver on `nf3-d6`: interrupt and
   resume across restarts, and chain two warm segments on real disk; record
   counters, root/fills, DB stats/verify, ignored tails, sizes/costs and
   checker verdicts for any win.
6. **Regression and report (35 min).** `make test-full`, `make doc`, licence;
   `identity.py --expect bench/golden/tree-v2.json --cpu 4` 48/48; default
   and guard unchanged; `report3.md` last with owner summary and evidence;
   update history, status and dashboard, next plan O4.

**Effort** ~5–6 h. Overrun: cut extra generations or the 4096 MB chain; never
crash validation, identity, integrity or checker gates.

## Gates (pre-registered)

1. **Boundary.** Only checkpoint seam, app plumbing, tests, docs and
   `measurements/plan3/` change; no rules, algorithm/table, proof/store
   format, checker, defaults, bench set, ledger or score change; `make test`,
   `make doc` and licence green; no new `unsafe` in our code.
2. **Snapshot cost.** Bytes and write wall measured at 1024 and 4096 MB on
   `nf3-d6` with splits recorded; default interval set by the 5%/(>=60 s)
   rule; cost and choice in the report.
3. **Format and crash safety.** Header/fingerprint/checksum tests pass; wrong
   root, guide/digest, seed, grade, memory/limits, version or checksum gives a
   typed cause and remedy; torn/corrupt tail recovers the prior generation;
   crash during write leaves earlier checkpoint, DB and proof intact; resume
   checks the DB prefix and never writes DB or proof.
4. **Exact resume and neutrality.** At `--threads 1` on a deterministic
   completed fixture, unchecked, checkpointed-uninterrupted and stop+resume
   agree exactly on nodes, evals, expansions, memo counters, root numbers and
   `.pvr` bytes; multiple generations stay identical; logging and alternate
   intervals leave counters identical; multi-thread request is exit 2.
5. **Capacity and progress.** Two chained warm segments at 4096 MB on real
   disk load prior facts, add new facts, verify clean and show progress
   without a false win; any win exports through the store and passes both
   checkers; an entry or checkpoint is never a claim.
6. **Regression, licence and closure.** Without new options `tree-v2` 48/48;
   one-thread counters and `.pvr` bytes match baselines on guard/default
   fixtures; default/guard unchanged; `make test-full` green; no
   ledger/score/milestone claim; no unjustified dependency; measurements free
   of raw transcripts/large files; report, history, status, dashboard updated.

**Stop rule.** Any counter/`.pvr` difference, trajectory divergence, lost or
corrupt committed DB state or proof, wrong checker verdict, or licence or
boundary breach stops. No gate is weakened or retried at a new cap; no win is
claimed from an entry, checkpoint or partial segment.

## Owner questions

None. Format, flags, interval, segment procedure and driver are Detail; owner
may veto. Direction stays: O3 now (report 1's hybrid), then O4 `nf3-d6`, O5
`start`.
