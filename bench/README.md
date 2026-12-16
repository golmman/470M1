# Bench harness

The performance ledger, its metric and reading rules are
[`../docs/bench.md`](../docs/bench.md). This directory holds the corpus, the
pinned `high200` file, the pre-registered sets and the driver.

| Path | Purpose |
| --- | --- |
| `corpus.json` | `corpus-v1` (`core` + `sample20`), copied from atomi/atomic_solver; sha256 `9cd0169a30bb7d5b162b6a1ec119fe194b776c8a24a46cdf1582c07062847d0e` |
| `high200.jsonl` | provari `b87d179`'s 200 engine-rated wins, copied verbatim; sha256 `857496451612904ef4eddc77a93ae4328f00d603b7755c49b8ae114d89682af6` |
| `sets/goal-v1.json` | selection result for the goal column (reference `model`, `N` threads, tablebases) |
| `sets/best-v1.json` | selection result for the best-provari column (reference `model`, the `G12` grid's choice, tablebases); sha256 `202b225d…861bd40` |
| `sets/matched-v1.json` | selection result for the matched column (reference `model`, one thread, no tablebases) |
| `sets/guard.json` | the three historical hand-guide cells (`core`, `easy-win`, `deep-win`) |
| `run_bench.py` | the driver: calibration, selection, rows and claims; a two-sided row's summary and README carry the `decompose.py` band split; `--cell-repeats ID=N` (repeatable) gives one cell of a row its own repeat count, recorded in `results.json`, `env.json` and the README; `--cpu` (a taskset list) pins every run and records it in each `results.json` row |
| `runs.py` | shared helpers: one `prove` run with rusage, `line`, cell spec resolution |
| `ab.py` | diagnostic A/B of binaries over cells (keep-rule A/Bs stay `run_bench.py --baseline-bin`); a side naming no `--threads` runs `--threads 1`; `--cpu` is a taskset list (default `1`) |
| `identity.py` | same-tree checks at `--threads 1`: `--expect` a golden, `--repeat` a cell; `--cpu` is a taskset list (default `1`) |
| `golden/` | recorded trees (`tree-v2.json` = tune plan 2's `identity.py --write` on `ef` (EF_B 8), 48 searches; the failed EF_B 16 golden stays in tune plan 2's measurements; `tree-v1.json` = plan20 gate4 `got`, kept as history) |
| `census.py` | node census of a booked row (longer/wider class excess) |
| `decompose.py` | splits a booked row's wall factor into tree size and per-node time, by position band (`run_bench.py` writes the same split into each two-sided row's summary) |
| `divergence.py` | where two proofs of a cell first disagree; `--prove` reruns at `--threads 1` |
| `proofdb.py` | warm/cold proof-database workloads: `cold` (fresh empty `--db` per cell/configuration), `prefill` (verified frame union + double compact), `warm` (fresh prefill copies, root-hit checks); one process at a time, one-thread CPU 4, both checkers, no factor/geomean fields |
| `profile.py` | cost by source-file area: `record` (perf cpu-clock), `callgrind` (exact Ir), `report` (us/node per area, side and cell against a plain row); each run also tallies per chosen `files` |
| `stress.py` | threaded stress claims: every repeat's `.pvr` through both checkers; `--threads` absent measures the defaults |
| `sweep.py` | counter sweeps over (cell, seed): base first at `--budget-max`, then each `--arm NAME VAR=VALUE...` (env per run) at `budget-factor` × base evals, in parallel over `--cpus` sized by the cgroup memory; wall stops rerun alone, a second drops the pair; writes `results.json` + `ratios.md`, books nothing |
| `sweep_score.py` | per-arm geomean of arm/base nodes over the long pairs of a `sweep.py` dir (long set from `--long-from`'s base), per `--group` and short, lost runs and cells, drops; JSON, no verdict (tune plan 2) |
| `test_tools.py` | stub-binary unit tests for the tools (no oracle, data or network) |
| `../scripts/build_bin.sh` | `git archive`/worktree build into `$BINS/NAME` with `build.json` and `build.log`; `PGO_GENERATE=DIR`/`PGO_USE=FILE` set `-Cprofile-generate`/`-Cprofile-use` (mutually exclusive, refuse a caller `RUSTFLAGS`) |
| `../scripts/pgo_train.sh` | `pgo_train.sh FAMILY REV`: instrumented build, `train.json` runs (one `.profraw` per process), rustup `llvm-profdata` merge into `../pgo/FAMILY.profdata` + `.json` |
| `../pgo/train.json` | PGO training list (speed plan 1): six high200 cells outside every set and the calibration list, model/hand/all-core mix |
| `../pgo/<family>.profdata`, `../pgo/<family>.json` | the committed merged profile for a CPU family and its provenance (train digest, toolchain, per-run records); `make release` reads it when present |

## The three columns

| Column | Reference | Candidate | Books a factor? |
| --- | --- | --- | --- |
| `guard` | `provari prove --guide hand --threads 1` | `470MI prove --guide hand` | yes; the historical 1.000 side |
| `matched-v1` | `provari prove --guide model --threads 1`, no tablebases | `470MI` defaults (learned guide) | yes; rows before `G11` used `--guide hand` as the candidate |
| `goal-v1` | `provari prove --guide model --threads N --tablebases 3-4-5` | `470MI` defaults | reference-only coverage (our checker cannot check tablebase verdicts) |
| `best-v1` | best provari at the `G12` grid's choice (`model`, `N=1`, 3-4-5 on this host) | `470MI` defaults | yes; the multi-thread score |

All four use the canonical cap 10 s and 192 MB per search, three interleaved
repeats per cell per side, one process at a time, same session, same host.
The candidate takes `--candidate-threads N` (absent: no flag, so `470MI`
uses the available cores; single-thread targets pass 1); it has
no tablebase flag, so `matched-v1` is its row; `goal-v1` sizes the distance in
a footnote. `G11` made the learned
guide the default, so a product row names no guide flag and uses a
`bundled-data` binary.

## Protocol

```
cargo build --release
make data                           # data/network.nnue, data/model.json
make tablebases                     # /tmp/470M1-oracle/tablebases/3-4-5
make oracle                         # /tmp/470M1-oracle/provari, v0.5.0
make bench-calibrate                # chooses N for this host (env.json)
make bench-sets N=2                 # writes bench/sets/{matched,goal}-v1.json
make bench N=2                      # matched row, 3 repeats, claims
make bench-goal N=2                 # goal row / distance
make bench-guard                    # three-cell hand guard
make bench-model SPLIT=strong       # matched guide on both sides
make bench-model SPLIT=held-out     # the fixed held-out cells
make pgo                            # train pgo/$(uname -m).profdata (rustup llvm-tools)
make release                        # bundled binary for product rows; uses the profile when present
taskset -c 0-3 make bench-best-default  # best-v1 strong, defaults, 5 repeats
make bench-best-default-held-out    # its held-out cells after strong
make bench-goal-default             # goal-v1 strong, defaults, 3 repeats
make bench-goal-default-held-out    # its held-out cells after strong
make bench-guard-default            # the hand guard with the bundled binary
```

`make bench-model` passes `--candidate-guide model`,
`--candidate-model data/model.json` and `--candidate-network data/network.nnue`;
the driver gates both candidate digests and records them in `env.json` beside
the reference's. `--candidate-bundled` instead runs a candidate built with
`--features bundled-data` and names no path; the driver still hashes the two
files once per session. `--candidate-defaults` (which requires
`--candidate-bundled`) goes one step further and omits `--guide`, `--seed`,
`--model` and `--network`, so the row measures the binary exactly as a user
runs it. `python3 -m unittest discover -s bench -p 'test_*.py'`
(run by `make test`) pins selection retry, the held-out split, the corpus/
high200/set/network/model digest gates, the candidate command shape and
`--split held-out`, without an oracle or data.

- `N`: `Nmax = min(8, nproc)`; for `N in {1,2,4,8} ∩ [1,Nmax]` ascending the
  driver runs the eight calibration cells (`high200` 1-based lines 3, 23, …,
  143) three times each. `r(N)` is the geomean of the per-cell median walls;
  the largest `N` with `r(N)/r(1) <= 0.8` and `r(N)/r(prev) <= 0.9` wins,
  else `N = 1`. Calibration cells are excluded from every set forever.
- **Selection** precedes any candidate run and uses the reference only, one
  repeat per cell; a fast win (`< 9.0 s`) joins at 1/1, a slow win is retried
  and needs 2 of 3, two failures eliminate the cell. Members are sorted by
  cell id; every 5th is `held-out`, the rest is `strong`; a row measures
  `strong` only.
- Sets are written once: `--mode select` refuses to overwrite an existing
  `--set-out`; a changed command, `N`, cap or tablebase set makes a new
  `-v2` set file.
- **Row**: interleaved `ref,cand` per repeat; medians; spread
  `(max-min)/median`; a reference spread `>= 20%` marks the cell `unstable`
  and books no factor.
- **Claim**: one `--proofs` run per claimed cell per side, never feeding a
  factor. Candidate proofs pass `470MI check` **and** `provari check`;
  reference proofs pass `provari check` (with tablebases in the goal
  column). A disagreement is a veto, not a row.

The driver gates the digests of `corpus.json`, `high200.jsonl`, every
pre-registered set in `run_bench.SET_SHA256` (an edited set is refused before
its fields are read), the tablebase manifest and the pinned reference
version, records both binary sha256s and the data digests in `env.json`, and
refuses to run if any differ.
`--expect-set-sha256`, `--expect-provari-sha256` and
`--expect-candidate-sha256` pin a re-run to the set file and the two binaries
a row recorded (their digests are in `docs/bench.md` and `env.json`).

`--side cand --baseline-bin PATH` compares two candidate binaries without a
provari reference: each repeat of each cell runs `base` (the candidate
command with the baseline binary) then `cand`, interleaved. The summary is
the same shape with `base` for `ref`: claimed iff both sides found on every
repeat and the base spread is under 20%, `factor = cand / base`, and per
cell `counters_identical` says whether all found runs share
(`mate`, `nodes`, `child_evals`, `expansions`). Without `--claim` no provari
is needed: its gate is skipped and `env.json` records `provari` null plus
`baseline` and `baseline_sha256`.
Every run writes `results.json`, `summary.json`, `env.json` and `README.md`
under the measurement directory; claims add `claims.json` and `proofs/`.

## Oracle

`make oracle` builds provari `v0.5.0` (`b87d179`) with `--features bundled`
in `/tmp/470M1-oracle`, never in the repository. `make tablebases` fetches
and md5-verifies the 3-4-5 `.atbw` set. A missing oracle makes the veto red,
not skipped.
