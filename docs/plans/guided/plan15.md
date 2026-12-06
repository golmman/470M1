# Plan 15 — G8: the aarch64 guide kernels, a per-node lever

**Item:** G8. **Session:** plan/execution. **Status:** planned 2026-12-06,
HEAD `62726bc`. **Owner:** readback — one thread **1.57x** provari's time on
the aarch64 scoreboard, 19/20 proved, target below 1.0x; this plan should move
it 15–25%. No owner question.

## Goal

Port the guide's scalar kernels to NEON and dotprod behind run-time detection,
bit-identical to their portable twins. Every counter, child, proof byte and
the tree stay identical; adopt if the four-cell wall clears the keep rule,
book a `goal-v1` row, report the headline.

**Why.** Report 14 recommended the tree lever, but that is an x86 reading: on
this host the probe reads node ratio **0.997** and time per node **1.46** on
four cells, so the gap is per node. x86 has AVX2 kernels; aarch64 runs the
portable scalar twins. The guide adds about 44% of `core`'s instructions at
200k evals. The tree lever waits until this gap closes.

**Expected outcome: positive for the headline, not the milestone.** The
four-cell factor 1.46 should read 1.15–1.25 if the kernels close 60–80% of the
per-node gap; per-node parity alone reads about 1.00 on this sample, so
`beat-provari` still needs a tree lever. If the census puts the guide below
30% of per-node `Ir`, stop after step 2 and book nothing.

## Probes (read-only, 2026-12-06, HEAD `62726bc`)

| Fact | Value |
| --- | --- |
| Host | aarch64 Apple M1, Asahi Fedora 44, kernel `7.3.4-401.asahi.fc44.aarch64+16k` |
| Cores | 8 online: 4 Firestorm (4–7, capacity 1024, 2.99 GHz) and 4 Icestorm (0–3, capacity 493, 2.06 GHz); cgroup quota 4 CPUs, `nproc` 4 |
| Memory, disk | cgroup 8 GiB; `/tmp` 7.7 GiB tmpfs; `/workspace` 303 GiB. Put oracle and tablebases under `/workspace/.oracle` |
| Instruments | `perf stat -e instructions:u,cycles:u` works through the Apple PMU and is per cluster: pin to CPU 4 for Firestorm; callgrind 3.27.1 gives exact `Ir`; no x86 AVX2 |
| Protocol | one process, 3 interleaved repeats, both sides pinned `taskset -c 4`; `schedutil`, boost off |

Matched-style probe, no tablebases, cap 10 s, 192 MB, `N = 1`, seed 0:

| Cell | Factor, candidate/reference | Node ratio | Length ours/reference |
| --- | ---: | ---: | ---: |
| `18985b7b1ff9` | 1.635 | 1.052 | 28/23 |
| `1afa6ba696a7` | 1.351 | 0.906 | 37/37 |
| `db6a741c723f` | 1.534 | 1.110 | 20/19 |
| `core` | 1.332 | 0.936 | 15/15 |
| geomean | **1.457** | **0.997** | |

`core` reads 30,540 instructions/node and 8,990 cycles/node against 25,783 and
6,318: ratios **1.184** and **1.423**, wall 1.33. Callgrind `core` at
`--evals 200000`: model 495.8M `Ir` / 13,559 nodes, none 276.1M / 10,836, hand
299.1M / 13,663; the guide is about 44% of model `Ir`; `output_for` is 11.6%
self. Pinned and unpinned agree within 4%, but pinning stays: E cores are 2x
slower.

## Decisions (Detail, recorded)

- **Lever.** The aarch64 guide kernels, not the tree. The tree is the next
  plan; this host's node ratio is 0.997 on the four cells.
- **Scope.** Mirror `avx2/`'s five kernels in
  `guide/nnue/neon/{mod,layer,dense}.rs`: `change_rows`, `products`, `list`,
  `first_layer`, `later_layers`. The first three use NEON; the dense layers
  use `dotprod` (`vdotq_s32`), with the portable twins as fallback.
  `vusdotq_s32` is unstable, so cast the u8 inputs (at most 127) to i8 and use
  the signed dot.
- **Detection.** `#[cfg(target_arch = "aarch64")]` plus
  `is_aarch64_feature_detected!("neon")` and `("dotprod")`; no build-time CPU
  assumption (`PD19`); the portable fallback is bit-identical.
- **Pinning.** Probes and rows pin both sides to Firestorm CPU 4 and record
  the core, cluster and quota in `env.json`; a different core is a
  re-baseline, stated in the owner summary.
