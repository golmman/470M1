# Report 2 — O2: interruptible runs, partial results and inspection

**Plan:** [plan2](plan2.md). **Session:** execution, 2026-12-17.
**Elapsed time:** ~50 min (preflight/build 10, implementation/tests 20,
evidence/regression 15, report/docs 5). **Status:** executed; all gates pass;
no score or milestone moved.

## Owner summary

1. **Did it work?** Yes. SIGINT and SIGTERM stop a long search cleanly, save
   the proof database, print a partial result and exit 0; live inspection
   works, and a hard kill leaves committed state and earlier proofs intact.
2. **Where are we?** Headline **0.735x** provari's time on one thread
   (previous 0.735x, target below 1.0x, met), goal **0.235x** all cores
   (target 0.5x or less, met here), guard **0.940x** (target 1.05x or less,
   met). No score moved.
3. **Surprise.** None: every one-thread counter and proof file matched the
   old binary, and the progress snapshot already carried evals and expansions
   from the foundation work.
4. **Needed from you.** Nothing. If you say nothing, plan 3 (resumable long
   runs) starts, following report 1's hybrid recommendation.
5. **Next.** Plan 3 for O3: measure snapshot size and write cost first, then
   build the chosen resume mechanism and its capacity remedy.

## Goal and verdict

Goal: make long `prove` runs interruptible and inspectable without changing
the search. **Met.** Signals stop at the wall tick, drain the database, write
a proof only on a win, emit a partial result with stop reason, root, fills,
counters and drained database state, and exit 0; a hard kill leaves committed
frames and earlier proofs intact; progress carries evals, expansions and live
database counters; `--progress-seconds` resolves through CLI, TOML and `--json`.
No score, milestone, search trajectory or proof format changed.

Readback: goal the fastest win prover, twice provari at its best; headline
**0.735x** one thread, goal **0.235x** all cores, guard **0.940x**. No number
moved. Evidence: [`measurements/plan2/README.md`](measurements/plan2/README.md),
[`env.json`](measurements/plan2/env.json),
[`checks.json`](measurements/plan2/checks.json), and the run JSONs beside it.

## What was built

- **Signals (app only, `src/app/signal.rs`).** `signal-hook` is pinned
  `=0.4.6` (MIT OR Apache-2.0, 47 days old; `Cargo.lock` adds
  `signal-hook-registry` and `errno`). On Unix, `Stop::install` registers
  SIGINT and SIGTERM to one `Arc<AtomicBool>`; a second signal latches the
  same flag and does not interrupt the drain. No `unsafe`, logging or
  allocation is in our handler; non-Unix compiles the latch as never set.
  Installation fails as a typed exit-3 error.
- **Stop seam (`dfpn`).** `Dfpn::set_stop` takes the optional stop latch; the
  default is never. It is read only at the existing wall tick: the single
  thread's 1,024-node branch and the shared-thread flush branch. Seeing it
  sets the budget and shared stop and marks the search interrupted. Helpers
  clone the latch; the default `false` path keeps the pinned one-thread tree
  byte-identical. `Dfpn::set_progress_every` sets the cadence (default 1 s).
- **Progress, config and result.** `Progress` already had evals and
  expansions, so the log now prints them beside the existing root, table and
  proof fill, plus lock-free live database counters (facts added, committed
  entries and bytes; `db -` without a database). Every stop—win, refuted,
  deadline, evals, proofs full or interrupted—emits one final progress line
  with `stop <reason>`; the existing summary stays. `--progress-seconds S`
  and `[prove] progress_seconds = S` accept finite positive seconds (default
  `1.0`), reject bad values with exit 2, resolve default < file < flag and
  appear in the effective `--json` config. The result keeps all existing
  fields and adds `stop`, `interrupted`, `root` (always, null before a
  combine), `table_fill`, `proofs_fill`, `iteration`, and
  `db.facts_added`/`entries`/`bytes`; a stopped non-win still drains the
  database and leaves an existing proof untouched.
- **Live database counters (`store::Coordinator::Live`).** The writer
  publishes committed entries/bytes from its own counters after each commit,
  without scanning the live map or locking the search; the app adds its
  accepted-fact count. `db stats` remains the external read-only view.

## Evidence and gates

| # | Gate | Result |
| --- | --- | --- |
| 1 | Boundary | pass: changes are the signal latch/dependency, stop/progress seam, app prove/config/log plumbing, store live counters, tests and docs; no rules, algorithm/table, proof/store format, checker, default, bench set, ledger or score change; `make test`, `make doc`, licence green; no new `unsafe` in our code |
| 2 | Graceful stop | pass: SIGINT defaults and SIGTERM `--threads 1` on `nf3-d6` 192 MB stop with exit 0, `stop: interrupted`, `interrupted: true`, root/fills/counters/drained DB state, no proof without a win, `db verify` ok with zero ignored tail; post stats entries/bytes match the result; pre-existing proof untouched in a separate run; tests cover both signals at default threads and 1 thread |
| 3 | Kill safety | pass: SIGKILL during a run left 34,717 committed entries / 694,472 bytes verified with zero ignored tail; a following run opened, loaded, appended 5,811 facts and verified; no temp proof; integration test also checks an earlier MATE1 proof stayed byte-identical |
| 4 | Progress/config/inspection | pass: progress lines carry evals, expansions, root, fills and `db facts_added/entries/bytes`; the final line names every reason (unit test covers all six); live `db stats` during a run read healthy ok; flag/key default `1.0`, bad values exit 2, precedence and effective JSON tested; `-q`/info/debug and cadences `0.05`/`1`/`10` s give identical one-thread counters |
| 5 | No trajectory regression | pass: `identity.py --expect bench/golden/tree-v2.json --cpu 4` 48/48; baseline/candidate counters and `.pvr` bytes equal on the three guard cells and default model `core`; `make test-full` green including slow, `unsafe-feature` and veto (9 accepted, 1 control rejected); no ledger, scoreboard or claim change |
| 6 | Licence and closure | pass: `signal-hook =0.4.6` is GPL-compatible, exact-pinned and 47 days old; licence gate green; no copied source; report, measurement README/env/checks and status/history/dashboard updated |

## Scope changes, problems and open parts

- `Progress` already contained `evals` and `expansions` from foundation plan 4;
  the plan's "extend Progress" became extending the log formatting and the
  app observer with live database counters.
- The tiny-memory integration probe hit `deadline` before the proof table
  filled (1 MB proves only ~10% full in 5 s because a full table slows the
  search). The `proofs full` final-line path is pinned by the formatter and
  `stop_reason` tests plus the existing `dfpn` proofs-full tests; the long
  `nf3-d6` 192 MB proof-full time remains report 1's 229 s reading, not
  re-run here.
- Non-Unix signal behaviour is compile-gated and not exercised on this host.

## Missing tests and next steps

No missing tests for O2. Next: plan 3 (O3), starting with snapshot
size/write-cost measurement at 1024 MB then 4096 MB as report 1 recommends,
then the hybrid checkpoint/warm-segment mechanism and one-thread identity
gate.
