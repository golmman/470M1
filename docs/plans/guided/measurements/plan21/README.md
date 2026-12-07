# `guided` plan21 evidence — `G13`, reusable measurement tools

One session, 2026-12-07, container `671199e55456`: a new container of the
same aarch64 Apple Virtualization VM type as plans 19 and 20 (same kernel,
4 KB pages, cgroup quota 4, no hardware `perf` events), every run pinned to
CPU 1, one process at a time, cap 10 s, 192 MB. No oracle. No score is read
here, so no re-baseline. Host and tools: [`env.json`](env.json).

**Verdict: every tool reproduces its reading on file; no product change.**
The binary is `scripts/build_bin.sh head HEAD`, sha256 `0a0969a7…d2318d`,
which is plan20's adopted binary.

## Result

| Tool | Reading | Bar (plan21 gate) | File |
| --- | --- | --- | --- |
| `build_bin.sh` | two builds under two `BINS`: identical, and equal to plan20's `0a0969a7`; 9 s / 21 s | byte-identical | [`build.json`](build.json) |
| `ab.py`, allocation | 192 MB minus 1 MB, `--evals 1`, 10 repeats: `e026` **0.362 ms**, 219 minor faults; `4445` **0.485 ms**, 3 faults | ≤ 1.5 ms, faults ≤ 250 | [`ab-alloc.json`](ab-alloc.json) |
| `ab.py`, A/A | plan19's seven short cells, 10 repeats: geomean **1.0038**, per cell 0.9964–1.0173, counters identical | diagnostic | [`aa-short.json`](aa-short.json) |
| `identity.py --expect` | `tree-v1.json`: **48/48** match, 0 mismatches, 0 censored | 48/48, 0 censored | [`identity-expect.json`](identity-expect.json) |
| `identity.py --repeat` | `core`, `18985`, model and hand: counters, proof bytes identical; logging and proofs do not move them | identical | [`identity-repeat-model.json`](identity-repeat-model.json), [`identity-repeat-hand.json`](identity-repeat-hand.json) |
| `census.py` on plan19's row | equals plan19's `census.json`, max difference **0.0**: 9 cells, log excess 0.742/0.412, removed 1.0654/1.0831/1.0437 | within 1e-9 | [`census-plan19.json`](census-plan19.json), [`census-plan19-compare.json`](census-plan19-compare.json) |
| `divergence.py` | root excess equals the mate difference (`61e7` 4, `889` 7); at the divergence the moves differ and ours lasts longer; every `line` call on both proofs succeeded | as stated | `divergence-*.json` |

## Plan 22's starting evidence (stored proofs, no new search)

**Census of plan20's booked `goal-v1` strong row** (1.0477, 20 claimed),
cells at factor ≥ 1.15 ([`census.json`](census.json)):

| Cell | Factor | Node ratio | Length/mate | Class |
| --- | ---: | ---: | --- | --- |
| `61e7a0c5244b` | 1.2382 | 1.1801 | 29/25 | longer |
| `889610a7f3d7` | 1.2392 | 1.1926 | 31/24 | longer |
| `b9a7ed7eb368` | 1.3059 | 1.2311 | 31/31 | wider |
| `c2bf494a61e0` | 1.2116 | 1.1402 | 37/36 | longer |
| `dd3f89766a40` | 1.3098 | 1.2534 | 24/24 | wider |
| `dfc0cc9f9cf8` | 1.4524 | 1.3086 | 34/32 | longer |

Log node excess: longer **0.742**, wider **0.434**. The row with a class's
excess removed: longer **1.0095**, wider **1.0252**, both **0.9879**. Every
first move agrees. The six cells keep plan19's node ratios; plan19's three
short wider cells (`1eb8`, `ae87`, `e026`) fell under 1.15 once plan20 took
the fixed cost out. The row fell from 1.1056 to 1.0477, so the same longer
excess now leaves it near 1.01 instead of 1.0654.

**Divergence on the four longer cells.** The path follows, at each shared
attacker move, the defence where our proof lasts longest relative to
provari's:

| Cell | Shared attacker moves | Ours / provari's move at the divergence | Lasts (attacker moves) | Excess root → divergence |
| --- | --- | --- | --- | --- |
| `61e7` | d6 e3 Bc4 c3 | Nf7 / Qh5+ | 13 / 8 | 4 → 5 |
| `889` | d6 Ne6 d7+ Bg5 Bf6 | e3 / c3 | 26 / 19 | 7 → 7 |
| `c2bf` | Ne6 e4 | Bb5 / c3 | 35 / 23 | 1 → 12 |
| `dfc0` | d6 d7+ Bh6 Qd4 | dxc8=Q / dxc8=B | 30 / 28 | 2 → 2 |

FENs and every step's defences: [`divergence-61e7.json`](divergence-61e7.json),
[`divergence-8896.json`](divergence-8896.json),
[`divergence-c2bf.json`](divergence-c2bf.json),
[`divergence-dfc0.json`](divergence-dfc0.json).

## Files

| File | Purpose |
| --- | --- |
| `env.json` | `PD19` host probe |
| `build.json` | the two `build_bin.sh` records and their comparison |
| `ab-alloc.json`, `aa-short.json` | the allocation pair and the short A/A |
| `identity-*.json` | golden check and repeat checks |
| `census-plan19*.json`, `census.json` | census reproduction and plan20's census |
| `divergence-*.json` | one path per longer cell |
| `commands.sh` | the exact commands behind every file |

## Reproduce

Run the commands in [`commands.sh`](commands.sh) from the repository root;
`BIN` is `$BINS/head/470MI` after `scripts/build_bin.sh head HEAD`.

## Blind spots

- One host, no hardware counters; the A/A is short-cell only and gates
  nothing.
- Census and divergence read one booked row; divergence follows one line by
  a greedy rule, not the whole tree, and may walk past an earlier
  disagreement on another line.
- The allocation pair holds the tree at the root (`--evals 1`); `e026`'s
  1 MB side had one slow outlier (spread 114%), and the medians absorb it.
