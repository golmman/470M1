# `guided` plan20 evidence — `G8`, the lazy table and proof pages

One session, 2026-12-07, container `c4e248ae7528`, the same **aarch64** Apple
Virtualization VM as plan19 (4 KB pages, 2 MB huge pages, cgroup quota 4,
`N = 1`, cap 10 s, 192 MB, seed 0, one process on CPU 1). Base `git archive
HEAD` (9f6b8e7) with `bundled-data`, sha256 `23645d63…bd0ff7`, identical to
plan19's base. The adopted prototype is `Pages<T>` over an anonymous `mmap`,
sha256 `0a0969a7…d2318d`; the final source, after the test and clippy edits,
rebuilds to that exact digest. option A (`alloc_zeroed`) is kept as the rejected
binary, `735c10a5…3cdc78`. Host, hashes and sets are in [`env.json`](env.json);
builds in [`build.json`](build.json).

**Verdict: adopted.** The mapped pages remove the fixed cost (gate 6), the
tree is byte-identical (gate 4), and the strong-20 A/B reads **0.9381**. The
booked `goal-v1` row is **1.0477** (20/20), matched **1.0675** (20/20),
held-out **0.9881**, guard **0.9228**.

## Result

| Item | Reading | File |
| --- | --- | --- |
| Fixed cost, `--evals 1` pair, 10 repeats | base 4.83/4.60 ms; option A 2.68/1.87 ms; **mapped −0.005/0.136 ms**, minor faults **24.5/200** | [`fixed_cost.json`](fixed_cost.json) |
| Gate 6 | **Pass** on the mapped binary: cost `<= 1.5 ms`, faults within 250 | [`fixed_cost.json`](fixed_cost.json) |
| Determinism | model `core`/`18985`, hand `core`: 3 repeats identical counters and `.pvr`; base and prototype identical | [`determinism.json`](determinism.json) |
| Gate 4, tree identity | **48/48** searches equal plan19's `gate4.json` (`nodes`, `child_evals`, `mate`) | [`gate4.json`](gate4.json) |
| A/A, base vs base | pass 1 **1.0042** (18/20, 2 unstable); pass 2 **0.9998** (19/20, 1 unstable) | [`aa/`](aa/), [`aa2/`](aa2/) |
| Wall A/B, `goal-v1` strong, 5 repeats | **0.9381**, 20/20 claimed, no unstable | [`wall-ab/`](wall-ab/) |
| `goal-v1` strong 20 vs `m1t`, 3 repeats | **1.0477**, 20/20, no unstable, no censored | [`goal-strong/`](goal-strong/) |
| `goal-v1` held-out 5, after strong | **0.9681**, 5/5, delta **−0.0796** | [`goal-held-out/`](goal-held-out/) |
| `matched-v1` strong 20, 3 repeats | **1.0675**, 20/20 | [`matched-strong/`](matched-strong/) |
| `matched-v1` held-out 5 | **0.9881**, 5/5, delta **−0.0794** | [`matched-held-out/`](matched-held-out/) |
| Hand guard, 3 cells, 3 repeats | **0.9228**, 3/3 | [`guard/`](guard/) |
| Claims | goal 20/20, matched 20/20, guard 3/3, held-out 5/5 + 5/5: every candidate proof by `470MI check` **and** `provari check`, every reference proof by `provari check` with tablebases | each row's `claims.json` |

## Why option A failed and option B won

Option A wrapped `std::alloc::alloc_zeroed` in `Vec::from_raw_parts`. Rust's
`System` allocator only uses the lazy `calloc` path for alignments up to 16;
`Cluster` is `align(64)`, so it falls back to an aligned allocation followed
by a Rust-side `memset`. The gate read 2.68/1.87 ms and 571/401 minor faults
over `--memory 1`, over the 1.5 ms bar. The fix is option B, an explicit
anonymous `mmap` (`MAP_NORESERVE`), which returns zeroed pages on demand and
is page-aligned for `Cluster`; the huge-page advice still runs before the
first write. The eager `Vec` path remains for other hosts and a failed
mapping, so `TryReserveError` and the app's exit 3 are unchanged.

## Fixed cost

`base`'s 192 MB minus 1 MB cost is 4.83 ms on `4445` and 4.60 ms on `e026`
(1,321/1,584 minor faults). The mapped binary's is **−0.005 ms** and
**0.136 ms** (24.5/200 faults), both inside gate 6. The `--version` exec
floor is ~1.2 ms. The memo keeps its eager 1 MB path, so the measured
difference is the table, filter and proof shares alone.

## Wall A/B

