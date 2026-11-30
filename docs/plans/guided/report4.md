# Report 4 — `G8`: the edge cost removed, and the row it was hiding

**Plan:** [`plan4.md`](plan4.md) (`G8`). **Session:** execution, 2026-11-30.
**Elapsed time:** ~45 min (first baseline build 17:33 UTC, last gate 18:16
UTC). **Status:** executed. Digests are out of band, the load is bundled, the
`matched-v1` row books **1.5924** (19/20), and the census names child
generation as the largest search cost. No search change.

## Goal and verdict

The plan asked to remove the candidate's fixed ≈0.23 s per run — two SHA-256
passes and a 69 MB file read — without losing evidence, then book one
`matched-v1` row with the census plan 5 needs.

**Met.** The digest is opt-in and the driver hashes the files once per
session; `--evals 1 --json` falls from 237.4 ms to **29.7 ms** (no-feature)
and **11.0 ms** (bundled). The bundled load is feature-gated, default off,
names no path, and gives counters, mates and `.pvr` bytes identical to the
file build. The row reads **1.5924** over 19/20, held-out **1.4607**, guard
**1.0055**; the census splits plan 3's 65.39% into child generation 28.75%,
legality 16.03%, numbers 8.17%, table 3.79%, proof 0.80% (plus a caller-blind
allocator residual 5.82%).

## Evidence

All under [`measurements/plan4/`](measurements/plan4/README.md). One host
(`237ca30af7ae`), one session, cap 10 s, 192 MB, `N = 1`, seed 0. Baseline
`git archive HEAD` (`a4c7f1b`) → `/tmp/470M1-base-plan4`, binary sha256
`828b3d64…3a42`; it is plan 3's final tree and its counters are plan 3's.

| Reading | Result |
| --- | --- |
| `baseline/` | guard and model counters, mates, `.pvr` on five cells; floors 5.5 / 32.3 / 237.4 ms `none` / `model` / `model --json` |
| `final/file/`, `final/bundled/` | identical counters, mates and `.pvr` to `baseline/`; floors 5.2 / 30.0 / 29.7 and 4.8 / 10.7 / 11.0 ms |
| `hand-guard/` | 3/3, counters identical, geomean **1.0055**; callgrind `core` 299,026,604 → 299,046,715 (+0.0067%) |
| `matched-model-strong/` | **19/20**, geomean **1.5924**, censored `1051b3d28a27` (bound 1.6309); 19/19 claims accepted by both checkers |
| `matched-model-held-out/` | **5/5**, geomean **1.4607**, delta **−0.1317** |
| `decomposition-file-cand/` | candidate-only, same reference medians: no-feature candidate **1.8292** |
| `matched-model-strong-targetfs/` | the row with the bundled binary on overlay: **2.1441** — the page-fault finding |
| `census/` | `core` 498,839,387 Ir, `18985…` 449,945,588; guide 35.95% / 37.87% |

The strong row's per-cell factors are in [`bench.md`](../../bench.md); its
`env.json` records candidate sha256 `ea18febc…0882`, `candidate_bundled:
true` and the two data digests, gated by the driver out of band.

## Gates

1. **Correctness.** `make test-full` green: `fmt`, clippy, licence, fast and
   slow tests, `unsafe-feature`, veto (9/9 accepted, control rejected),
   differential 0/0, model parity bit-exact. `cargo test --workspace
   --features bundled-data` is green too (65 + 18 + … tests), including the
   new `bundled_data_needs_no_files_and_moves_nothing`. Every claim in the
   row and held-out was accepted by `470MI check` and `provari check`.
2. **Hand (`PD14`).** Counters and `.pvr` bytes identical to step 1 on all
   three guard cells; guard geomean **1.0055** (`<= 1.05`); `core`
   instructions **+0.0067%** (`<= +0.5%`).
3. **Digests out of band.** `--json` with no flag, `--evals 1` on
   `1eb80b92f92c`: **31.2 ms** (no-feature) and **10.6 ms** (bundled), from
   237.5 ms; `--data-digest` still prints both pinned digests. The driver's
   gate is unchanged for named paths and now also hashes `data/network.nnue`
   and `data/model.json` for `--candidate-bundled`; `Runner.candidate`
   refuses `--data-digest`.
