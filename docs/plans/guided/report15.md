# Report 15 — `G8`: the aarch64 guide kernels

**Plan:** [`plan15.md`](plan15.md) (`G8`, NEON/dotprod kernels). **Session:**
execution, 2026-12-06. **Elapsed time:** ~3 h, including the oracle and
tablebase fetch, two builds, the census, gate 1, the four-cell wall, the
instruction readings, the row, the same-session baseline row, held-out and
the guard. **Status:** executed on aarch64. The kernels are adopted; one
`goal-v1` row is booked.

## Owner summary

1. **Did it work?** Yes. The learned guide's last scoring step now uses the
   processor's vector instructions; the same search costs about 27% less wall
   and 17% fewer instructions per node on four measured positions, and moved
   no node, number or proof byte.
2. **Where are we?** **1.09x** provari's time on one thread, 19/20 proved,
   target below 1.0x. The same-session pre-change reading is 1.39x; plan 14's
   1.57x was another session and is not comparable.
3. **Surprise.** The gain is larger than the plan's 15–25% estimate: the
   four-cell wall is **0.734** and the row moves **1.39 -> 1.09**. The
   reference also reads slower on this session's host, so the headline is
   re-baselined and stated as a per-machine reading.
4. **Needed from you.** Nothing.
5. **Next.** If nothing, the tree lever: the remaining 0.09 is the node
   ratio, not per-node work.

## Goal and verdict

Goal: port the guide's scalar kernels to NEON and `dotprod` behind run-time
detection, bit-identical to their portable twins, keep every counter, child,
proof byte and the tree identical, and adopt only if the four-cell wall
clears the keep rule. **Met.** The kernels are adopted, the four-cell wall is
**0.7344**, instructions and cycles per node fall on every cell, coverage is
unchanged, and the `goal-v1` row is **1.0919** (19/20). The milestone is not
reached.

## Results

Evidence: [`measurements/plan15/`](measurements/plan15/README.md); host,
binaries, pinning and digests in `env.json`.

- **Census** (`census.json`). `core` at 200k evals: guide **32.3%** of `Ir`,
  dense stacks **21.9%**, so the plan's stop rule clears. The pre-NEON
  baseline's four-cell probe reads **1.4538** against provari (plan probe
  1.457); the candidate's derived probe is **1.0677**.
- **Kernels** (`neon/`). `change_rows`, `products`, `list`, `first_layer` and
  `later_layers`; the dense layers use `vdotq_s32` with the u8 inputs cast to
  i8 (at most 127), the portable twins remain the fallback. Detection is
  `#[cfg(target_arch = "aarch64")]` plus `is_aarch64_feature_detected!`;
  no build-time CPU assumption. Each file is under 8 KB; `PROVENANCE.md`
  has the four rows.
- **Gate 1, kernels bit-exact.** `kernels_as_portable` passes; every
  dispatcher equals its `*_portable` twin over rows, products, lists, dense
  layers, wrapping sums, sparse chunks, castling, en passant, explosion and
  both sides.
- **Gate 2, tree and values** (`gate1.json`). 30 cases, **0 moved**: five
  cells × default, hand and none at `--seconds 60 --evals 200000`; then
  default at 10 s and hand/none at a completing `--evals 100000000`. Equal
  counters, `child_evals`, mate and `.pvr` sha256. The 10 s hand/none
  counters are wall-cut and were replaced by the deterministic cap; the
  first pass's three "failures" were that cut, not a value difference.
- **Tests.** `make test`, `make test-full` and `make veto` passed. The
  checker and licence gates are unchanged; no new dependency; `unsafe` only
  in the `#[target_feature]` kernels with `// SAFETY:`.
- **Wall** (`wall/`, `wall.json`). Baseline `git archive HEAD` against the
  candidate, 10 s, 3 interleaved repeats, both pinned to CPU 4: `18985`
  **0.7094**, `1afa` **0.7301**, `core` **0.7525**, `db6a` **0.7465**;
  geomean **0.7344**; counters and coverage 4/4 identical.
- **Instructions** (`instructions.json`). `perf stat -e
  instructions:u,cycles:u` works on this host through the Apple PMU, pinned
  to Firestorm CPU 4. Per node, in the wall's order: instructions **0.8272 / 0.8310 /
  0.8337 / 0.8226**, cycles **0.7588 / 0.7755 / 0.7793 / 0.7623**, all four
  lower; geomeans **0.8286 / 0.7689**. Callgrind exact `Ir` per node agrees:
  **0.8273 / 0.8310 / 0.8337 / 0.8226**, geomean **0.8286**. The census puts
  the dense stacks at 21.9% of `Ir` before and 6.1% after; that difference is
  essentially the whole 16.6% `Ir` cut.
