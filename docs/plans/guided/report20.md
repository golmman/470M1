# Report 20 — `G8`: L6, zero-on-demand table and proof pages

**Plan:** [plan20](plan20.md). **Session:** execution, 2026-12-07. **Elapsed
time:** ~3 h, including two prototype builds and a third byte-identical final
build, `make test`, `make test-full`, the veto, the fixed-cost probe, the
48-search tree check, two A/A passes, the wall A/B and five booked rows.
**Status:** executed; **adopted** on the wall A/B. Re-read on this host:
single-thread **1.0477** (20/20), matched **1.0675** (20/20), held-out
**0.9881**, guard **0.9228**.

## Owner summary

1. **Did it work?** Yes. The table and proof pages are no longer written up
   front, the tree is byte-identical, and the short positions got about 6%
   faster.
2. **Where are we?** **1.0477x** provari's time on one thread, 20/20 proved,
   target below 1.0x. It was 1.11x before this change.
3. **Surprise.** The simple zeroed allocation only got half the win: Rust
   zeroes an over-aligned allocation itself. An explicit anonymous mapping
   got the rest and removed the fixed cost completely.
4. **Needed from you.** **Direction:** next lever — why our search settles on
   longer mates (recommended), or the 144 MB table now that its fixed cost is
   gone? **If nothing:** the longer-mate work.
5. **Next.** The longer-mate work (L4), then the 144 MB table (L5) behind it.

## Goal and verdict

Three goals, all met:

1. **Allocate on demand.** The table, its filter and the proof share come
   from one anonymous mapping, so the kernel supplies zeroed pages on first
   write; the eager `Vec` path remains for other hosts and a failed mapping.
2. **Prove the tree unchanged.** Three-repeat determinism and all 48 searches
   plan 19 completed give the same counters, and the guard's `.pvr` bytes are
   identical.
3. **Measure, then adopt.** The `--evals 1` pair passes gate 6, and the
   strong-20 wall A/B reads **0.9381** `<= 0.99`, so the change is adopted and
   booked.

The plan expected ~1.03. The measured wall A/B is 0.9381 because the gain is
concentrated in the short cells; the booked `goal-v1` row is **1.0477**
against plan 19's 1.1056.

## Results

Evidence: [`measurements/plan20/`](measurements/plan20/README.md); host,
hashes, sets and builds in `env.json` and `build.json`. The final source
builds byte-identically to the measured binary (`0a0969a7…d2318d`).

- **Fixed cost (gate 6).** `base` 192 MB minus 1 MB costs **4.83 ms** on
  `4445` and **4.60 ms** on `e026` (1,321 / 1,584 minor faults). Option A
  (`alloc_zeroed`) reads **2.68 / 1.87 ms** and 571 / 401 faults: Rust's
  allocator only uses the lazy `calloc` path up to alignment 16, and
  `Cluster` is `align(64)`, so it zeroes the 128 MB itself. Option B, the
  anonymous mapping, reads **−0.005 / 0.136 ms** and **24.5 / 200 faults**,
  inside the 1.5 ms and 250-fault bars. The memo keeps its eager 1 MB path.
- **Tree identity (gate 4).** Model `core`, model `18985` and hand `core`:
  three repeats each with logging and a proof, then once plain, are identical
  in counters and `.pvr` bytes, and identical to base. All **48/48** searches
  plan 19 completed equal its `gate4.json` `nodes`, `child_evals` and `mate`.
- **Host resolution (gate 5).** Two A/A passes: **1.0042** (18/20, unstable
  `ae87`, `c580`) and **0.9998** (19/20, unstable `c580`). The first is 0.0002
  over the 0.004 bar, the second inside; the host resolves about 0.4%, and the
  6.2% A/B is far outside that.
- **Wall A/B (gate 7).** Base against mapped, `goal-v1` strong 20, 5
  interleaved repeats, defaults: **0.9381**, 20/20 claimed, no unstable. The
  short cells carry the gain (`e026` 0.6627, `ae87` 0.7189, `9a85` 0.8048,
  `1eb` 0.8312); the long cells sit near 1.0 (`b9a7` 1.0005, `c2bf` 0.9997,
  `dfc0` 0.9979, `889` 1.0078).
- **The row (gate 8).** `goal-v1` strong 20 against `m1t`, 3 repeats:
  **1.0477**, 20/20, no unstable, no censored. Lengths against same-session
  reference mates: 37/32, 28/23, 37/37, 23/23, 18/18, 13/15, 17/17, 29/25,
  17/21, 31/24, 27/35, 11/11, 7/7, 31/31, 37/36, 13/13, 20/19, 24/24, 34/32,
  7/7. Every candidate claim accepted by `470MI check` and `provari check`;
  every reference proof by `provari check` with tablebases.