- **Provenance.** The NEON files are new fragments adapted from our `avx2/`;
  add a `PROVENANCE.md` row and keep the upstream notice.
- **Instruments.** `perf stat` pinned to CPU 4; callgrind exact `Ir` as the
  cross-check; wall from the `--json` `ms`.

## Steps

1. **Setup (30 min).** `env.json`; `ORACLE_ROOT=/workspace/.oracle make oracle
   tablebases`; `data/fetch.sh`; baseline from `git archive HEAD` and
   candidate from the tree, both `--features bundled-data`; `N = 1`, seed 0;
   pin CPU 4.
2. **Census (30 min).** Re-run the four-cell probe and callgrind on `core`;
   record the guide share. If it is below 30% of `Ir` or the dense stacks are
   not the largest, stop and report.
3. **Implement (120 min).** NEON kernels, dispatchers and tests; every file
   under 10 KB; `PROVENANCE.md`.
4. **Verify (40 min).** Kernel tests bit-exact on this host; `--guide hand`
   counters and proofs identical; `make test`, `make test-full`, `make veto`;
   no new dependency, `unsafe` only in `#[target_feature]` kernels with
   `// SAFETY:`.
5. **Wall (40 min).** Four cells, baseline against candidate, 3 interleaved
   repeats, pinned; `instructions:u` and `cycles:u`; callgrind `Ir`/node;
   apply the keep rule.
6. **Row (50 min).** If adopted: `goal-v1` strong 20, defaults, 3 interleaved
   repeats against the session's reference; coverage, geomean, proof lengths;
   held-out 5; guard 3; ledger row, scoreboard, dashboard.
7. **Report (25 min).** `report15.md`, `measurements/plan15/` (README,
   `env.json`, census, wall, instructions, row, guard, held-out), initiative
   History, decisions if pinning or provenance moves one.

## Gates (pre-registered, in this order)

1. **Kernels bit-exact.** Every dispatcher equals its `*_portable` twin on the
   `kernel_tests` inputs: rows, products, list, dense layers, wrapping sums,
   sparse chunks, castling, en passant, explosion and both sides. A wrong
   value is a veto.
2. **Tree and values.** Default vs `--guide hand`/`--guide none` and candidate
   vs baseline: equal counters, `child_evals`, mate and `.pvr` sha256 on
   `core`, `18985`, `1afa`, `db6a`, `easy-win` at `--evals 200000 --seconds
   60`; then the 10 s cells. A mismatch is a veto: revert.
3. **Tests.** `make test`, `make test-full`, `make veto` green; licence gate
   unchanged; no new dependency; `unsafe` only in the kernels with
   `// SAFETY:`.
4. **Keep rule.** Adopt if baseline vs candidate four-cell wall geomean is
   `<= 0.95`, instructions and cycles per node fall on every cell, and
   coverage is unchanged; otherwise revert and book no row. A gain below 5%
   is a mechanism finding, not a row.
5. **Row.** Only after gate 4: coverage `>= 19/20`, every claim accepted by
   both checkers, proof length beside the same-session reference's mate.
   Held-out coverage `>=` the reference's; geomean no more than 0.15 above
   strong.
6. **Guard and determinism.** `--guide hand` 3 cells: geomean `<= 1.05`,
   counters and `.pvr` identical to baseline. Three repeats of a completed
   search give identical counters.
7. **Docs.** Every figure traces to a measurement file; budgets hold; the
   dashboard headline comes only from this session's row; the pinning
   re-baseline is stated.

## Blind spots

- Four cells, one host; the full row may read differently. The probe is a
  sample, not a row.
- `perf` counts Firestorm only; Icestorm is not measured. Callgrind at 200k
  evals stops before a mate, so its guide share is a diagnostic.
- The NEON kernels cover the guide only; search, rules, numbers and table work
  are unchanged. The `dotprod` path is unmeasured on a non-`dotprod` aarch64;
  the portable fallback is the guard. No x86 re-read; 1.0664 stays in the
  ledger.

## Non-goals, risks

No tree, search, default, set, cap, memory, thread, tablebase, proof-format,
checker or re-pin change; no training or new data; no `-C target-cpu` product
build. Effort ~5 h.

| Risk | Mitigation |
| --- | --- |
| NEON rounding differs from portable | bit-exact kernel tests; a mismatch is a veto |
| `dotprod` unavailable or the intrinsic is unstable | run-time detection; portable fallback; `vdotq_s32` only |
| Pinning changes the ruler | same-session both sides, `env.json`, re-baseline stated; no cross-host compare |
| The gain misses the keep rule | report it, book no row; the tree lever is next |
| Provenance debt | a row and header for the NEON fragments |
