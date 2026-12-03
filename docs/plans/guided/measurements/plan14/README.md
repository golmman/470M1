# `guided` plan14 evidence — `G8`, the L1 memo

One session, 2026-12-03, container `1076a72d1e3d`, **aarch64** (Apple
virtual CPU, 6 online cores, cgroup quota 4), `N = 1`, cap 10 s, 192 MB,
seed 0. Reference provari `v0.5.0` (`b87d179`), sha256 `3cd1a4ec…7118842`.
Baseline `git archive HEAD`, sha256 `a6a6c6e2…5fd3a1`; candidate with the
memo, sha256 `8fc783a2…0ad823c5`. Hashes, host and the re-baseline note are in
[`env.json`](env.json). The probe host in `plan14.md` was x86_64; this
container is aarch64, so the headline is read against plan 9's aarch64
**1.5785**, not plan 11's x86 1.0664.

## Result

| Item | Reading | File |
| --- | --- | --- |
| Auto split at 10 / 30 / 60 s / unbounded (table/proofs/memo MB) | 128/32/32, 128/48/16, 102/90/0, 128/32/32 | [`sizing.json`](sizing.json) |
| Effective expansions per distinct position at 10 s | 1.301 / 1.342 / 1.352 / 1.503 | [`hits.json`](hits.json) |
| Gate 1, tree/values/proofs | 28 cases, 0 moved | [`gate1.json`](gate1.json) |
| Four-cell wall, memo off vs auto | geomean **0.9779** (1.0448 / 0.9565 / 0.9696 / 0.9439) | [`memo-wall/`](memo-wall/), [`wall.json`](wall.json) |
| Callgrind `Ir` per node, `--memo 0` vs 32 | 0.9662 / 0.9581 / 0.9640 / 0.9552, geomean 0.9609 | [`instructions.json`](instructions.json) |
| `goal-v1` strong row | **1.5716**, 19/20 | [`goal-strong/`](goal-strong/) |
| Same-session pre-memo baseline, `goal-v1` strong | **1.5812**, 19/20 | [`goal-baseline/`](goal-baseline/) |
| Held-out, after strong | **1.4494**, 5/5, delta −0.1222 | [`goal-held-out/`](goal-held-out/) |
| Guard, `--guide hand` | **0.9381**, 3/3 | [`guard/`](guard/) |

The four-cell wall and the row use the automatic memo (32 MB at 10 s); the
instructions check uses explicit `--memo 0` and `--memo 32` so the same
binary measures only the memo. `perf stat -e instructions:u` reports "No
supported events found" on this container, so `instructions.py` runs
callgrind. Gate 1's 200k-eval cap stops before a mate on these cells; the
same script's 100M-eval pass carries mate and `.pvr` sha256.

## Files

| File | Purpose |
| --- | --- |
| `cells-four.json`, `cells-five.json` | fixed wall and gate cells |
| `sizing.py`, `sizing.json`, `hits.json` | split arithmetic and the 10 s census |
| `gate1.py`, `gate1.json` | tree, value, mate and proof-byte equality |
| `instructions.py`, `instructions.json` | callgrind `Ir`, three repeats per cell and memo |
| `memo-wall/` | bench driver row: baseline vs auto, 3 interleaved repeats |
| `wall.json` | the same readings as wall and time per node |
| `goal-strong/`, `goal-baseline/`, `goal-held-out/`, `guard/` | bench driver rows and claims; the baseline row is diagnostic |
| `env.json` | host, binaries, digests, commands |

## Reproduce

```
make oracle tablebases
git archive HEAD | tar -x -C /tmp/470M1-plan14/plain
cp data/{model.json,network.nnue} /tmp/470M1-plan14/plain/data/
(cd /tmp/470M1-plan14/plain && cargo build --release --features bundled-data)
# the working tree with the memo, same data, built the same way:
(cd /tmp/470M1-plan14/candidate && cargo build --release --features bundled-data)
python3 sizing.py
python3 gate1.py
python3 instructions.py
python3 ../../../../../bench/run_bench.py --mode row --side cand \
  --baseline-bin /tmp/470M1-plan14/plain/target/release/470MI \
  --bin /tmp/470M1-plan14/candidate/target/release/470MI \
  --set cells-four.json --guide model --threads 1 --seconds 10 \
  --memory 192 --repeats 3 --candidate-defaults --candidate-bundled \
  --out memo-wall
python3 ../../../../../bench/run_bench.py --mode row \
  --set ../../../../../bench/sets/goal-v1.json --guide model --threads 1 \
  --tablebases /tmp/470M1-oracle/tablebases/3-4-5 --repeats 3 \
  --bin /tmp/470M1-plan14/candidate/target/release/470MI \
  --candidate-defaults --candidate-bundled --claim --out goal-strong
# held-out: add --split held-out and out goal-held-out
# baseline (diagnostic): the same command with --bin .../plain and out goal-baseline
```

## Blind spots

- The census is the memo's effective hit ratio, not a separate distinct-set
  census; eviction would make it a lower bound.
- Four cells, one aarch64 host; the x86 path with the memo is unmeasured.
- The 30 s and 60 s plans are arithmetic plus the split unit test.
- `perf` hardware events are unavailable here; callgrind is exact
  instructions, not wall.
