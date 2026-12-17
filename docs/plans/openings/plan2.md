# Plan 2 — O2: interruptible runs, partial results and inspection

**Item:** O2 ([initiative](initiative.md)).
**Session:** plan 2026-12-17, HEAD `b970ccb`. **Status:** planned.
**Report:** [`report2.md`](report2.md); evidence in `measurements/plan2/`.

## Goal

Make long `prove` runs interruptible and inspectable without changing the
search. SIGINT/SIGTERM stops at the next clock tick, drains and commits the
proof database, writes a `.pvr` only if a win was found, emits a partial
result (root, fills, counters, database state, stop reason) and exits
cleanly; a kill leaves the database and any written proof intact. Progress
carries the fields O1 lacked (evals, expansions, live DB facts/bytes, and a
final line for every stop, including `proofs full`). Add a progress-cadence
option via CLI, TOML and `--json`. No score, milestone, search or format
change.

**Readback.** Goal: fastest win prover, twice provari at its best. Headline
**0.735x** one thread (target <1.0x, met), goal **0.235x** all cores (target
<=0.5x, met here), guard **0.940x** (target <=1.05x, met). No score moves;
this serves O3–O5.

**Expected.** Positive capability, no speed/tree change. A stopped run ends
within one wall tick (<=1,024 nodes per thread) and the drain; normal runs
keep identical counters, `.pvr` bytes and `tree-v2`.
High confidence on identity/integrity; medium on timing and progress cost.

## Probes (read-only, from report 1 and the tree)

- No signal handling or dependency; `Budget`/`Store` stop seams exist; `dfpn::tick` and `tick_together` poll every 1,024 nodes; `ProofSink::stopped` is only the writer-error flag.
- Hardcoded 1 s progress lacks evals, expansions, DB state, stop reason and interrupted flag; `proofs full` between ticks never logs; final JSON lacks fills.
- `solve` returns `None` on stop; the path drains/encodes only on `Some`; `db stats` is read-only/tail-tolerant, no live-read check; no progress option; bench tools send no signals.

## Scope (Detail, recorded)

- **Signals (app only).** Register SIGINT/SIGTERM to one shared atomic via a
  maintained GPL-compatible safe crate (e.g. `signal-hook`, exact-pinned,
  >=7 days; licence gate, `Cargo.lock`); no `unsafe`, logging or allocation
  in a handler; install once before a search; target-correct where signals
  are absent; latch a second signal.
- **Stop seam.** Pass an external stop handle into `Dfpn` (default never),
  checked only at the existing clock tick, single and threaded; set it to
  stop the budget and shared stop. No per-node read, node-order change or
  wider crate surface.
- **Progress/inspection.** Extend `Progress` with evals/expansions; the app
  observer adds lock-free DB counters (facts added, committed entries/bytes)
  and emits one final sample/stop line with reason (win, refuted, deadline,
  evals, proofs full, interrupted).
- **Config.** Add `--progress-seconds S` / `[prove] progress_seconds = S`
  (positive finite seconds, default `1.0`, default < file < flag) to the
  wall tick; bad values exit 2; effective value in `--json`.
- **Result.** Keep existing fields; add `stop`, `interrupted`, root, fills,
  iteration, counters and drained DB state. Interrupt uses the same
  drain/encode path: proof only on a found win, else target absent/untouched;
  print result; exit 0; store/writer errors stay exit 3. An entry is never a
  claim.
- **Evidence.** Integration tests plus a one-off driver under
  `measurements/plan2/` (PD22: no tool sends signals, parses series or reads
  a live DB): SIGINT/SIGTERM, kill -9, live `db stats`, normal identity,
  verify/stats and checker verdicts; scratch DBs/logs stay out of git.
- **Non-goals.** Checkpoint/resume, snapshots, search order, move-limit/speed
  options, `.pvr`/proofdb format, rules, checker, defaults, bench
  sets/rulers/ledger rows, new subcommands/DB commands.

## Steps

0. **Preflight (20 min).** Clean tree; `env.json` (PD19); `make test`, `make
   doc`, `make oracle`; release/data digests.
