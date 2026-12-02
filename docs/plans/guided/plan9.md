# Plan 9 — G11: the learned guide as the default

**Item:** G11. **Session:** plan→execution. **Status:** planned. **Report:**
`report9.md` (execution). **Requires:** plan 8 executed (`best-v1`, the
`m1t` reference, both scores).

## Goal

Make `--guide model` the default for `prove` in one plan, choose how the
default finds its data, move the default-counter fixtures, keep
`--guide hand` as the guard, and re-read **both** scores with default
settings: `best-v1` (multi-thread) and `goal-v1` (single-thread). No search,
guide, inference, eval or proof change; only the setting that selects them.

**Expected outcome.** The single-thread score moves from **2.837** to near
**1.60** (19/20), and the multi-thread score from **2.280** to near **1.60**
(coverage at or above 19/24, estimated). Basis: plan 4's bundled model
matched **1.5924** (19/20), and plan 8 measured `m1` (model, no tablebases)
at **1.0062 ×** `m1t`; tablebases do not move the tree. Rows are recorded
as measured; there is no speed gate.

## Probes (read-only, 2026-12-02, HEAD `5793cb3`)

| Fact | Value |
| --- | --- |
| Default | `ProveConfig::default().guide = Guide::Hand` (`src/app/config.rs`); `tests/fixtures/config/defaults.toml` says `hand` |
| Data | `src/app/data.rs` already resolves named flag > embedded (`bundled-data`) > `data/` path; a load error names `data/fetch.sh`; the feature is off by default; `data/` is present here with the pinned digests |
| Tests | `tests/config.rs`, `tests/cli.rs`, `tests/logging.rs` run `prove` without `--guide`; model tests skip without `data/`, and the no-data test is explicit `--guide model` |
| Driver | candidate always emits `--guide` and `--seed`; `--candidate-bundled` exists; sets are frozen and digest-gated |
| Scores | `best-v1` 24 strong / 5 held-out, reference `m1t`; `goal-v1` 20 strong / 5 held-out; plan 8 guard bytes and counters are in the ledger footnote |
| Build | `make test` builds without the feature; `make bench*` builds plain release; plan 4/6 rows used a `/tmp` bundled binary |

## Steps

1. **Setup and baseline (45 min).** `git archive HEAD` to
   `/tmp/470M1-base-plan9`, copy the two `data/` files, build release
   `--features bundled-data` to `/tmp`, sha256. Build the pinned oracle and
   tablebases; record `P`, platform, binary and data digests in
   `measurements/plan9/env.json`. Record explicit hand and model counters,
   mates and `.pvr` on the guard cells and `core`/`deep-win`; these are the
   pre-change fixtures.
2. **Default and data (1 h).** Set the `prove` default to `Guide::Model`.
   Keep this resolution order: named `--model`/`--network` > embedded copy
   (`bundled-data`) > `data/` defaults; **no fallback to hand**. Missing data
   stays a typed error naming `data/fetch.sh`. The `bench` command's
   `--guide` selects provari's guide and stays `hand`. Update the config unit
   test and the defaults table.
3. **Fixtures and tests (1.5 h).** Move the default fixtures with the switch:
   `defaults.toml`, `tests/config.rs` (`WANT`, defaults table, config
   neutrality), `src/app/config.rs`, and the CLI/logging tests that run
   `prove` without a guide — pass `--guide hand` where hand behaviour is the
   subject. Add tests: no-flag default equals explicit model on fixed
   counters, mate and `.pvr`; a plain build in a directory without `data/`
   fails with exit 2 and a message naming `data/fetch.sh`; `--guide hand`
   still succeeds there; a bundled build works there with the pinned digests;
   `config`/`--json` say `guide=model`. Add driver
   `--candidate-defaults` (requires `--candidate-bundled`, omits `--guide`,
   `--seed`, `--model`, `--network`) and its command-shape test. Add a
   `make release` bundled target and product-row targets; no set or digest
   changes.
