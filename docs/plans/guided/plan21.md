# Plan 21 — G13: reusable measurement tools

**Item:** G13 (new: tools). **Session:** execution. **Status:** planned
2026-12-07, HEAD `0cb9488`. **Owner readback:** goal below 1.0x provari's
time on one thread with defaults; headline **1.0477x** (20/20), macOS VM;
not moved here. Plans' rewritten scripts become tested tools for plan 22
(L4, longer mates).

**Owner answer (Direction, 2026-12-07).** Tools first as their own plan,
then L4 as plan 22; add a reuse rule for future sessions. No new question.

## Goal

1. Four tools in `bench/` and `scripts/`, each reproducing a reading
   already on file.
2. The reuse rule in `workflow.md`, `AGENTS.md` and `PD22`.
3. Plan 22's starting evidence: the census and the divergence points on
   plan 20's booked row, read from stored proofs (no new search).

**Expected:** no score change; later plans stop rewriting scripts (guided
plans 10–20 wrote 1–6 each, 64–863 lines).

## Probes (read-only, 2026-12-07)

| Fact | Value |
| --- | --- |
| Repeats | same-tree check: plans 11, 13–16, 18–20; short A/B: 17a, 19, 20; census: 19; `git archive` builds: 36 docs |
| Rows keep both proofs | `measurements/plan20/goal-strong/proofs/{candidate,reference}/`; `470MI line PROOF MOVES…` reads either side's `.pvr` and prints `move`, `moves` and every defence's length (~0.25 s) |
| Lengths agree | root `moves` equals the row's `mate`: `61e7` 29/25, `889` 31/24 |
| Guide internals | `Child`'s fields and `expand::children` are `pub(super)`: per-child guide numbers need a `pub` change |
| Memory split | `--seconds` sets the memo/proof split (plan 14, 16), so a same-tree check must keep 10 s / 192 MB |
| Host | plan 20's: aarch64, rustc 1.100.0, no hardware `perf` events; `data/` pinned; no oracle |
| Build | report20: HEAD builds byte-identically to `0a0969a7…d2318d` |

## Design (Detail, settled)

Python tools import `last_json`, `geomean` and `sha256` from `run_bench`
(as `test_bench.py` does); `run_bench.py` is unchanged and alone books rows.
Each writes JSON, lists blind spots in its docstring, hard-codes no `/tmp`.

- **`scripts/build_bin.sh NAME REV|worktree [PATCH…]`.** Exports `git
  archive REV`, or copies `git ls-files -co --exclude-standard` for
  `worktree`, into `$BINS/NAME/src` (`BINS` defaults to `/tmp/470M1-bins`).
  Applies patches (`patch -p1`), runs `data/fetch.sh`, copies `data/`,
  builds `--release --features bundled-data` in its own target directory;
  writes `$BINS/NAME/470MI` and `build.json` (source, patch digests, rustc,
  binary sha256, seconds).
- **`bench/runs.py`.** `prove(binary, fen, args, cpu)` runs one process
  under `taskset -c CPU` (`pinned: false` without it): wall, `ms`, `found`,
  `mate`, `nodes`, `child_evals`, `expansions`, `getrusage` deltas
  (`minflt`, `utime_s`, `stime_s`), return code, `proof_sha256` with
  `--proofs`. `cells(spec)` reads `set.json[:strong|held-out|all]` or
  `id=FEN`.
- **`bench/ab.py`.** `--side NAME BIN` (two or more), optional `--side-args
  NAME "ARGS"`, `--cells SPEC…`, `--repeats` (10), `--cpu` (1), `--out`, then
  `-- ARGS` shared by all (default `--seconds 10 --memory 192 --json`). The
  order is repeat, cell, side, with the side order reversed on every other
  repeat. Reports per cell and side medians, spread, resource usage; per
  cell the median ratio to the first side and counter equality; their
  geomean. Diagnostic only: keep-rule A/Bs stay `run_bench.py
  --baseline-bin`.
- **`bench/identity.py`.** `--expect FILE` reruns each search and compares
  `mate`, `nodes`, `child_evals`; `--repeat CELL…` runs three times with
  `-v --proofs`, once plain, and compares counters and proof bytes. Fixed
  at defaults, 10 s / 192 MB (`--guide hand` for the guard). `found` false
  is *censored*: listed, not a mismatch. Exit 1 on a mismatch.
  `bench/golden/tree-v1.json` is **copied** from plan20's `gate4.json`
  `got` values (48 searches), with fens and source binary `0a0969a7`. A
  deliberate tree change writes `tree-v2.json` from its own run.