- **Matched and held-out.** `matched-v1` strong **1.0675** (20/20), same
  lengths and counters; goal held-out **0.9681** (5/5, delta −0.0796),
  matched held-out **0.9881** (5/5, delta −0.0794).
- **The guard (gate 8).** `--guide hand`, 3 cells: **0.9228**, 3/3, inside
  1.05; `1eb` 0.9807, `core` 0.9882, `db6a` 0.8109. Counters and `.pvr` bytes
  equal base on all three.
- **Tests (gate 3).** `make test` and `make test-full` green, including the
  veto and the `unsafe-feature` gate; the zeroed-and-drop test and its eager
  fallback twin pass. The `unsafe` sites carry `// SAFETY:` notes; the sealed
  `Zeroed` marker is implemented only for `Cluster`, `Entry` and `u64`.

## Gates

| Gate | Reading |
| --- | --- |
| 1 owner answer | **Recorded.** Direction silence means L6; executed as written |
| 2 correctness | **Pass.** Every claim on every booked row accepted by `470MI check` and `provari check`; every reference proof by `provari check` with tablebases |
| 3 tests | **Pass.** `make test`, `make test-full`, veto, zeroed-and-drop tests green |
| 4 tree identity | **Pass.** Repeats identical; 48/48 equal plan19's counters and mate; guard `.pvr` bytes equal |
| 5 host resolution | **At the boundary.** 1.0042 then 0.9998; the host resolves ~0.4%, and the 6.2% A/B is far outside it |
| 6 fixed cost | **Pass.** Mapped −0.005 / 0.136 ms, faults 24.5 / 200; option A failed at 2.68 / 1.87 ms |
| 7 wall A/B | **Pass.** 0.9381 `<= 0.99`, 20/20 claimed, no unstable, gate 4 holds; adopted |
| 8 rows | **Pass.** Booked as measured; guard 0.9228 `<= 1.05` with identical counters and bytes; dashboard from the `goal-v1` row |
| 9 docs | **Pass.** Every figure traces to a measurement file; the headline is re-read and names the host |

## Scope changes and problems

- **Option A failed gate 6 (Detail).** The plan's risk row says "then B
  once", so the prototype moved from `alloc_zeroed` to an anonymous `mmap`;
  option A's binary and reading are kept in the evidence. This is the one
  design change, and it is inside the plan's options.
- **The memo stays eager (Detail).** It is 1 MB, outside the plan's three
  shares, and not the measured fixed cost; it is left for a later plan.
- **A/A at the boundary (Detail).** The first pass is 0.0002 over the
  pre-registered bar. The second pass is inside, and the A/B effect is an
  order of magnitude larger than the boundary, so the adoption is not
  sensitive to it; both passes are reported.
- **No problem blocked a row.** The oracle, tablebase and data digests equal
  `bench.md`'s pins; the host is plan 19's container and kernel.

## Blind spots

- One VM host; the two A/A passes are the only noise bound, and one sat on
  the bar.
- No hardware counters: the fixed-cost split uses `ru_minflt`/`ru_stime` and
  the `--evals 1` pair, not a profile of the mapping.
- `--evals 1` holds the tree at the root, so it measures allocation, not the
  search's fault pattern; the per-cell A/B shows long searches gain least.
- No x86, non-`dotprod` aarch64, `best-v1` or multi-thread reading.

## Missing tests

None for the change. The mapping path, its eager fallback, and the
zeroed-and-drop contract have unit tests; the 48-search gate and the guard
bytes cover the tree. A forced `mmap` failure is not exercised on this host;
the fallback is the old `try_reserve_exact` path and is tested directly.

## Next steps

1. **L4: why our search settles on longer mates (recommended).** Plan 19's
   census put 0.742 of the log node excess in longer proofs and read 1.0654
   with that excess removed; against today's 1.0477 the same arithmetic is
   the largest named lever. Cheapest decisive check: on `61e7` and `889`,
   compare our score and ordering at the first move where our proof's length
   leaves provari's, with no build.
2. **L5: the 144 MB table, now that its fixed cost is gone.** The lazy pages
   remove the allocation cost that made the short-cell stall expensive; the
   144 MB split is worth about 1% on long searches. It is a table-size change,
   so `PD21`'s wall/claims guard applies.
3. **The goal score and the other CPU families** stay open from the
   initiative: the multi-thread line is still plan 9's, and the kernels/memo
   have no x86 or non-`dotprod` reading.

## Files

- [`measurements/plan20/`](measurements/plan20/README.md): env, build, fixed
  cost, determinism, gate 4, two A/A rows, wall A/B, the booked rows, guard.
- `docs/bench.md`: the ledger rows, the scoreboard and the pin.
- `docs/plans/README.md`: the dashboard, re-read.
- `docs/plans/guided/initiative.md`: history, L6 marked done, open work.
- `crates/atomic-470m1/src/table.rs`, `proofs.rs`: the `Pages` mapping and
  the sealed `Zeroed` marker.