4. **Gate tests (30 min).** `make test` in a copy without `data/`; the
   workspace suite with `bundled-data` where `data/` exists; `make
   test-full`; model parity; three 1-thread default repeats.
5. **Rows (2 h, one host and session).** Cap 10 s, 192 MB, seed 0, `N = 1`,
   one process at a time, frozen sets, `/tmp` bundled candidate run with no
   guide flag.
   - **Multi-thread:** `best-v1` strong 24, reference `m1t`, candidate
     defaults, 5 interleaved repeats, claims; held-out after strong (5
     cells) as a finding.
   - **Single-thread:** `goal-v1` strong 20, reference `m1t`, candidate
     defaults, 3 interleaved repeats, claims; held-out after strong (5 cells)
     as a finding.
   - **Guard:** `--guide hand` on the 3 guard cells, 3 repeats; counters,
     mates and `.pvr` bytes against plan 8's tree.
6. **Docs and report (1 h).** Append both ledger rows and footnotes, update
   the scoreboard (the old "opt-in stack" line is replaced by the new
   default), add the pin and History entry; update the dashboard's headline,
   previous-opt-in row and status line; update `initiative.md` history,
   `bench/README.md`'s candidate side, `architecture.md`'s data resolution and
   `README.md`'s build notes. Write `report9.md` with the owner summary.

## Gates (pre-registered)

1. **Correctness.** Every candidate claim in both rows and held-out readings
   is accepted by `470MI check` and `provari check`; every reference proof by
   `provari check` with tablebases. `make test-full` is green, including the
   veto and model parity.
2. **Default switch.** With no `--guide`, the default equals explicit
   `--guide model` on the fixed counters, mate and `.pvr`; `config`/`--json`
   report `model`; `--guide hand` remains byte-identical and works without
   `data/`; missing data is exit 2, names `data/fetch.sh`, and never panics;
   default < file < flag precedence still holds.
3. **Tests without data.** `make test` is green in a checkout without
   `data/`; no test relies on the old hand default; the bundled suite is green
   with `data/`.
4. **Determinism.** Three repeats of a completed 1-thread default search give
   identical counters; logging, proof collection and configuration do not
   move the trajectory.
5. **Protocol.** `v0.5.0` version gate, 192 MB, 10 s, seed 0, gated 3-4-5
   manifest, one host and session, `N = 1`; sets and digests gate the run; no
   set, cap or memory change.
6. **No shopping.** Both rows are recorded whatever their value; held-out is
   measured after strong; no re-selection, retuning or earlier-row rewrite.
7. **Guard.** `--guide hand` 3/3; counters, mates and `.pvr` identical to plan
   8's tree; geomean `<= 1.05`.
8. **Docs.** Every scoreboard value matches its row; the opt-in line no
   longer describes a default; dashboard and scoreboard agree; budgets hold.

If a default row is not better than plan 8's hand default on the same
reference and set, the report states it as a finding and the owner decides;
the default is not silently flipped back.

## Non-goals and risks

Non-goals: no search, guide, inference, eval or tree change; no lever, L2,
training or new data; no candidate threads or tablebases; no new set, re-pin,
cap or memory change; no `bundled-data` cargo default; no proof/checker or
proof-format change. About 5.5–6.5 h.

| Risk | Mitigation |
| --- | --- |
| Default model makes `prove` fail without `data/` | typed error naming `data/fetch.sh`; bundled product build; no silent hand fallback |
| File-mode rows understate the default | rows use the bundled candidate; a file-mode diagnostic is noted, not booked |
| Tests accidentally depend on `data/` | `make test` in a no-data copy; explicit `--guide hand`; data-gated default tests |
| The driver's `--guide` still spells the default | `--candidate-defaults` omits it and a command-shape test pins the argv |
| The old opt-in scoreboard line becomes false | replace it, update the dashboard, trace every number to its row |
| Row noise moves a score | same-session reference, interleaved repeats, medians, censored bounds |
| The plan overruns one sitting | rows are the fixed work; if cut, the default switch and tests still land, rows move to the report's follow-up |
