# Plan 4 — F4: progress logging

**Item:** F4. **Session:** plan → execution. **Status:** proposed
(2026-11-28). **Successor:** [`report4.md`](report4.md).

## Goal

Add FR3: the search emits a `Progress` snapshot to an `Observer` at fixed
wall ticks; the app formats it to stderr with levels, `--log LEVEL`, `-q` and
`-v`, plus a final summary. stdout stays the result only. Logging is
trajectory-neutral and costs no measurable default-path `instructions:u`.
**No search or proof change.**

## Probes (read-only, 2026-11-28)

| Fact | Value |
| --- | --- |
| Base | `fc5f130` (`finish foundation plan3`); no `Observer`/`Progress`/logger |
| Tick | `dfpn::tick` stops at `limit`/`eval_limit`; the wall deadline is read every 1024 nodes, so progress can ride that branch |
| Live root | `root_numbers` is set only after `solve`; the root loop's current `(proof, disproof)` is not stored |
| Fill | `Table::fill()` samples the table; `Proofs::taken()` exists, no denominator |
| Call sites | 9 `Dfpn::try_new` sites: 6 unit, app, 2 integration |
| CLI | only global `--config`; no levels; config text and counters are pinned by tests, not logging |

## Shape

**Search layer, `src/progress.rs`.** `Progress` is a plain snapshot:
`elapsed: Duration`, `nodes`, `evals`, `expansions`, `root:
Option<(u32, u32)>`, `table_fill: f64`, `proofs_fill: f64`, `proofs_full:
bool`, `iteration: Option<u32>` (from `shorten`'s pass). `Observer` has
`fn progress(&mut self, &Progress)` and `fn active(&self) -> bool` (default
`true`); `Noop` returns `false` and does nothing. Implement it for
`&mut T where T: Observer`. `Dfpn` becomes `Dfpn<O: Observer = Noop>`; every
method moves to `impl<O: Observer> Dfpn<O>` and `try_new` takes the observer.
All call sites pass `Noop` except the CLI.

**Tick.** Keep the existing order exactly: `limit`/`eval_limit` first, then
the 1024-node wall branch. Add `started`, `next_progress` and a 1 s constant.
In the wall branch, if the deadline has not stopped the search and
`now >= next_progress`, advance it and, only if `observer.active()`, build
the snapshot and call the observer. No per-node allocation, formatting or I/O.

**Live root and fill.** Add `live_root`, updated at each root-level `combine`
in `mid`; reset at the start of every `solve`, so a new `shorten` pass does
not show the old pass's numbers. Add `Proofs::fill()` = `taken() / entries`.
`root_numbers` and `proofs_full()` keep their final meaning. Both are
observational; neutrality tests guard them.

**App layer, `src/app/log.rs`.** `Level` is `error < warn < info < debug`
(lowercase display, `FromStr`/serde, default `info`). A `Logger` holds level,
command and start instant; it implements `Observer`, is active only from
`info`, and writes to stderr, ignoring write errors. Formatting is pure and
lives here:
`<elapsed.1f>s <level> <command>: <message>`; progress message
`<compact nodes> nodes <compact rate>/s root <p>/<d> table <pct>% proofs
<pct>%`, appending ` iteration N` and ` proofs full` when present; `root -`
before the first combine. `prove` logs one final `info` summary (`win in N` or
`no win`, nodes, child evals) even when no tick fired; `debug` adds a start
line and final root numbers. Errors keep today's `error: ...` line.

**CLI and config.** Add global `--log LEVEL` (`Option<Level>`), `-q` and
`-v`; the three conflict (clap, exit 2). Precedence default < `[log] level` <
flag; `-q` is `error`, `-v` is `debug`. Add the `[log]` table to
`ConfigFile` and `log: Level` to every command config, resolved once in
`app::run`; `ProveConfig`'s default is `Info`. Every effective config gains
`"log"`, and the pinned text line gains `log=info` (alphabetical,
`json=false log=info memory=192 ...`). Other commands show the level but
emit no progress.

## Steps

1. Baseline: `git archive fc5f130` to `/tmp/470M1-base`, release build,
   sha256, guard counters.
2. `src/progress.rs`, `lib.rs`, `Dfpn<O>` and the 9 call sites; compile tests.
3. Tick, live root, `Proofs::fill`; cadence and neutrality unit tests.
4. `src/app/log.rs`, levels, formatter, stderr writer and pure-line tests.
5. CLI `--log`/`-q`/`-v`, `[log]` config, resolution and effective config;
   update the pinned config strings and whole-object expectations.
6. `prove` wiring (`&mut Logger`, drop the search, final summary); no other
   command output change.
7. Tests; architecture map, [`report4.md`](report4.md) and
   `measurements/plan4/`; gates and guard row, no ledger row.

## Tests (pre-registered)

- **Formatter:** exact progress and summary lines from constructed snapshots
  (no wall dependence); `-` root, iteration and proofs-full suffix.
- **Levels:** the four names parse; bad flag and bad TOML value are exit 2
  naming the key; `-q`, `-v` and `--log` conflicts are exit 2.
- **CLI:** `-q` keeps errors only; default `info` gives a final summary;
  `debug` adds its lines; stdout with `--json` is still exactly one JSON line;
  progress is on stderr only; a mate-in-1 has one summary and no tick.
- **Cadence:** a `dfpn` unit test sets `next_progress` into the past (private
  field), runs a >1024-node search with a recording observer and gets events;
  `Noop` records none; a second tick does not fire before the next 1 s.
- **Neutrality:** `core` at `--evals 200000` and a completed `core` at
  `--seconds 10` give identical counters at `-q`, default and `debug`; the 3
  guard cells at `--evals 200000`.
- **Contract:** `Noop`, a recorder and the logger share the seam suite; the
  source guard still passes.

## Gates (pre-registered; correctness first)

1. **Correctness.** `make test-full` passes (fast and ignored tests,
   `unsafe-feature`, veto: 9/9 accepted, control rejected; differential 0/0).
   Guard `.pvr` are byte-identical to
   `measurements/plan3/guard/proofs/candidate/*.pvr` and accepted by both
   checkers. Any disagreement vetoes.
2. **Counters and determinism.** Every completed guard search has the plan 3
   product: `core` 14 / 350,430 / 3,896,430 / 191,557; `1eb80b92f92c` 18 /
   68,692 / 904,368 / 53,237; `db6a741c723f` 20 / 3,553,009 / 44,828,946 /
   2,487,550 (`mate/nodes/child_evals/expansions`); `counters_identical` for
   all three cells in the row.
3. **Tests.** `make test` and `make doc` clean; the source guard passes; no
   new `unwrap`/`expect` outside tests; every new flag, key, conflict and exit
   path has a test.
4. **Measurement.** Guard set, `--baseline-bin` row, 5 interleaved repeats,
   10 s, 192 MB, 1 thread. Copy both binaries into one fresh directory on one
   filesystem (plan 2's finding); record both sha256s and the directory. Pass
   if cand/base geomean is `<= 1.01`; else one same-session rerun decides, a
   second miss blocks. `core` cachegrind
   `Ir` `<= +0.5%` vs base, one run each, no `--seconds`. Diagnostics: `core`
   `Ir` at `-q`, default and `debug`; 5× `deep-win` wall at `-q` vs default;
   mate-in-1 `Ir`; median of 20 startup walls.
5. **Scope.** Diffs are the progress seam, logger, CLI/config log plumbing,
   observational root/fill accessors, tests and docs. No `Cargo.toml`/
   `Cargo.lock` change; no search decision, guide, evaluation, table, proof
   encoding, checker rule or existing default change; no driver change.

## Non-goals and risks

Out of scope: F5/F6/F7, a log file or structured logs, progress in
`check`/`line`/`bench`, and new dependencies.

- **Progress in the hot path** would cost `Ir` and can move the tree: only
  the 1024-node tick builds a snapshot; `active()` is false when quiet.
- **A wall deadline plus logging** is not counter-identical when the cut is
  reached: completed searches are the neutrality unit; censored searches are
  reported, never used as a counter fixture (`PD2`).
- **A formatter can drift:** pure golden lines and a CLI stderr assertion
  pin both.
- **The config-shape change** touches pinned output: update exact text and
  whole-object tests together, and say so in the report.
- **The same-filesystem rule is unenforced** by the driver (report 3, open
  decision): copy both binaries manually and record it; no driver change.

**Session (~2.5 h):** baseline 15, seam 45, logger 30, CLI/config 30, tests
35, measurement 15, report 10.
