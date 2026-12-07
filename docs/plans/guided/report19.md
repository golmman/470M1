# Report 19 — `G8`: the macOS-VM re-baseline, the stall test, the node census

**Plan:** [plan19](plan19.md). **Session:** execution, 2026-12-07. **Elapsed
time:** ~2 h, including the oracle and tablebase build, two bundled builds,
`make test`, `make test-full`, the veto, six driver rows, the stall test, the
fixed-cost probe and the census. **Status:** executed as written; no product
change. Re-baselined on this host: single-thread **1.1056** (20/20), matched
**1.1077** (20/20), guard **0.9326**, held-out **1.0235** (goal row; the matched
held-out is **1.0171**). A/A **0.9996**, no
stall, and the next lever named with its estimate.

## Owner summary

1. **Did it work?** Yes. The numbers are re-read on this machine, nothing in
   the product changed, and the diagnosis found a lever worth about 7%.
2. **Where are we?** **1.11x** provari's time on one thread, 20/20 proved,
   target below 1.0x. The previous 1.07x was the M1 machine; a score holds
   only on its own machine, so this is a re-baseline, not a regression.
3. **Surprise.** The short-search stall is gone on this 4 KB-page machine,
   and the biggest single cost is not the search: writing the 128 MB table
   before the search starts costs about 5 ms every run, which is a third of
   the wall on the shortest positions.
4. **Needed from you.** **Direction:** make the next plan the lazy
   table/proof allocation (recommended, ~1.03) or the longer-mate search work
   (~1.065)? **If nothing:** the allocation fix, with its own row.
5. **Next.** The allocation fix, then the longer-mate search, then the 144 MB
   table behind a fixed stall.

## Goal and verdict

Three goals, all met:

1. **Re-read the lines.** `goal-v1` strong **1.1056** (20/20, no unstable, no
   censored), matched-v1 **1.1077** (20/20), held-out **1.0235**, guard
   **0.9326**. Booked as a per-host re-baseline, `PD19`.
2. **The stall.** It does not exist on this host: no cell has 2 of 10 `c144`
   runs 20 ms over base's maximum, and `4445`'s median ratio is **1.0145**.
3. **The census.** *Longer* proofs carry **0.742** of the log node excess,
   *wider* trees **0.412**; the next L4 plan is why our search settles on
   longer mates.

The plan's expectation held: no gain, a new per-host headline in 1.0–1.15.

## Results

Evidence: [`measurements/plan19/`](measurements/plan19/README.md); host,
hashes, sets and builds in `env.json` and `build.json`.

- **Host resolution (gate 5).** The A/A (`aa/`), base against itself,
  `goal-v1` strong, 5 interleaved repeats: **0.9996**, 20 claimed, no
  unstable cell. `|r - 1| = 0.0004 <= 0.004`, so this host resolves a 1%
  lever and keep-rule A/B runs are allowed here.
- **The row (gate 6).** `goal-v1` strong 20 against `m1t`, 3 repeats,
  defaults, bundled: **1.1056**, coverage **20/20**, no unstable cell, no
  censored. All 20 candidate claims passed `470MI check` and `provari check`;
  all 20 reference proofs passed `provari check` with tablebases. Lengths
  against same-session reference mates: 37/32, 28/23, 37/37, 23/23, 18/18,
  13/15, 17/17, 29/25, 17/21, 31/24, 27/35, 11/11, 7/7, 31/31, 37/36,
  13/13, 20/19, 24/24, 34/32, 7/7. The old censored cell `1051` is proved
  here, in 7.07 s against the reference's 6.33 s, but with a 37-move proof
  against provari's 32.
- **Held-out, after strong (gate 6).** `goal-v1` held-out 5: **1.0235**,
  5/5, delta **−0.0821** against strong, every claim accepted. The matched
  held-out reads **1.0171** (5/5, delta −0.0906).
- **The guard (gate 6).** `--guide hand`, 3 cells: **0.9326**, 3/3, inside
  1.05; `core` 0.9915, `1eb` 1.0147, `db6a` 0.8063. Claims 3/3.