- **Row** (`goal-strong/`). Coverage **19/20**; geomean **1.0919** over the
  19 claimed cells; `1051b3d28a27` censored, bound **1.1069**; no unstable
  cell. Factors in cell-id order 1.1505 / 0.9879 / 1.0291 / 0.8458 / 0.9435
  / 1.0077 / 1.2852 / 0.9260 / 1.2822 / 0.7299 / 1.1145 / 1.1566 / 1.3476 /
  1.2424 / 0.9836 / 1.1493 / 1.3502 / 1.4943 / 1.0303. Lengths against the
  same-session reference mates 28/23, 37/37, 23/23, 18/18, 13/15, 17/17,
  29/25, 17/21, 31/24, 27/35, 11/11, 7/7, 31/31, 37/36, 13/13, 20/19, 24/24,
  34/32, 7/7; `child_evals` 15.66M / 31.42M / 0.10M / 1.84M / 0.39M / 0.87M
  / 11.59M / 3.75M / 22.86M / 30.11M / 0.08M / 0.02M / 31.93M / 47.48M /
  0.78M / 8.03M / 19.76M / 28.08M / 0.002M. Every claim (19/19) was accepted
  by `470MI check` and `provari check`; every reference proof (19/19) by
  `provari check` with tablebases.
- **Same-session baseline row** (`goal-baseline/`, diagnostic, not booked).
  The pre-NEON binary against the same reference reads **1.3869** (18/20);
  on the 18 common claimed cells the candidate row is **0.7816** of it. The
  candidate also proves `c2bf494a61e0`, which the baseline misses.
- **Held-out, after strong** (`goal-held-out/`): 5/5, geomean **1.0064**,
  delta **−0.0855** vs strong; every claim accepted.
- **Guard** (`guard/`): `--guide hand` 3/3, geomean **0.9526**. Candidate
  against baseline (`guard-baseline/`) is 3/3, geomean **0.9989**, with
  identical counters; the 100M-eval hand pass has identical `.pvr` sha256.

## Scope changes and problems

- **Host and reference (Goal, pre-authorised by `PD19`).** The plan's
  readback was 1.5716. This session's reference is the same pinned provari
  commit, rebuilt from source (a fresh build reproduced the recorded
  sha256), but on this host it reads the pre-NEON row at **1.3869**, not
  1.5716. The row is therefore a per-host reading, and the headline is
  re-baselined: **1.3869 -> 1.0919**. Pinning is not the cause: on `18985`
  the pinned and unpinned reference agree within 1%. Plan 14's 1.5716 and
  plan 11's x86 1.0664 stay in the ledger.
- **Pinning (Detail).** Both sides pin to Firestorm CPU 4, as the plan
  pre-registered; `env.json` records the core, cluster and quota. Pinned and
  unpinned agree within 4% on the probe, but pinning stays because the E
  cores are slower.
- **Tablebase path (Detail).** The pre-registered set names
  `/tmp/470M1-oracle/tablebases/3-4-5`; `/tmp/470M1-oracle` is a symlink to
  `/workspace/.oracle`, so the set and the Makefile agree. A `tmpfs` copy of
  the tablebases read the same as the workspace copy on `18985`.
- **Gate 2 cap (Detail).** A 10 s hand/none run is wall-cut, so its counters
  cannot be compared; the gate uses `--evals 100000000` for those guides and
  keeps the 10 s pass for the default. This is the plan14 gate's shape.

## Blind spots

- Four cells, one aarch64 host; the full row is the 20-cell reading above.
  `perf` counts Firestorm only; Icestorm is not measured.
- Callgrind at 200k evals stops before a mate, so its guide share is a
  diagnostic.
- The NEON kernels cover the guide only; search, rules, numbers and table
  work are unchanged. The `dotprod` path is unmeasured on a non-`dotprod`
  aarch64; the portable fallback is the guard.
- The row's reference is this session's build and host; it is not comparable
  with plan 14's 1.5716. The same-session baseline row is the diagnostic that
  separates the reference re-read from the kernel effect.
- No x86 re-read; plan 11's 1.0664 stays in the ledger.

## Missing tests

None. The kernel test covers every dispatcher; the portable twins are the
fallback and remain tested. No tree, proof-format, checker, default, set,
cap, memory or tablebase change.

## Open parts and next steps

- **Option 1 (recommended): the tree lever.** Per-node work is now within
  17% of the pre-NEON cost and the row is 1.09; the remaining distance is the
  node ratio, as report 12 sized it. Cheapest decisive check: count extra
  nodes per proof move on one cell against provari's tree.
- **Option 2:** re-read the kernels on a non-`dotprod` aarch64 and on x86, to
  test the fallback and the portability of the gain. Cheapest decisive check:
  the four-cell wall on each host.
- **Option 3:** the numbers step. It is second to the tree lever.

**Follow-up prompt (option 1):** "Execute an execution session in `guided`,
item G8, on the tree lever: find where our node count exceeds provari's per
proof move and size one tree change."
