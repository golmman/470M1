# Initiative: `foundation` — make the codebase fit the PRD

## Status

**Closed (2026-11-29)**, `PD4`. All items `F1`–`F7` are done: bench v2
([report1](report1.md)); configuration and errors
([report2](report2.md), [report3](report3.md)); logging
([report4](report4.md)); the module split ([report5](report5.md),
[report6](report6.md)); the checker crate ([report7](report7.md)); closure
([plan8](plan8.md) → [report8](report8.md)). The three closure audits found
no correctness defect. Carried into the next plan: `C1` legacy file-size
debt and `C2` the `serde_json` pin exception ([audit2](../../audits/audit2.md));
one process change, the guard-wall gate for counter-identical refactors
([audit4](../../audits/audit4.md)). All three resolved by
[`PD14`](../../decisions.md#pd14--foundation-carry-overs) (2026-11-30). History below.

## Goal

Bring the code to [`architecture.md`](../../architecture.md) and
[`guidelines.md`](../../guidelines.md), and meet FR1–FR3 of
[`product.md`](../../product.md), **without changing the search**. Measure the
distance to the product goal against the new reference. Serves every
milestone; prepares `beat-provari`.

## Done definition

1. FR1 (config file + CLI), FR2 (typed errors, exit codes, atomic writes)
   and FR3 (stderr progress and error logs) meet their acceptance criteria,
   each with CLI tests.
2. The code audit passes: layers and crates as in `architecture.md`; no
   source file over ~10 KB of non-test code without a justified header; no
   `String` errors; `unwrap`/`expect` only as written invariants.
3. At `--threads 1`, counters for all three cells equal the movegen plan 12
   product, `.pvr` files are byte-identical, 9/9 are accepted by both
   checkers, and the differential stays 0/0.
4. No regression: on the hand guard column, candidate/old geomean `<= 1.01`
   in one same-session row, and `core` `instructions:u` within +0.5% of the
   plan 12 product.
5. Bench v2 exists and has its first row: the distance to the goal is a
   measured number.

## Non-goals

No search, guide, evaluation, table-policy, proof-format or checker-rules
change. No threads, learned guide or proof database: those are later
initiatives.

## Items

| # | Item | Content |
| --- | --- | --- |
| F1 | **Bench v2** | re-pin the oracle to the latest provari release (commit, data SHA-256, `PROVENANCE.md`); full-feature reference command (learned guide, tablebases, `--threads N`); fix `N`, the tablebase set and the canonical cap; select `strong` (cells the reference proves at the cap, from `corpus-v1` + provari's `high200`) and a `held-out` set; driver and `bench.md` sections; first row with the current product |
| F2 | **Errors and exit codes** | error enum per layer, exit code 3, atomic writes, invariant `expect`s; `String` errors retired — **done** (app in plan 2, library in plan 3) |
| F3 | **Configuration** | `clap` + `serde` + `toml`, `--config FILE`, typed validated configs, effective config in `--json`; current defaults unchanged |
| F4 | **Logging** | `Observer`/`Progress` at clock ticks, stderr logger, levels, `-q`/`-v`; trajectory-neutrality test |
| F5 | **Module split** | `dfpn`, `moves`, `format`, `main` per `architecture.md`; `Guide`, `Budget`, `ProofSource` seams with contract tests; `instructions:u` per step |
| F6 | **Checker crate** | workspace with `atomic470mi-check` (shakmaty only); `check.rs` split; argument parsing moves to app |
| F7 | **Closure** | the three audits, a closing report, status line — **done** (plan 8; [audit2](../../audits/audit2.md), [audit3](../../audits/audit3.md), [audit4](../../audits/audit4.md), [report8](report8.md)) |

Suggested order: F1 (measurement only, gives the baseline), F2 + F3 (the CLI
edge), F4, F5, F6, F7. The plan session may regroup items into plans.

**Regrouping (plan 2):** F2 splits — the app half (exit codes, atomic
writes) and F3 are plan 2; the library error enums and the `expect`
invariant audit are plan 3. `check`'s argument parsing moved from F6 into
plan 2: clap owns every flag.

**Regrouping (plan 5):** F5 splits — `F5a` is the `dfpn` tree and the
`Guide`/`Budget`/`ProofSource` seams ([plan5](plan5.md)); `F5b` is `moves`
and `format` in a later plan, done in [plan6](plan6.md). `main.rs` already
conforms.

## History

| Date | Session | Result |
| --- | --- | --- |
| 2026-11-24 | plan1 / F1 | bench v2; ledger rows 3.104 matched (9/20) and 1.023 guard (3/3), goal distance 2.971 ([report1](report1.md)) |
| 2026-11-27 | plan2 / F3 + F2 edge | config, exit codes, atomic writes; no ledger row; guard 1.0078 on the allowed rerun, `core` `Ir` +0.003% ([report2](report2.md)) |
| 2026-11-28 | plan3 / F2 library | typed errors per layer; no ledger row; guard 0.9782, `core` `Ir` −0.000001% ([report3](report3.md)) |
| 2026-11-29 | plan4 / F4 | progress at wall ticks; no ledger row; guard 0.9950 on the allowed rerun, `core` `Ir` +0.2808% ([report4](report4.md)) |
| 2026-11-29 | plan5 / F5a | `dfpn` tree and `Guide`/`Budget`/`ProofSource`; no ledger row; guard 0.9967, `core` `Ir` +0.1693% ([report5](report5.md)) |
| 2026-11-29 | plan6 / F5b | `moves` and `format` trees; no ledger row; guard 1.0092, `core` `Ir` −0.0000040% ([report6](report6.md)) |
| 2026-11-29 | plan7 / F6 | workspace and `atomic470mi-check`; no ledger row; guard rerun 0.9461, `core` `Ir` +0.0000690% ([report7](report7.md)) |
| 2026-11-29 | plan8 / F7 | three audits, documentation fixes and closure; no ledger row ([report8](report8.md)) |

## Risks

| Risk | Mitigation |
| --- | --- |
| A split moves inlining and costs wall | `instructions:u` on `core` per step; done criterion 4 |
| Re-pin changes what a row means | new reference column; old rows are never rewritten |
| Tablebases and threads depend on the host | `N`, tablebase set and host recorded per row; geomeans compared only within one `N` and cap |
| The new reference makes the gap look large | it is the goal's true distance; report it, do not tune against it here |
| Config plumbing changes a default | defaults pinned by counters (criterion 3) |