- **Gate 3's value, recorded not gated.** `matched-v1` strong: **1.1077**,
  20/20, claims 20/20. Our side is identical in both columns; provari's wall
  barely moves without tablebases on these cells, so the two rows nearly
  coincide.
- **Tests (gate 3).** `make test`, `make test-full` and `make veto` are green
  on HEAD; this is the first run on a 4 KB-page aarch64 kernel.
- **Determinism and tree identity (gate 4).** Three repeats of model `core`,
  model `18985` and hand `core` are identical in counters and `.pvr` bytes,
  with logging and proof collection on and off, and equal plan 16's counters.
  All 47 searches that plan 16 also completed have its `nodes`, `child_evals`
  and `mate` (`gate4.json`); the 48th, `1051`, was censored in plan 16 and is
  proved here.
- **The stall test (gate 7).** `base` against `c144` (144/47/1), 10
  interleaved repeats on the 7 short cells: **no stall**. Ratios 1.0145,
  1.0108, 0.9825, 1.0209, 1.0246, 0.9987, 0.9791; no cell has two runs
  20 ms over base's maximum. On this 4 KB-page kernel `hpage_pmd_size` is
  2 MB, exactly the advice's alignment, so the table's huge pages are
  covered. The M1 kernel is 16 KB with 32 MB huge pages, where the same
  fixed 2 MB alignment leaves up to ~32 MB at each end (and the 16 MB
  remainder of 144 MB) on base pages; that is the leading hypothesis for
  the M1 stall, and the fix is to size the advice from `hpage_pmd_size`.
