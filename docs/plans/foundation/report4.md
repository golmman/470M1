# Report 4 — F4: progress logging

**Item:** F4. **Plan:** [`plan4.md`](plan4.md) (2026-11-28).
**Session:** execution, 2026-11-29. **Status:** complete, owner commits.

## Goal and verdict

Emit a `Progress` snapshot from the search to an `Observer` at wall ticks;
format it to stderr with levels, `--log LEVEL`, `-q`, `-v` and a final
summary. Keep stdout result-only, logging trajectory-neutral, and default-path
`instructions:u` within +0.5%. No search or proof change.

**Met.** The search has a `Progress`/`Observer` seam and a `Noop` default; the
app formats and writes stderr lines. Counter fixtures and `.pvr` bytes are
unchanged, both checkers accept all guard proofs (6/6 here, 9/9 fixtures plus
the control in the veto), the deciding guard row is geomean **0.9950** (gate
`<= 1.01`), and `core` cachegrind `Ir` is **+0.2808%** (gate `<= +0.5%`). The
first guard attempt missed on host noise and the one allowed rerun decided.

## What was built

**Search (`src/progress.rs`, `dfpn`, `proofs`, `table`).**
`Progress` is a plain `Copy` snapshot: elapsed, nodes, evals, expansions,
live root, table and proof fill, proofs-full and shorten iteration.
`Observer` has `progress` and an `active` default true; `Noop` is inactive and
does nothing; `&mut T` forwards both calls. `Dfpn<O: Observer = Noop>` owns an
observer, and `try_new` takes it. The 1 s sample rides the existing 1024-node
wall branch, after the node/eval limits, and builds nothing unless the
observer is active. `live_root` updates at root-level `combine` and is reset
by every `solve`; `Proofs::fill()` is `taken / entries`; `root_numbers` keeps
its final meaning. No search decision, table policy or proof encoding moved.

**App (`src/app/log.rs`).** `Level` is `error < warn < info < debug`, lowercase
`Display`/`FromStr`/serde, default `info`. `Logger` holds level, command and
start; it is active from `info`, writes stderr and ignores write errors.
Formatting is pure: `<elapsed.1f>s <level> <command>: <message>`; progress is
`<nodes> nodes <rate>/s root <p>/<d> table <pct>% proofs <pct>%` plus
` iteration N` and ` proofs full`; the root is `-` before a combine. `prove`
always logs one `info` summary (`win in N, …` / `no win, …`, nodes, child
evals) even with no tick, and `debug` adds the start line and final root
numbers. The old `error: …` line is unchanged.

**CLI and config.** Global `--log`, `-q` and `-v` conflict in clap (exit 2);
precedence is default < `[log] level` < flag, resolved once in `app::run`.
Every command config gained `log`, so every effective config shows it. The
pinned text line is now
`evals=none guide=hand json=false log=info memory=192 proofs=none seconds=none seed=0`.
`check`, `line` and `bench` show the level but emit no progress; no log file,
structured log or new dependency.

Two shapes go past the plan's literal text:

- `-q` and `-v` also have long forms `--quiet` and `--verbose`; the plan named
  only the shorts. Clap names the conflict on either form.
- `Table::fill_sample(most)` was added after the first `Ir` reading (below).
  `Table::fill()` still samples up to 65,536 clusters for the filter's rebuild
  estimate; progress reads 4,096 clusters, enough for an integer percentage.

## Gates

1. **Correctness — passed.** `make test-full` passed (fast and ignored tests,
   `unsafe-feature`, veto: 9/9 fixtures accepted, control rejected;
   `measurements/plan4/test-full.txt`). The three guard `.pvr` are
   byte-identical to
   `measurements/plan3/guard/proofs/candidate/*.pvr` (`guard/cmp.txt`) and
   accepted by `470MI check` and `provari check` (`guard/claims.json`). No
   disagreement.
2. **Counters and determinism — passed.** Every completed search in both
   guard rows (30 base + 30 candidate runs) has the plan 3 product:
   `core` 14 / 350,430 / 3,896,430 / 191,557; `1eb80b92f92c` 18 / 68,692 /
   904,368 / 53,237; `db6a741c723f` 20 / 3,553,009 / 44,828,946 / 2,487,550
   (`mate/nodes/child_evals/expansions`); `mismatches: []` in
   `counters.json`.
3. **Tests — passed.** `make test` and `make doc` are clean; the source guard
   passes; no new non-test `unwrap`/`expect`; every new flag, key, conflict
   and exit path has a test. The option-to-test map is below.
4. **Measurement — passed on the deciding rerun.** Guard set, both binaries
   copied to `/tmp/470M1-plan4-bin` on one filesystem, 5 interleaved repeats,
   10 s, 192 MB, 1 thread. The first row read 3/3 but geomean 1.0728, a miss;
   the one pre-registered same-session rerun read 3/3 and **0.9950** (gate
   `<= 1.01`) and is the gate row. Both rows are kept. `core` cachegrind `Ir`
   base 5,980,229,347, cand 5,997,024,149, **+0.2808%** (gate `<= +0.5%`),
   same counters. Diagnostics: `core` `Ir` at `-q` −0.0435% and at `debug`
   +0.0005% against default; mate-in-1 `Ir` +0.7379%; 5 deep-win walls `-q`
   vs default median 5.2345 / 5.1920 s (ratio 1.0082); median of 20 startup
   walls 11.645 → 11.225 ms (ratio 0.964).