- **`bench/census.py ROW_DIR --bin BIN [--threshold 1.15]`.** Plan19's
  arithmetic unchanged: per cell at or above the threshold, *longer* or
  *wider*, log node excess per class, and the geomean with each class's
  excess removed; first moves via `line`, null when a proof is missing.
- **`bench/divergence.py ROW_DIR CELL --bin BIN`** (or `--ours/--theirs`
  proofs). At each attacker position it calls `line` on both proofs. If the
  proof moves differ, that position is the divergence. Otherwise it plays
  the move and the defence with the largest `ours − theirs` (ties: our
  longer, then SAN order). Output: the path with both lengths per step,
  plus the divergence FEN and both moves and lengths. `--prove S` adds one
  search from that FEN with defaults.

**Not here:** `examples/` (no tool needs the library in-process; per-child
guide numbers are plan 22's `pub` decision); an instruction-count wrapper and
a host probe (the next plan needing them promotes them); Makefile targets;
product code; rows.

## Steps

1. **Setup (15 min).** `env.json` with the `PD19` probe; `make test` on HEAD.
2. **Build tool (30 min).** `build_bin.sh head HEAD` twice under two
   `BINS`; compare digests with each other and with `0a0969a7`.
3. **`runs.py` + `ab.py` (60 min).** Stub-binary unit tests; `head`
   `--memory 192 --evals 1` vs `--memory 1 --evals 1` on `e026`, `4445`,
   10 repeats; an A/A on plan19's seven short cells (diagnostic).
4. **`identity.py` (60 min).** Golden file, unit tests (match, mismatch,
   censored), `--expect` and `--repeat` on `head`.
5. **`census.py` (30 min).** Test on plan19's committed row and
   `census.json` (stubbed `line`); run on plan 20's `goal-strong`.
6. **`divergence.py` (45 min).** Stubbed-tree test; run on every *longer*
   cell from step 5, `61e7` and `889` first.
7. **Docs (30 min).** `bench/README.md` rows; the rule in `workflow.md`
   Measurements, cut back to 8,192 bytes (now 8,196); one `AGENTS.md` line;
   `PD22` (Direction); a G13 row in `initiative.md`.
8. **Report (30 min).** `report21.md`, `measurements/plan21/`, dashboard,
   History; minutes spent per tool.

**Rule (step 7, in substance):** check `bench/` and `scripts/` before
writing a measuring script; extend a tool rather than copy a plan's script;
a second copy is promoted with a test and a README row; a one-off says why
no tool fits. Tools never book a row or claim a win.

## Gates (pre-registered, in this order)

1. **Owner answer.** Recorded above; no new question.
2. **No product change.** Nothing under `src/`, `crates/`, `Cargo.*`,
   `tests/` changes; the two step-2 builds are byte-identical (a mismatch
   with `0a0969a7` is a finding, not repaired).
3. **Tests.** `make test` green with the new `bench/test_tools.py`; no test
   needs an oracle, data or a network.
4. **Reproduction.** Each tool must reproduce its reading on file:
   - `census.py` equals plan19's `census.json` within 1e-9: 9 cells,
     classes, log excess 0.742/0.412, removed 1.0654/1.0831/1.0437.
   - `identity.py --expect tree-v1.json` on `head`: 48/48 match,
     0 censored. `--repeat` on model and hand `core`/`18985`: identical.
   - `ab.py`'s allocation cost (192 MB minus 1 MB) is ≤ 1.5 ms on both
     cells, minor faults within 250 (plan20 gate 6's bar for this build).
   - `divergence.py` on `61e7`, `889`: root excess equals the mate
     difference (4, 7); at the point the moves differ and ours is longer;
     every path move is in both proofs.
   - A miss is a tool bug: fix and rerun; no bar moves.
5. **Docs.** `workflow.md` ≤ 8,192 bytes; every figure in the report traces
   to a file under `measurements/plan21/`.

## Blind spots, risks

One host, no hardware counters; census and divergence read one booked row;
divergence follows one line, not the whole tree; the short A/A gates
nothing. Effort ~5 h, no oracle.

| Risk | Mitigation |
| --- | --- |
| A tool fixes a method a later plan should question | docstring blind spots; a justified one-off stays allowed |
| The golden file goes stale | versioned; a tree-changing plan writes the next |
| A copied golden value is wrong | gate 4 re-reads all 48 on HEAD |
