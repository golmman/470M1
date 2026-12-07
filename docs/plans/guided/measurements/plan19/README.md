# `guided` plan19 evidence — `G8`, the macOS-VM re-baseline, the stall test, the census

One session, 2026-12-07, container `c4e248ae7528`, **aarch64** Apple
Virtualization VM on a macOS host (Apple CPU, `asimddp`/`i8mm`/`bf16`/`sme2`,
6 online cores, cgroup quota 4, **4 KB pages**, THP `madvise`, 2 MB huge
pages), `N = 1`, cap 10 s, 192 MB, seed 0, one process pinned to CPU 1.
Reference provari `v0.5.0` (`b87d179`), sha256 `3cd1a4ec…7118842`. Base
binary `git archive HEAD` (dd9d602) with `bundled-data`, sha256
`23645d63…bd0ff7`; `c144` adds plan18's 16 MB split (144/47/1), sha256
`e0b23683…e5f6e`, diagnostic only. Host, hashes, sets and plan values are in
[`env.json`](env.json); builds in [`build.json`](build.json).

**Verdict: re-baselined, no product change.** The single-thread line on this
host reads **1.1056** (20/20), the matched line **1.1077** (20/20), the guard
**0.9326**, held-out **1.0235**. The A/A reads **0.9996** with no unstable
cell, so this host resolves a 1% lever. No stall: `c144` never pays the M1
short-search stall. The census puts more log node excess in *longer* proofs
than in *wider* trees; the next lever named is the table/proof allocation's
fixed cost.

## Result

| Item | Reading | File |
| --- | --- | --- |
| A/A, base vs base, `goal-v1` strong, 5 repeats | **0.9996**, 20 claimed, 0 unstable | [`aa/`](aa/) |
| `goal-v1` strong 20 vs `m1t`, 3 repeats, defaults | **1.1056**, 20/20, no unstable, no censored | [`goal-strong/`](goal-strong/) |
| `goal-v1` held-out 5, after strong | **1.0235**, 5/5, delta **−0.0821** vs strong | [`goal-held-out/`](goal-held-out/) |
| `matched-v1` strong 20, 3 repeats, defaults | **1.1077**, 20/20 | [`matched-strong/`](matched-strong/) |
| `matched-v1` held-out 5, after strong | **1.0171**, 5/5, delta **−0.0906** | [`matched-held-out/`](matched-held-out/) |
| Hand guard, 3 cells, 3 repeats | **0.9326**, 3/3 | [`guard/`](guard/) |
| Claims | goal 20/20, matched 20/20, guard 3/3, held-out 5/5 + 5/5: every candidate proof by `470MI check` **and** `provari check`, every reference proof by `provari check` with tablebases | each row's `claims.json` |
| Determinism | model `core`/`18985`, hand `core`: 3 repeats identical counters and `.pvr` bytes; logging and proofs do not move them; **equal to plan 16's** counters | [`determinism.json`](determinism.json) |
| Gate 4, tree identity | all 47 searches plan 16 also completed have its `nodes`/`child_evals`/`mate`; the 48th, `1051`, was censored there and is now proved (mate 37) | [`gate4.json`](gate4.json) |
| Stall, 10 interleaved repeats, 7 short cells | **no stall**: no cell has 2 of 10 `c144` runs 20 ms over base's max; `4445` median ratio **1.0145** | [`stall.json`](stall.json) |
| Fixed cost, `--evals 1` pair | the 192 MB allocation costs **4.5–5.4 ms** and ~1,000–1,800 minor faults over `--memory 1`; exec floor ~1 ms | [`fixed_cost.json`](fixed_cost.json) |
| Node census | 9 cells at factor `>= 1.15`: *longer* log node excess **0.742**, *wider* **0.412**; no cell has a different first move | [`census.json`](census.json) |
| Sizing arithmetic | longer excess removed **1.0654**, wider **1.0831**, both **1.0437**; a 4.9 ms fixed cut **1.0302** | [`sizing.json`](sizing.json) |

## Stall test

`base` (128 MB table) against `c144` (144 MB), interleaved, 10 repeats, on
the 7 strong cells under 0.2 s. Per run: wall, the binary's `ms`,
`ru_minflt`, `ru_utime`, `ru_stime`. `c144`/`base` median ratios:
`4445` **1.0145**, `461` 1.0108, `ae87` 0.9825, `1eb` 1.0209, `9a85`
1.0246, `c580` 0.9987, `e026` 0.9791. No cell has two runs 20 ms over base's
maximum, and `4445` is far from 1.10, so the M1 stall does not reproduce on
this 4 KB-page kernel.

`base`'s system-time share of wall is 19.2% / 8.0% / 56.0% / 36.0% / 42.7% /
10.7% / 65.8% on `4445`/`461`/`ae87`/`1eb`/`9a85`/`c580`/`e026`; six of the
seven are at or above 10%, so table set-up is a lever. The `--evals 1` pair
holds the tree at the root and changes only the memory plan: the product
split costs 5.35 ms on `4445` and 4.55 ms on `e026` over `--memory 1`
(~1,800 and ~1,000 minor faults), and the `--version` exec floor is ~1 ms (0.8 ms of it system).
That fixed cost is the 128 MB table and 63 MB proof shares being written
before the search starts; a lazy (zero-on-demand) allocation would not pay
it where the search writes few pages.

