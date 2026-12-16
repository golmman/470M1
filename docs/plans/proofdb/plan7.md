# Plan 7 — B6 follow-up: cold-store overhead and B6 re-read

**Item:** B6 follow-up ([initiative](initiative.md), [report6](report6.md)
Problems). **Session:** plan 2026-12-16, HEAD `33bb5bf`.
**Status:** drafted; not executed. **Report:** [`report7.md`](report7.md);
evidence in `measurements/plan7/`.

## Goal

Remove the cold `--db` overhead that left two one-thread cells unproved at
the fixed 10 s cap, then re-read B6 so cold coverage and the warm root-hit
pass reach 20/20 at both configurations. Keep the search, format, checker,
rules, defaults, crash-safety contract, ruler, score and ledger unchanged.

**Readback.** Goal: the fastest win prover, twice provari at its best.
Headline **0.7345x** provari's time on one thread (host `0aa5dec9aa8f`),
goal **0.2354x** all cores, guard **0.9396x**. This plan moves no headline;
it closes the B6 gap before B7 closure.

**Expected.** Likely positive for `proofdb`, no headline gain. Report 6's
two misses (`8ac94bdaadd9`, `c2bf494a61e0`) hit 10 s with fresh databases;
`c2bf494a61e0` proves in ~7.1–7.8 s without one. The cold path adds a mutex
+ channel send per accepted fact, writer `Store::add`/frame encoding, and a
file sync per commit, on the same pinned CPU as the search. Expect to recover
enough of that ~2–3 s to finish both under 10 s; confidence medium until
the probe names the cost.

## Probes (read-only, from report 6)

| Fact | Value |
| --- | --- |
| Cold one-thread coverage | 18/20; misses `8ac94bdaadd9` (10.060 s, 3,089,408 nodes, 698,929 added, 13,980,656 B) and `c2bf494a61e0` (10.057 s, 3,016,704 nodes, 759,040 added, 15,183,044 B) |
| Cold defaults | 20/20; `c2bf494a61e0` 2.556 s, `8ac94bdaadd9` 1.898 s |
| No-db one-thread | `c2bf494a61e0` ~7.1–7.8 s; fresh `--db` exceeds 10 s |
| Cold code path | `src/app/commands/prove/db.rs` `Sink::accept` locks a mutex and sends each fact; `store/coordinator.rs` writer batches 4096/100 ms; `Store::add` does HashMap dominance; `frame::append` syncs each frame; writer inherits CPU 4 on pinned one-thread runs |
| Tools | `bench/proofdb.py` has `cold`, `prefill`, `warm`; no overhead probe |

## Scope (Detail)

- **Probe first.** On the two missed cells at `--threads 1`, CPU 4, cap
  10 s, 192 MB, seed 0, same session: no-db vs fresh-db repeats with wall,
  utime/stime, entries, frames and syscall counts. Use scratch builds to
  separate (a) sink mutex/channel, (b) writer `Store::add`/encode, (c)
  commit sync cadence. No product change before the cost is named. A
  one-off probe under `measurements/plan7/` is allowed only if extending
  `bench/proofdb.py` adds more surface than needed; state why (PD22).
- **Fix.** Change the narrow app/store seam (and `proofs`/`dfpn` only if the
  sink contract requires it) to cut the measured cost. Keep: one writer,
  v1 format and record bytes, idempotent dominance, crash-safe append/sync,
  entries committed before the root result, drain before output, typed
  errors, `--json` counters and warm snapshot behavior. Do not escape CPU
  affinity. If the probe shows sync cadence is the lever, changing batching
  is allowed only while every committed entry stays durable, the kill/
  truncation/bitflip tests stay green, and the maximum uncommitted window
  is recorded and pinned by a deterministic injected-clock test. Do not
  weaken crash safety to pass a wall gate.
- **Re-read B6.** Run `bench/proofdb.py` as plan 6: cold strong 20 at both
  configurations, fresh empty DB per cell; prefill from the 20 one-thread
  cold DBs; warm held-out 5 and root-hit 20 at both configurations from
  fresh copies; both checkers on every found proof; separate tables, no
  factor/geomean, no ledger row or score change.
- **Docs/report.** `report7.md` opens with the owner summary, records the
  probe, change, B6 re-read and gates; measurement README, env/build/results/
  proofs; `architecture.md` if the coordinator changes; initiative history
  and dashboard say plan 7 done, B7 closure next.