1. **Seam and config (40 min).** Pin the signal crate; add stop handle, tick
   checks, progress fields, stop reason, live DB counters and cadence option;
   tests first for error paths and logging/config neutrality.
2. **Interrupt/inspection tests (60 min).** Real-binary SIGINT/SIGTERM at
   `--threads 1` and defaults, with/without `--db`/`--proofs`; partial result,
   no proof without a win, drain/verify; kill -9 leaves frames/proofs intact;
   live `db stats`; progress fields and final line per reason; log neutrality.
3. **Evidence (40 min).** Driver on a bounded long search (`nf3-d6`, 192 MB,
   capped): interrupted series, live inspection, post-stop verify, kill
   recovery; `checks.json`, `env.json`, README; no win claimed.
4. **Regression (40 min).** `make test-full`, `make doc`, licence;
   `identity.py --expect bench/golden/tree-v2.json --cpu 4` 48/48; one-thread
   counters/`.pvr` bytes unchanged on fixtures; default/guard unchanged.
5. **Report/close (30 min).** `report2.md` last with owner summary and
   evidence map; history/status and dashboard say plan 2 done, next plan 3
   (O3) sized by report 1's hybrid recommendation, starting with snapshot
   cost measurement.

**Effort** ~3–4 h. Overrun: cut timing/cadence cases, never a signal/kill,
identity, integrity or checker gate.

## Gates (pre-registered)

1. **Boundary.** Only the search stop/progress seam (`dfpn/**`,
   `progress.rs`), app prove/signal/config/log plumbing, a safe signal
   dependency in `Cargo.toml`/`Cargo.lock`, tests, docs and
   `measurements/plan2/` change; no rules, algorithm/table, proof/store
   format, checker, default, bench set, ledger or score change; `make test`,
   `make doc` and licence green; no new `unsafe` in our code.
2. **Graceful stop.** SIGINT and SIGTERM each stop a running search within
   one tick plus drain, exit 0 and print one valid partial result with stop,
   root, fills, counters and drained DB state; no `.pvr` without a win;
   a found win still writes its proof; DB verify passes with `entries_added`
   equal to the result and no ignored tail; same at defaults and `--threads 1`.
3. **Kill safety.** After kill -9 during a search with `--db` and `--proofs`,
   `db verify` passes, every committed frame and any earlier proof is intact,
   no temp proof remains, and a following run opens, appends and verifies; an
   uncommitted batch may be absent and is recorded, never called corruption.
4. **Progress/config/inspection.** Progress carries evals, expansions, root,
   fills, live DB facts/bytes and stop reason; every stop emits the final
   line; live `db stats` during a run is health ok with a consistent prefix
   (transient ignored tail allowed and recorded), and post-stop stats/verify
   match the result; the flag/key defaults 1.0, rejects bad values (exit 2),
   resolves default < file < flag and appears in effective `--json`; logging
   at `-q`, info, debug and alternate cadence leaves one-thread counters
   identical.
5. **No trajectory regression.** Without signals, `tree-v2` 48/48 at
   `--threads 1`; one-thread counters and `.pvr` bytes match the pre-change
   baseline on identity/bench fixtures; default and guard searches unchanged;
   `make test-full` green including slow/unsafe-feature/veto; no scoreboard,
   ledger, milestone or claim change.
6. **Licence and closure.** Dependency is GPL-compatible, >=7 days old and
   exact-pinned; licence gate green; any copy has provenance; `report2.md`
   opens with the owner summary and maps gates to evidence; measurement
   README/env/checks complete with no raw transcripts or large DBs; history,
   status and dashboard updated.

**Stop rule.** Any normal-run counter/`.pvr` difference, `tree-v2` miss,
signal not stopping within the bound, lost/corrupt committed DB state or
proof after interrupt/kill, wrong checker verdict, or licence/boundary breach
stops. No gate is weakened or retried at a new cap; no win is claimed from a
partial result, entry or checkpoint.

## Owner questions

None. Signal mechanism, stop seam, progress fields, cadence option and driver
are Detail; the owner may veto. Direction stays report 1's order: O2 now,
then O3 sized by the hybrid recommendation.