5. **Scope — passed.** No `Cargo.toml`/`Cargo.lock` change. Diffs are the
   progress seam, logger, CLI/config log plumbing, observational root/fill
   accessors, tests and docs. No search decision, evaluation, guide, table
   policy, proof encoding, checker rule or default changed; no driver change.
   `scope.txt` records the paths.

## Problems and findings

- **The first `Ir` reading missed the hot-path gate.** Before the table
  sample change, `core` read 6,032,536,602 against 5,980,229,347,
  **+0.875%**; at `-q` the same binary was +0.237%. The difference was the
  `info` ticks under cachegrind: each tick sampled 65,536 table clusters,
  about 2.2M instructions. Progress now samples 4,096 clusters; the filter's
  rebuild estimate keeps the full sample, so no trajectory or fill semantics
  moved. The fixed candidate is +0.2808%.
- **The guard row is noisy at the short cells.** The first final row was 3/3
  with factors 1.1742 / 1.0497 / 1.0017 (geomean 1.0728); the rerun read
  0.9603 / 1.0255 / 1.0002 (geomean 0.9950), with identical counters and
  proof bytes. `1eb80b92f92c` medians moved 0.1131/0.1328 → 0.1208/0.1160;
  this is the same ~0.1 s instrument limit plan 3 recorded, not a code path.
- **Cachegrind stretches a 0.5 s search to ~40 s.** That makes the `info`
  cadence visible in `Ir` while the native default path has no core tick at
  all; the diagnostic `-q`/default/debug split is the honest view. A future
  cadence change must re-measure this, not just the counters.
- **`Dfpn` remains one large file.** The seam grows it to 79 KB; the module
  split is F5's work, not hidden here.

## Tests

`tests/logging.rs` is new:

- exact formatter lines from constructed snapshots (root `-`, iteration,
  proofs-full), the summary and root lines;
- the four level names, bad flag and bad TOML value (exit 2, naming the
  key/flag), and all three flag conflicts (exit 2);
- `-q` keeps errors only; `info` gives one summary on a mate in one; `debug`
  adds the start and root lines; progress is stderr-only and `--json` stdout
  is exactly one line;
- neutrality for `core` at `--evals 200000`, completed `core` at
  `--seconds 10`, and `easy-win`/`deep-win` at `--evals 200000`, at `-q`,
  default and `debug` — identical counters and root.

Unit tests: `progress.rs` runs the seam contract on `Noop`, a recorder and
`&mut T`; `dfpn.rs` runs a real >1024-node search with a recorder, checks a
second tick waits a second, checks `Noop` is inactive, and checks `solve`
resets `live_root`; `app/log.rs` runs the same contract on `Logger` and pins
its level activity. `tests/config.rs` and the defaults fixture pin `log`.
`tests/prover.rs` and `tests/bench_cells.rs` pass `Noop`.

## Option-to-test map

| Rule | Tests |
| --- | --- |
| formatter goldens, suffixes | `app::log::tests::progress_lines_are_exact`, `summary_and_root_lines_are_exact` |
| four levels parse and print | `app::log::tests::the_four_levels_parse_and_print_lowercase` |
| bad `--log`, bad `[log] level`, conflicts | `logging.rs::bad_log_values_and_flag_conflicts_are_usage_errors` |
| precedence default < file < flag | `logging.rs::every_log_source_lands_in_the_config`, `config.rs::flag_beats_file_beats_default` |
| quiet/info/debug CLI behaviour, JSON one line | `logging.rs::quiet_keeps_errors_only`, `info_prints_one_summary_and_debug_adds_lines`, `progress_is_on_stderr_and_json_stdout_is_one_line` |
| trajectory neutrality | `logging.rs::logging_never_moves_the_search` |
| cadence, `Noop`, live-root reset | `dfpn::tests::a_running_search_samples_progress`, `a_second_progress_tick_waits_a_second`, `noop_asks_for_no_sample`, `solve_resets_the_live_root` |
| seam contract | `progress::tests::*`, `app::log::tests::the_logger_honours_the_seam_and_its_level` |
| config shape, pinned text | `config.rs::prove_defaults_with_no_flags_at_all`, `defaults_match_the_table`, `every_toml_key_lands_in_config` |
| source guard, exit codes | `errors.rs::the_source_guard_holds`, `cli.rs::exit_codes_0_to_3` |

## Open parts and missing tests

- F5 (module splits), F6 (checker crate) and F7 (closure audits) are untouched.
- No test forces a stderr write failure; `Logger` ignores it by construction.
- The `shorten` iteration suffix is formatter-tested, not exercised through a
  CLI run (the CLI runs one `solve`, not `shorten`).
- Progress is per-process wall; no log file, rotation or structured output.
- The easy guard cell remains a ~0.1 s timing instrument; a future row should
  state coverage and spread beside the geomean.

## Next steps

1. Owner commits the plan 4 tree.
2. `F5` (module splits) next; `Dfpn` is 79 KB and the split plan should keep
   the seam and its 1 s `Ir` reading.
3. Owner may want a decision on a minimum wall for claimed guard cells
   (`1eb80b92f92c` is the recurring instrument limit), carried from plans 2–4.

Evidence: `measurements/plan4/` (`README.md` indexes it).
