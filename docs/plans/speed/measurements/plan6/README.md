# Plan 6 measurements — `atomic-movegen` 2.11.1 (`W11`)

Execution session, 2026-12-13, host `0aa5dec9aa8f` ([`env.json`](env.json)):
aarch64, 8 CPUs (0–3 Icestorm, 4–7 Firestorm), 16 KB pages, rustc 1.100.1,
LLVM 23.1.5. Cap 10 s, 192 MB, seed 0, one process at a time; one-thread runs
pin CPU 4, defaults rows `0-7`. Commands are in [`readings.sh`](readings.sh);
gates in [`gates.py`](gates.py) / [`gates.json`](gates.json).

**Outcome:** 2.11.1 is **adopted as a speed win**. Gates 1–9 pass. The
20-repeat long band is **0.99094** (12/12 cells better), the two crate
functions' census instructions fall **14.01%**, every one-thread counter and
`.pvr` byte is unchanged, and the profile is retrained on the pinned tree.
Headline **0.7345**, goal **0.2354**, guard **0.9396**.

## Pin, profile and builds

The pin is `atomic-movegen` **2.11.1**: checksum `0052e1fa…`, commit
`12099e6e…`, MIT; the changelog says no public API, legality, perft, move
order, FEN, terminality, `Always`/`Legal` key or `ZOBRIST_VERSION` change.
Both `Cargo.toml`s pin `=2.11.1`; `Cargo.lock` has one 2.11.1;
`scripts/unsafe_feature_gate.sh` selects the package by name. `PROVENANCE.md`
and `wishlist4.md` are updated (`W11` released; relative gate passed,
absolute target missed; item open).

**Scratch pinned tree (Detail).** Agents do not commit (`PD8`). The pin was
committed in a scratch clone at `/tmp/470M1-plan6-pin`
(`4604d5b`, parent `afd3509`) so `pgo_train.sh` could train a clean tree; the
product worktree holds the same six files uncommitted. The candidate built
from the product worktree is byte-identical to the scratch build
(`4a5d7e5b…`), so the profile applies to the product tree. The owner's pin
commit will have a different hash; the trained **tree** is the same.

| Artifact | Value | Evidence |
| --- | --- | --- |
| Baseline (2.11.0) | `01343361…fd2c32`, profile `52cd23a5…`, 0 warnings | [`builds/base.json`](builds/base.json) |
| Candidate (2.11.1) | `4a5d7e5b…c198fcc1`, profile `72a4722e…`, 0 warnings | [`builds/cand.json`](builds/cand.json) |
| Scratch build | same `4a5d7e5b…`, clean commit `4604d5b` | [`builds/cand-scratch.json`](builds/cand-scratch.json) |
| Fresh profile | `72a4722e…`, 10 runs/10 `.profraw`, train `c110f844…` | [`builds/trained-profile.json`](builds/trained-profile.json) |
| `make release` on it | reproduces `4a5d7e5b…`, 0 warnings | [`builds/release-adopted.json`](builds/release-adopted.json) |
| Preflight | `make test-full` green, differential 0/0, EP 87/0/0, release `01343361…` | [`builds/preflight.json`](builds/preflight.json) |

## Bands (CPU 4)

| Reading | Value | Evidence |
| --- | ---: | --- |
| A/A long, 20 repeats | **1.00052**, max \|r−1\| 0.00052 | [`aa/long.json`](aa/long.json) |
| A/A short, 5 then 20 repeats | 1.1751 then 1.0756 (recorded; no factor) | [`aa/short.json`](aa/short.json), [`aa/short-resized.json`](aa/short-resized.json) |
| **A/B long, 20 repeats** | **0.99094**, worst cell 0.99353 (`69b3`) | [`ab/long.json`](ab/long.json) |
| A/B short, 5 repeats | 0.8964 | [`ab/short.json`](ab/short.json) |
| Guard candidate/old | 0.9880 | [`guard/cand-vs-base.json`](guard/cand-vs-base.json) |
| Guard candidate/provari, 5 repeats | 0.9306 | [`guard/cand-vs-provari.json`](guard/cand-vs-provari.json) |
| Defaults candidate/old, `0-7` | 0.9881, 0 stalls both | [`threaded/`](threaded/summary.json) |

The A/B band was measured with `bench/ab.py` (plan 4's pattern): the plan's
`run_bench.py --side cand --baseline-bin` has no cell-subset flag, so it
cannot name the 12+4 band cells. Every A/B cell has identical `found`, `mate`,
`nodes`, `child_evals` and `expansions`; `.pvr` bytes are equal.

## Census (gate 6)

No-PGO debug-info builds of both pins, plan 5's ten-FEN probe (`--evals
200000`, CPU 4), two passes each; both reproduce within 1%, nodes **80,304**
on both.

| Fact | 2.11.0 | 2.11.1 |
| --- | ---: | ---: |
| `castling_rights_after` | 18.32 Ir/call, 13.26 calls/node | **inlined, no out-of-line call** |
| `child_effect_with_occupancy` | 33.15 Ir/call | **30.55 Ir/call** (target ≤31, recorded) |
| Two functions, total Ir | 235.67M | **202.66M (-14.01%)** |

[`census/base.json`](census/base.json), [`census/cand.json`](census/cand.json);
the script is [`census.py`](census.py) (one-off: `bench/profile.py` aggregates
by source area, not per symbol). The inlined case has no
`instructions_per_call`; the script treats two zero-call passes as
reproduced.

## Rows (gate 9)

| Row | New | Old, same session | Evidence |
| --- | ---: | ---: | --- |
| Headline `goal-v1` strong, `--threads 1`, 3 repeats | **0.7345** (18/20) | 0.7442 (18/20) | [`rows/goal-strong-new`](rows/goal-strong-new/summary.json) |
| Held-out | **0.8832** (4/5; bar 0.8845) | — | [`rows/goal-held-out-new`](rows/goal-held-out-new/summary.json) |
| Guard row, 3 repeats | **0.9396** (3/3) | 0.9549 (plan 4) | [`guard/row`](guard/row/summary.json) |
| Goal `best-v1` strong, defaults, 5 repeats, `0-7` | **0.2354** (17/24) | 0.2326 (15/24) | [`rows/best-strong-new`](rows/best-strong-new/summary.json) |

On the 18 common headline cells the new binary is **0.9870** of the old
(long band 0.8429 -> 0.8350 = node ratio 0.878 × time per node 0.9684 ->
0.9594). On the 15 common goal cells it is **0.9995**; the goal number rises
from 0.2326 to 0.2354 only because the new row claims two more cells. The
long band is unchanged in shape; the gain is per-node time. All claims are
accepted by `470MI check` and `provari check` ([`claims.json`](claims.json),
[`proofs.json`](proofs.json));
18/18 A/B and guard `.pvr` files are byte-equal.

## Blind spots

One host and CPU family; no PMU; the profile's `source.commit` names the
scratch pinned commit, not the product repo HEAD (the tree is byte-identical,
proved by the matching candidate digest); the short band is unstable and
carries no factor; the census counts instructions, not time.