Base against mapped, `goal-v1` strong 20, 5 interleaved repeats, defaults:
**0.9381**, 20/20 claimed, no unstable. The gain is concentrated in the short
cells: `e026` 0.6627, `ae87` 0.7189, `9a85` 0.8048, `1eb` 0.8312; long cells
sit near 1.0 (`b9a7` 1.0005, `c2bf` 0.9997, `dfc0` 0.9979, `889` 1.0078).
The tree did not move, so this is the fixed cost and not a search change.

## Booked rows

`goal-v1` strong 20 against `m1t`, 3 interleaved repeats, defaults:
**1.0477** over the 20 claimed cells (factors in cell-id order 1.1138 /
1.1068 / 0.9654 / 0.9792 / 0.8112 / 0.9037 / 0.9677 / 1.2382 / 0.8904 /
1.2392 / 0.7045 / 0.9898 / 1.0407 / 1.3059 / 1.2116 / 0.9587 / 1.1131 /
1.3098 / 1.4524 / 0.9646). Lengths against the same-session reference mates:
37/32, 28/23, 37/37, 23/23, 18/18, 13/15, 17/17, 29/25, 17/21, 31/24, 27/35,
11/11, 7/7, 31/31, 37/36, 13/13, 20/19, 24/24, 34/32, 7/7. `child_evals`
61.95M / 15.66M / 31.42M / 0.10M / 1.84M / 0.39M / 0.87M / 11.59M / 3.75M /
22.86M / 30.11M / 0.08M / 0.02M / 31.93M / 47.48M / 0.78M / 8.03M / 19.76M /
28.08M / 0.003M. Every claim 20/20 accepted by both checkers; every
reference proof by `provari check` with tablebases.

`matched-v1` strong: **1.0675**, 20/20, same lengths and counters. Held-out
after strong: goal **0.9681** (5/5), matched **0.9881** (5/5), both inside
the `+0.15` gate. Guard: **0.9228**, 3/3; counters and `.pvr` bytes equal to
base on all three cells (`1eb` 18 / 68,692 / 904,368; `core` 14 / 350,430 /
3,896,430; `db6a` 20 / 3,553,009 / 44,828,946).

## Host resolution

Two A/A passes on this host: **1.0042** (18/20, unstable `ae87`, `c580`) and
**0.9998** (19/20, unstable `c580`). The first is 0.0002 over the plan's
0.004 bar; the second is inside. The host's resolution is therefore about
0.4%, and the 6.2% A/B is far outside it, so the adoption reading does not
depend on the boundary.

## Files

| File | Purpose |
| --- | --- |
| `fixed_cost.py`, `fixed_cost.json` | base, option A and mapped, `--evals 1` at 192/1 MB |
| `identity.py`, `determinism.json`, `gate4.json` | three-repeat counters and bytes; 48-cell tree identity |
| `aa/`, `aa2/` | two base-against-base A/A rows |
| `wall-ab/` | base against mapped, `goal-v1` strong, 5 repeats |
| `goal-strong/`, `goal-held-out/` | the booked `goal-v1` rows against `m1t` |
| `matched-strong/`, `matched-held-out/` | the `matched-v1` rows |
| `guard/` | `--guide hand`, 3 cells |
| `env.json`, `build.json` | host, hashes, sets, builds, verdict |

## Reproduce

```
mkdir -p /tmp/470M1-plan20/{base,bin}
git archive HEAD | tar -x -C /tmp/470M1-plan20/base
cp -r data /tmp/470M1-plan20/base/
(cd /tmp/470M1-plan20/base && CARGO_TARGET_DIR=/tmp/470M1-plan20/build-base \
   cargo build --release --features bundled-data)
CARGO_TARGET_DIR=/tmp/470M1-plan20/build-proto2 \
  cargo build --release --features bundled-data
cp /tmp/470M1-plan20/build-base/release/470MI /tmp/470M1-plan20/bin/base
cp /tmp/470M1-plan20/build-proto2/release/470MI /tmp/470M1-plan20/bin/proto2
python3 docs/plans/guided/measurements/plan20/fixed_cost.py
python3 docs/plans/guided/measurements/plan20/identity.py
# rows: bench/run_bench.py as in plan19's README, --bin .../proto2
```

## Blind spots

- One VM host; the A/A is the only noise bound, and one pass sat on its bar.
- No hardware counters: the fixed-cost split uses `ru_minflt`/`ru_stime` and
  the `--evals 1` pair, not a profile of the mapping.
- `--evals 1` holds the tree at the root, so it measures allocation, not the
  search's fault pattern. The per-cell A/B shows the long cells gain least.
- The memo is still eager; it is 1 MB and outside the plan's three shares.
- No x86, non-`dotprod` aarch64, `best-v1` or multi-thread reading.
