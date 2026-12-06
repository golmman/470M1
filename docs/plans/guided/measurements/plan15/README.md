# `guided` plan15 evidence — `G8`, the aarch64 guide kernels

One session, 2026-12-06, container `f2b6c2efbcae`, **aarch64** (Apple M1, 8
online cores, cgroup quota 4), `N = 1`, cap 10 s, 192 MB, seed 0, both sides
pinned to Firestorm CPU 4. Reference provari `v0.5.0` (`b87d179`), sha256
`19816d03…7504fec`. Baseline `git archive HEAD`, sha256 `adadb86c…97051b49`;
candidate with the NEON kernels, sha256 `7650e82b…ec6970aa`. Hashes, host,
pinning and the re-baseline note are in [`env.json`](env.json).

The plan's readback was **1.57x** on the aarch64 scoreboard. This session's
pre-NEON baseline row reads **1.3869** (18/20) against the same reference, so
the headline is re-baselined by host and reference build; the baseline row
reads **1.3869** (18/20) and the candidate row **1.0919** (19/20), and on the
18 common cells the candidate is **0.7816** of the baseline. The four-cell
wall against the baseline binary is **0.7344**.

## Result

| Item | Reading | File |
| --- | --- | --- |
| Census, `core` at 200k evals | guide 32.3% of `Ir`, dense stacks 21.9%; stop rule clears | [`census.json`](census.json) |
| Probe, baseline vs provari, four cells | geomean **1.4538** (1.6302 / 1.3497 / 1.3226 / 1.5350) | [`probe/`](probe/) |
| Gate 1, kernels bit-exact | `kernels_as_portable` green | `cargo test` |
| Gate 2, tree and values | 30 cases, 0 moved; 19/19 claims accepted | [`gate1.json`](gate1.json) |
| Four-cell wall, baseline vs candidate | geomean **0.7344** (0.7094 / 0.7301 / 0.7525 / 0.7465) | [`wall/`](wall/), [`wall.json`](wall.json) |
| Instructions / cycles / `Ir` per node | 0.8286 / 0.7689 / 0.8286, all four cells fall | [`instructions.json`](instructions.json) |
| `goal-v1` strong row | **1.0919**, 19/20 | [`goal-strong/`](goal-strong/) |
| Same-session pre-NEON baseline row | **1.3869**, 18/20 (diagnostic) | [`goal-baseline/`](goal-baseline/) |
| Held-out, after strong | **1.0064**, 5/5, delta −0.0855 | [`goal-held-out/`](goal-held-out/) |
| Guard, `--guide hand` | **0.9526**, 3/3 | [`guard/`](guard/) |
| Guard, candidate vs baseline | **0.9989**, counters identical | [`guard-baseline/`](guard-baseline/) |

The four-cell wall and the row use the `bundled-data` default; the
instructions check runs the same binary at a deterministic `--seconds 60
--evals 200000`. `perf stat` counts `instructions:u` and `cycles:u` on the
Apple PMU (Firestorm only); callgrind gives exact `Ir` as the cross-check.
The candidate row's candidate argv names no guide, seed, model or network;
the driver's `candidate hand` label is its `--candidate-defaults` display
quirk, as in plan14.

## Files

| File | Purpose |
| --- | --- |
| `cells-four.json`, `cells-five.json` | fixed wall and gate cells |
| `census.json`, `probe/` | guide share and the four-cell pre-NEON probe |
| `gate1.py`, `gate1.json` | kernel, tree, value, mate and proof-byte equality |
| `instructions.py`, `instructions.json` | perf instructions/cycles and callgrind `Ir`, three repeats |
| `wall/`, `wall.json` | bench driver row: baseline vs candidate, 3 interleaved repeats |
| `goal-strong/`, `goal-baseline/`, `goal-held-out/`, `guard/`, `guard-baseline/` | bench driver rows and claims; the baseline row is diagnostic |
| `env.json` | host, core, binaries, digests, commands |

## Reproduce

```
ORACLE_ROOT=/workspace/.oracle make oracle tablebases
git archive HEAD | tar -x -C /tmp/470M1-plan15/plain
cp data/{model.json,network.nnue} /tmp/470M1-plan15/plain/data/
(cd /tmp/470M1-plan15/plain && cargo build --release --features bundled-data)
# the working tree with the NEON kernels, same data, built the same way:
(cd /tmp/470M1-plan15/candidate && cargo build --release --features bundled-data)
python3 gate1.py
python3 instructions.py
taskset -c 4 python3 ../../../../../bench/run_bench.py --mode row --side cand \
  --baseline-bin /tmp/470M1-plan15/plain/target/release/470MI \
  --bin /tmp/470M1-plan15/candidate/target/release/470MI \
  --set cells-four.json --guide model --threads 1 --seconds 10 \
  --memory 192 --repeats 3 --candidate-defaults --candidate-bundled \
  --out wall
taskset -c 4 python3 ../../../../../bench/run_bench.py --mode row \
  --set ../../../../../bench/sets/goal-v1.json --guide model --threads 1 \
  --tablebases /tmp/470M1-oracle/tablebases/3-4-5 --repeats 3 \
  --bin /tmp/470M1-plan15/candidate/target/release/470MI \
  --candidate-defaults --candidate-bundled --claim --out goal-strong
# held-out: add --split held-out and out goal-held-out
# baseline (diagnostic): the same command with --bin .../plain and out goal-baseline
```

`/tmp/470M1-oracle` is a symlink to `/workspace/.oracle` so the pre-registered
set's tablebase path and the Makefile's oracle path both resolve.

## Blind spots

- Four cells for the wall, one aarch64 host; the full row is the 20-cell
  reading above.
- `perf` counts Firestorm only; Icestorm is not measured. Callgrind at 200k
  evals stops before a mate, so its guide share is a diagnostic.
- The NEON kernels cover the guide only; search, rules, numbers and table work
  are unchanged. The `dotprod` path is unmeasured on a non-`dotprod` aarch64;
  the portable fallback is the guard.
- The row's reference is this session's build and host; plan14's 1.5716 is not
  comparable across the two sessions. The same-session baseline row is the
  diagnostic that separates the reference re-read from the kernel effect.
- No x86 re-read; plan11's 1.0664 stays in the ledger.
