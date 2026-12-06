# `guided` plan16 evidence — `G8`, the 1 MB auto memo

One session, 2026-12-06, container `f2b6c2efbcae`, **aarch64** (Apple M1, 8
online cores, cgroup quota 4), `N = 1`, cap 10 s, 192 MB, seed 0, both sides
pinned to Firestorm CPU 4. Reference provari `v0.5.0` (`b87d179`), sha256
`19816d03…7504fec`. Baseline `git archive HEAD` (auto memo 32 MB), sha256
`7650e82b…ec6970aa`; candidate with the 1 MB auto memo, sha256
`df4b8e2b…ec42d58`. Hashes, host and commands are in [`env.json`](env.json).

## Result

| Item | Reading | File |
| --- | --- | --- |
| Memo A/B, four cells, `--memo 1` vs `--memo 32` | geomean **0.9643**, identical trees | [`memo_ab.json`](memo_ab.json) |
| Memo size sweep, 0/1/2/4/8/16/32 MB | 1 MB is **0.9982** of 0 MB; 32 MB is 1.0016 of 0 MB | [`memo_sweep.json`](memo_sweep.json) |
| Table sweep, forced 128/144/160/176 MB (diagnostic) | `1afa` model nodes 2.396M -> 1.884M at 144; hand `db6a` nodes move at 144+ | [`table_sweep.json`](table_sweep.json) |
| `perf record`, `core` and `dfc0`, memo 32 vs 1 | `step` 11.9% -> 10.3% (`core`), 13.2% -> 11.1% (`dfc0`) | [`perf_record.json`](perf_record.json) |
| Gate 2, memo 1 vs 32 | 10 cases, 0 moved | [`gate2.json`](gate2.json) |
| Gate 3, hand baseline vs candidate | 3 cases, 0 moved | [`gate3.json`](gate3.json) |
| Four-cell wall, baseline vs candidate | geomean **0.9825** (0.9767 / 0.9882 / 0.9842 / 0.9808), counters identical | [`wall/`](wall/), [`wall.json`](wall.json) |
| Instructions / cycles / `Ir` per node | 1.0083 / **0.9798** / 1.0002; cycles fall on all four | [`instructions.json`](instructions.json) |
| `goal-v1` strong row | **1.0698**, 19/20 | [`goal-strong/`](goal-strong/) |
| Held-out, after strong | **0.9872**, 5/5, delta −0.0826 | [`goal-held-out/`](goal-held-out/) |
| Guard, `--guide hand` | **0.9542**, 3/3 | [`guard/`](guard/) |
| Guard, candidate vs baseline | **1.0698**, counters identical; `core` 1.005 and `db6a` 1.000 | [`guard-baseline/`](guard-baseline/) |

The wall and the row use the `bundled-data` default; the candidate argv names
no guide, seed, model or network. The instructions pass runs `perf stat` over
the completing 10 s search (memo active, identical work); callgrind `Ir` uses
a deterministic `--seconds 10 --evals 200000` because a full callgrind pass is
too slow. The `guard-baseline` geomean is carried by `1eb80b92f92c`, a 0.12 s
search whose wall is bimodal at ≈0.115/0.14 s (CPU scheduling); `core` and
`db6a` are 1.005 and 1.000, and the counters are identical.

## Files

| File | Purpose |
| --- | --- |
| `cells-four.json`, `cells-five.json` | fixed wall and gate cells |
| `memo_census.py`, `memo_ab.json`, `memo_sweep.json` | memo A/B and size sweep |
| `table_sweep.py`, `table_sweep.json` | forced-table diagnostic (never booked) |
| `perf_record.py`, `perf_record.json` | sampled cycle profile, memo 32 vs 1 |
| `gates.py`, `gate2.json`, `gate3.json` | memo and hand tree identity |
| `instructions.py`, `instructions.json` | perf instructions/cycles and callgrind `Ir` |
| `wall/`, `wall.json` | bench driver row: baseline vs candidate, 3 interleaved repeats |
| `goal-strong/`, `goal-held-out/`, `guard/`, `guard-baseline/` | bench driver rows and claims |
| `env.json` | host, core, binaries, digests, commands |

## Reproduce

```
ORACLE_ROOT=/workspace/.oracle make oracle tablebases
mkdir -p /tmp/470M1-plan16/plain
git archive HEAD | tar -x -C /tmp/470M1-plan16/plain
cp data/{model.json,network.nnue} /tmp/470M1-plan16/plain/data/
(cd /tmp/470M1-plan16/plain && cargo build --release --features bundled-data)
# the working tree with the 1 MB auto memo, same data, built the same way:
(cd /tmp/470M1-plan16/candidate && cargo build --release --features bundled-data)
python3 memo_census.py
python3 table_sweep.py       # after building the three forced-table variants
python3 perf_record.py
python3 gates.py
python3 instructions.py
taskset -c 4 python3 ../../../../../bench/run_bench.py --mode row --side cand \
  --baseline-bin /tmp/470M1-plan16/plain/target/release/470MI \
  --bin /tmp/470M1-plan16/candidate/target/release/470MI \
  --set cells-four.json --guide model --threads 1 --seconds 10 \
  --memory 192 --repeats 3 --candidate-defaults --candidate-bundled \
  --out wall
taskset -c 4 python3 ../../../../../bench/run_bench.py --mode row \
  --set ../../../../../bench/sets/goal-v1.json --guide model --threads 1 \
  --tablebases /tmp/470M1-oracle/tablebases/3-4-5 --repeats 3 \
  --bin /tmp/470M1-plan16/candidate/target/release/470MI \
  --candidate-defaults --candidate-bundled --claim --out goal-strong
# held-out: add --split held-out and out goal-held-out
# guard: --guide hand --set bench/sets/guard.json, no --candidate-defaults
```

## Blind spots

- Four cells for the wall, one aarch64 host; the row is the 20-cell reading.
- `perf` counts Firestorm only. Callgrind stops at 200k evals, so its `Ir` is
  a short-workload cross-check; the cycles reading uses the completing search.
- The memo's sign may differ on x86 and on a non-`dotprod` aarch64; 1 MB is
  the portable compromise and `--memo` keeps its override.
- The table sweep is a forced-size diagnostic, not a product build. It shows
  a bigger table moves the hand tree on `db6a`, so it is reported, not
  adopted; the table lever needs its own plan and guard.