## Steps

0. **Preflight (25 min).** Clean tree; `env.json` (`PD19`); `make
   test-full`, `make doc`, `make oracle`; `make release` digest and data
   digests; `identity.py --expect bench/golden/tree-v2.json --cpu 4` 48/48.
1. **Probe and diagnose (45 min).** Designs: two-cell no-db/fresh-db
   baseline and scratch cost split; record evidence and name the lever.
2. **Implement and test (90 min).** Minimal seam change, unit/contract
   tests, crash-safety tests, fresh-DB identity. Stop if the probe says no
   safe fix reaches the cap.
3. **B6 re-read (90 min).** Cold 20×2, prefill, warm held-out 5 and
   root-hit 20 at both configurations, both checkers.
4. **Regression (45 min).** `make test-full` including slow/unsafe/veto;
   identity 48/48; no-db A/B; existing store/format tests.
5. **Report and docs (35 min).** `report7.md` last; README, env/build/
   results/proofs, history and dashboard.

**Effort** ~5 h. Overrun: cut diagnostic repeats and summaries, never a run,
checker verdict or gate.

## Gates (pre-registered, in order)

1. **Boundary.** Only `store/**`, `proofs/**`/`dfpn/**` (if the sink seam
   changes), `src/app/commands/prove/**`, `tests/proofdb.rs`, optional bench
   tool/tests/README, docs and `measurements/plan7/` change; no
   format/checker/rules/search-default/dependency/`Cargo.lock` change;
   `make test`, `make doc` and licence green.
2. **Cause and mechanism.** Probe records the no-db/fresh-db baseline and
   names the cost with evidence; the change targets that cost. v1 format
   and record bytes are unchanged for the same facts; crash/kill/truncate/
   bitflip tests pass; committed entries are durable and all accepted facts
   are drained before the result; any new batching window is recorded and
   tested deterministically.
3. **Cold coverage.** Exactly 20 cells × 2 configurations at cap 10 s,
   192 MB, seed 0, release bundled binary, default guide, fresh empty DB
   each; **20/20 found at each configuration** (no retry, no new cap); every
   found `.pvr` accepted by both checkers; every cold DB verifies with
   `entries_added > 0`, `root_hits = 0`, `entries_used = 0`,
   `ignored_tail_bytes = 0`; no factor.
4. **Prefill and warm.** All 20 one-thread source DBs and the union verify;
   compact preserves the live union and a second compact is byte-identical;
   held-out 5 reported at both configurations; root-hit **20/20 at each
   configuration** with `root_hits = 1`, `entries_added = 0`, copied DB
   byte-identical, both checkers accepting every exported `.pvr`; base
   prefill sha256 unchanged before/after warm; no mixed geomean,
   warm-vs-cold/provari factor, ledger row or score change.
5. **No regression.** `make test-full` green including slow, unsafe-feature
   and veto; `tree-v2` 48/48 at CPU 4; one-thread no-db vs fresh-db counters
   and `.pvr` bytes identical on `4445f150cfad` and on the two former misses
   when they finish; no-db long-band A/B with shared profile `<= 1.01` and
   identical counters/bytes; no default or score change.
6. **Closure.** `report7.md` opens with the owner summary and maps gates to
   evidence; README, env/build/results/proofs complete; architecture updated
   if changed; initiative history and dashboard say plan 7 done, B7 closure
   next.

**Stop rule.** A wrong accepted proof, missing checker verdict, failed
prefill verify/compact, mutated base, lost committed entry, no-db counter/
byte difference, or a probe showing no safe fix reaches the cap stops; no
gate is weakened and an unproved cell is never hidden or retried at a new
cap. Record a negative before B7 closure.

## Owner questions

None. The probe choice, seam shape, batching policy and tests are Detail,
provided crash safety and no-db identity stay binding; the owner may veto.

## Risks

The writer shares the pinned CPU at one thread, so cutting its CPU matters
as much as cutting I/O. A batching change could weaken the crash contract:
keep the durability tests binding. The change must not move no-db counters
or bytes. Warm root-hit depends on cold coverage: the B6 re-read is the
gate, not a retry or a prefill from another configuration. Profile staleness
after the change is speed plan 8's job.