4. **Load path.** Adopted: counters, mates and `.pvr` identical with and
   without the feature on five cells; `--evals 1` model **10.7 ms** on
   `core`, **11.4 ms** on `1eb80b92f92c` (`<= 15 ms`, from 32.3/32.6). A copy
   of the tree without `data/network.nnue` or `data/model.json` builds with
   the default features, runs `--guide hand`, and gives a typed
   "fetch it with data/fetch.sh" error for `--guide model`.
5. **Row.** Coverage **19/20** stated (plan 1 read 19/20; the milestone needs
   20/20); every claim accepted; held-out coverage 5/5 `>=` the reference's
   and geomean `<= strong + 0.15`; decomposition printed; **1.5924**, below
   the ≈1.72 expectation and below the 2.0 finding line.
6. **Measurement protocol.** Cap 10 s, 192 MB, `N = 1`, one host and session,
   three interleaved repeats; sets and digests driver-gated; plan 1 and 3
   rows not rewritten. The 19 completed candidate searches repeat
   `mate`/`nodes`/`child_evals`/`expansions` across all three repeats.
7. **Scope and provenance.** Nothing copied, so no `PROVENANCE.md` row; no
   training, data, thread, tablebase, default-guide, checker, proof-format,
   set, cap or pin change. `bench.md` gained the note, the row and the
   history entry; `bench/README.md` one line for `--candidate-bundled`.

## Findings

- **The tax was the digest, not the read.** The file read is ≈19 ms of the
  ≈25 ms `model` floor; the parse is ≈6 ms and the reference pays it too. The
  removable per-run cost is therefore ≈0.204 s (digest) + ≈0.019 s (read),
  not the plan's 0.234 s; the measured strong geomean is 1.5924 bundled and
  1.8292 file-only, both below the 1.72 arithmetic.
- **Embedding moves the cost to image paging.** A 73.5 MB binary on the
  repository's overlay filesystem pays ≈40 ms per exec more than on tmpfs;
  with the candidate there the same row reads 2.1441. The row puts both
  binaries on `/tmp` (the reference's own place) and records the overlay
  reading as evidence; this is an OS/filesystem effect, not a loader one.
- **Small cells are now ≈1.0–1.25.** `e026f93c8241` 1.0081, `ae8763570b09`
  1.0827, `9a8566095b1f` 1.2143, `1eb80b92f92c` 1.2510: the eight cells plan 1
  read 3.5–19.6 are decided by the edge, and the edge is now the reference's.
- **The remaining gap is the tree.** Same counters, same mates, same `.pvr`;
  the 11 large cells read 1.12–2.42 on per-node cost and depth, which the
  census places in child generation (28.75%) and legality (16.03%), not in
  inference (35.95%).
- **Coverage did not move.** `1051b3d28a27` is censored on both sides of both
  plans; the reference proves it in 6.13 s, the candidate cuts at 10 s. The
  milestone's 20/20 is a tree/search question, not an edge one.

## Scope changes and problems

- `ProveConfig` gained `model_named`/`network_named` (serde-skipped) so a
  `bundled-data` build uses its copy only when no path is named; the printed
  config gains `data_digest` (default `false`), which three config tests pin.
- The driver gained `--candidate-bundled` (exclusive with naming paths) and
  hashes the two repo files once when it is set.
- The first row attempt measured the bundled binary from `target/release`
  (overlay) and read 2.1441; it is kept, not deleted, as
  `matched-model-strong-targetfs/`. The booked run uses `/tmp` for both
  binaries.
- The plan's probe attribution ("69 MB read 27 ms") is corrected above; no
  measurement depends on it.

## Missing tests

- The row's wall and its 0.204 s digest saving are evidence, not a test: a
  10 s `matched-v1` run is too slow for `cargo test`. The digest contract is
  pinned by `tests/model_guide.rs` (default off, both digests on, counters
  identical, `hand` prints neither, `--data-digest` without `--json` is a
  usage error).
- The driver's bundled-data digest gate (needs `data/`) is not a unit test;
  the command-shape test pins the argv.
- The feature build is tested by running `cargo test --features
  bundled-data`, not by the default `make test`; recorded here, not in CI.

## Open parts and next steps

- The row is an edge-cost result; no search change is claimed. L2 stays a
  measured miss, L1 still has no memory-neutral slot.
- Milestone coverage needs 20/20: `1051b3d28a27` (and the time cut) is the
  target, not the edge.
- The census says the next lever is child generation/legality (44.8% of
  `core`), ahead of inference (35.95%) and table (3.79%).
- The reframe's session mode (`470MI bench --set`, one load, many proves) is
  still an owner decision (`PD1`); the measured 237 → 11 ms is its case.