## Census

Cells with factor `>= 1.15` in the booked row, in cell-id order, `nodes`
ours/provari's, length/mate, first attacker move ours/provari's:

| Cell | Factor | Node ratio | Length/mate | First move | Class |
| --- | ---: | ---: | --- | --- | --- |
| `1eb80b92f92c` | 1.1673 | 0.9782 | 23/23 | d5 / d5 | wider |
| `61e7a0c5244b` | 1.2317 | 1.1801 | 29/25 | d6 / d6 | longer |
| `889610a7f3d7` | 1.2435 | 1.1926 | 31/24 | d6 / d6 | longer |
| `ae8763570b09` | 1.2984 | 1.0000 | 7/7 | Ne6 / Ne6 | wider |
| `b9a7ed7eb368` | 1.3163 | 1.2311 | 31/31 | d6 / d6 | wider |
| `c2bf494a61e0` | 1.2138 | 1.1402 | 37/36 | Ne6 / Ne6 | longer |
| `dd3f89766a40` | 1.2891 | 1.2534 | 24/24 | d6 / d6 | wider |
| `dfc0cc9f9cf8` | 1.4685 | 1.3086 | 34/32 | d6 / d6 | longer |
| `e026f93c8241` | 1.4196 | 1.0000 | 7/7 | Qh5+ / Qh5+ | wider |

Nodes per proof move (ours/provari's): 375/383, 31,263/30,730, 62,254/67,427,
139/139, 86,462/70,231, 93,718/84,479, 67,257/53,661, 54,124/43,946, 23/23.
Three of the nine (1eb, ae87, e026) have a node ratio at or below 1.0, so
their factor is per-node or fixed cost, not tree width; the wider class's
excess comes from `b9a7` and `dd3f`. Every first move agrees, so no cell
carries the *other line* tag.

## Files

| File | Purpose |
| --- | --- |
| `aa/` | driver row: base vs base, `goal-v1` strong, 5 repeats |
| `goal-strong/`, `goal-held-out/` | the booked `goal-v1` rows against `m1t` |
| `matched-strong/`, `matched-held-out/` | the `matched-v1` rows |
| `guard/` | `--guide hand`, 3 cells |
| `determinism.py`, `determinism.json` | three-repeat counters and proof bytes, against plan 16 |
| `gate4.py`, `gate4.json` | plan 16 tree identity, cell for cell |
| `stall.py`, `stall.json` | base vs c144, 10 repeats, instruments |
| `fixed_cost.py`, `fixed_cost.json` | exec floor and the allocation's fixed cost |
| `census.py`, `census.json` | the 9 heavy cells and the class arithmetic |
| `sizing.py`, `sizing.json` | the what-ifs quoted in the report |
| `c144.diff` | the diagnostic split, never shipped |
| `env.json`, `build.json` | host, hashes, sets, builds, verdict |

## Reproduce

```
ORACLE_ROOT=/workspace/.oracle make oracle tablebases
ln -sfn /workspace/.oracle /tmp/470M1-oracle
mkdir -p /tmp/470M1-plan19/{base,c144,bin}
git archive HEAD | tar -x -C /tmp/470M1-plan19/base
git archive HEAD | tar -x -C /tmp/470M1-plan19/c144
cp -r data /tmp/470M1-plan19/base/ /tmp/470M1-plan19/c144/
# apply c144.diff to c144, then:
(cd /tmp/470M1-plan19/base && CARGO_TARGET_DIR=/workspace/build-plan19/base \
   cargo build --release --features bundled-data)
(cd /tmp/470M1-plan19/c144 && CARGO_TARGET_DIR=/workspace/build-plan19/c144 \
   cargo build --release --features bundled-data)
cp /workspace/build-plan19/{base,c144}/release/470MI /tmp/470M1-plan19/bin/
# every driver row runs under `taskset -c 1`; see this directory's scripts
taskset -c 1 python3 bench/run_bench.py --mode row --side cand \
  --baseline-bin /tmp/470M1-plan19/bin/base --bin /tmp/470M1-plan19/bin/base \
  --set bench/sets/goal-v1.json --guide model --threads 1 --seconds 10 \
  --memory 192 --tablebases /tmp/470M1-oracle/tablebases/3-4-5 --repeats 5 \
  --candidate-defaults --candidate-bundled \
  --out docs/plans/guided/measurements/plan19/aa
# the booked rows are the same with --claim and --repeats 3 (guard: --guide hand)
```

## Blind spots

- One host, and a VM: the guest cannot see or choose fast against slow cores,
  and the A/A is the only evidence that it is quiet enough (it is, at 0.9996).
- No hardware counters; the fixed-cost split uses `ru_minflt`/`ru_stime` and
  the `--evals 1` pair, not a profile of the allocation itself.
- A no-stall reading cannot confirm the 16 KB-kernel hypothesis: no 16 KB
  host is present. The census reads outcomes (length, nodes, first move), not
  the search's internals.