- **Fixed cost (gate 7's second clause).** `base`'s system-time share of
  wall is 19.2% / 8.0% / 56.0% / 36.0% / 42.7% / 10.7% / 65.8% on
  `4445`/`461`/`ae87`/`1eb`/`9a85`/`c580`/`e026`: six of seven are at or
  above 10%, so table set-up is a lever. The `--evals 1` pair holds the tree
  at the root and changes only the memory plan: the 192 MB split costs
  **5.35 ms** on `4445` and **4.55 ms** on `e026` over `--memory 1`, about
  1,800 and 1,000 minor faults, while the `--version` exec floor is ~1 ms
  (0.8 ms of it system). Writing the
  table and proof shares before the search starts is the cost; a lazy
  allocation that faults pages in as they are written would not pay it where
  the search writes few pages.
- **The census (gate 8).** Nine strong cells have factor `>= 1.15`. Four are
  *longer* (`61e7` 29/25, `889` 31/24, `c2bf` 37/36, `dfc0` 34/32) with node
  ratios 1.180, 1.193, 1.140, 1.309; five are *wider* (`1eb`, `ae87`, `b9a7`,
  `dd3f`, `e026`), of which only `b9a7` (1.231) and `dd3f` (1.253) carry node
  excess. `1eb` (0.978), `ae87` (1.000) and `e026` (1.000) are at node parity
  or below: their factor is per-node or fixed cost, not the tree. Every first
  attacker move agrees, so no cell is *other line*. Log node excess:
  **longer 0.742, wider 0.412**. Nodes per proof move (ours/provari's):
  375/383, 31,263/30,730, 62,254/67,427, 139/139, 86,462/70,231,
  93,718/84,479, 67,257/53,661, 54,124/43,946, 23/23.
- **Sizing** (`sizing.json`, arithmetic). Removing the longer class's node
  excess, time per node held, reads **1.0654**; the wider class **1.0831**;
  both **1.0437**. A fixed 4.9 ms cut on every cell reads **1.0302**
  (1.0338 if only the seven short cells are cut, so the estimate is not an
  artefact of the long cells).

## Gates

| Gate | Reading |
| --- | --- |
| 1 owner answer | **Recorded.** Direction silence means yes; executed as written |
| 2 correctness | **Pass.** Every claim on every booked row accepted by `470MI check` and `provari check`; every reference proof by `provari check` with tablebases |
| 3 tests | **Pass.** `make test`, `make test-full`, `make veto` green on HEAD |
| 4 determinism | **Pass.** Repeats identical; all 47 comparable searches equal plan 16's counters and mate |
| 5 host resolution | **Pass.** A/A 0.9996, 0 unstable: this host gates a 1% lever |
| 6 rows | **Pass.** Booked as measured; guard 0.9326 `<= 1.05`; gate 3's 1.1077 recorded, not gated |
| 7 stall | **No stall.** Host-specific; 16 KB-kernel huge-page coverage is the leading hypothesis; system share reported, table set-up is a lever |
| 8 census | **Applied.** Longer carries more log node excess; next L4 plan is the longer mates; 1.0654 with that excess removed |
| 9 docs | **Pass.** Every figure traces to a measurement file; the dashboard says "re-baselined" |

## Scope changes and problems

- **Two extra measurements (Detail).** The matched held-out row (5 cells) was
  run so the scoreboard's held-out line has a same-session reading; the
  fixed-cost probe (`--evals 1` at 192 MB and 1 MB) was added to turn the
  system-time share into a number. Both are diagnostics and book nothing
  beyond the rows above.
- **`c144` was rebuilt (Detail).** Plan 18 reverted its split, so the
  diagnostic binary was rebuilt from `git archive HEAD` with only
  `dfpn/memory.rs` replaced by plan18's rule; its diff is `c144.diff`. It is
  never shipped.
- **The container name differs from the plan's probe** (`c4e248ae7528`
  against `d71de0c90b21`); the kernel, page size, CPU flags, quota and THP
  settings match the probe. Recorded in `env.json`.
- **No problem blocked a row.** The oracle built from the pin and its digest
  equals `bench.md`'s (`3cd1a4ec…`), not plan18's M1 build (`19816d03…`).

## Blind spots

- One VM host; the guest cannot see or choose fast against slow cores. The
  A/A bounds the noise but only for this session.
- No hardware counters: the fixed-cost split uses `ru_minflt`/`ru_stime` and
  the `--evals 1` pair, not a profile of the allocation.
- A no-stall reading cannot confirm the 16 KB-kernel hypothesis; no 16 KB
  host is present.
- The census reads outcomes (length, nodes, first move), not the search's
  internals, and three of its nine cells are node-neutral, so their factors
  say nothing about tree width.

## Missing tests

None: no product code changed. The rejected `c144` split lives only in
`c144.diff`; the shipped tree is HEAD and its tests pass.

## Next steps

1. **Lazy table and proof allocation (recommended).** Allocate the shares so
   the kernel zeroes pages on demand instead of writing them up front; the
   fixed cost measured here is 4.5–5.4 ms, and the wall what-if is **1.1056 →
   ~1.03** (upper bound: pages a long search writes anyway still fault). It
   is tree-invariant, so the gate is counters and `.pvr` bytes, not wall
   alone. Cheapest decisive check: `--evals 1` at 192 MB against a prototype
   that allocates with zeroed, untouched pages, on `e026` and `4445`.
2. **L4: why our search settles on longer mates.** Removing the longer
   class's node excess reads **1.0654**. Cheapest decisive check: on `61e7`
   and `889`, compare our score and ordering at the first move where our
   proof's length leaves provari's, with no build.
3. **The 144 MB table, once the allocation is lazy.** The M1 stall's leading
   cause is the 2 MB-aligned advice on a 32 MB-huge-page kernel; sizing it
   from `hpage_pmd_size` is a few lines, and the table is worth ~1% on long
   searches. Together with (1) the estimate is ~1.02 on this host, still
   above 1.0 without (2).

## Files

- [`measurements/plan19/`](measurements/plan19/README.md): env, build, A/A,
  goal and matched rows, guard, determinism, gate 4, stall, fixed cost,
  census, sizing, `c144.diff`.
- `docs/bench.md`: the ledger rows, the scoreboard, the history entry and the
  pin.
- `docs/plans/README.md`: the dashboard, re-baselined.
- `docs/plans/guided/initiative.md`: history and open work.
