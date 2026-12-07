# `guided` plan18 evidence — `G8`, the 144 MB table retry

One session, 2026-12-06, container `f2b6c2efbcae`, **aarch64** (Apple M1, 8
online cores, cgroup quota 4), `N = 1`, cap 10 s, 192 MB, seed 0, one process
pinned to Firestorm CPU 4. Reference provari `v0.5.0` (`b87d179`), sha256
`19816d03…7504fec`. Baseline `git archive HEAD` (plan16/17 product, 128 MB
table), sha256 `df4b8e2b…ec42d58`; candidate with the 128 -> 144 MB auto
split, sha256 `7e69306e…095aae`. Hashes, host and plan values are in
[`env.json`](env.json).

**Verdict: not adopted.** Gate 6 fails by 0.0001: the `goal-v1` strong 20
read **0.9901** (wall, 5 interleaved repeats) against the pre-registered
`<= 0.99`. Coverage did not fall (candidate 20/20, baseline 19/20), all 14
claims passed both checkers, held-out read **0.9981** and the hand guard
**1.0178**, so only the keep rule stops the adoption. The working tree was
reverted to the 128 MB split; no ledger row is booked.

## Result

| Item | Reading | File |
| --- | --- | --- |
| `goal-v1` strong 20, baseline vs candidate, wall | **0.9901**, 14 claimed, 5 unstable, 1 censored | [`strong/`](strong/) |
| Same rows, the binary's internal `ms` | **0.9855** (diagnostic; the ledger metric is wall) | [`strong/results.json`](strong/results.json) |
| Same rows, without the 0.09 s `4445` cell | 0.9716 (diagnostic only; the rule keeps every cell) | [`strong/summary.json`](strong/summary.json) |
| Coverage (cells found) | candidate **20/20**, baseline 19/20 (`1051` missed) | [`strong/summary.json`](strong/summary.json) |
| Claims | 14/14 accepted by `470MI check` and `provari check` | [`strong/claims.json`](strong/claims.json) |
| `goal-v1` held-out 5, 5 repeats | **0.9981**, 3 claimed, 2 unstable, found 5/5, delta +0.0080 vs strong | [`held-out/`](held-out/) |
| Held-out claims | 3/3 accepted by both checkers | [`held-out/claims.json`](held-out/claims.json) |
| Hand guard, 5 repeats | **1.0178**, 2 claimed, 1 unstable, found 3/3, claims 2/2 | [`guard/`](guard/) |
| Budgets, 192/10, 192/30, 192/60, 128/10, 64/10, 16/1 | all allocated and found, memo 1 MB | [`gate2.json`](gate2.json) |
| Determinism, model `core`/`18985` and hand `core`/`1eb`/`db6a` | counters and `.pvr` bytes identical; logging and proofs do not move them | [`determinism.json`](determinism.json) |

## Mechanism

The tree win is real where the search is long: `1afa` falls **5.457 -> 4.347 s**
(0.7967) with 2.396M -> 1.884M nodes, `889` 0.9177, `dfc0` 0.9494, `c2bf`
0.9759. The short cells pay a fixed cost instead: `4445` reads base
`[0.0908 … 0.0916]` against candidate `[0.1537, 0.1127, 0.1123, 0.1151,
0.1527]` s, factor **1.2662**, with identical counters and an internal `ms`
of 78 against 92 (two runs at 134/135 ms). The same occasional 40-55 ms
stall appears on `461` (one 0.2318 s run) and `ae` (one 0.0887 s run); it is
not steady-state work, since the counters are equal. That cell alone is the
whole gate margin: the other 13 claimed cells read 0.9716.

**The plan17a anchor was the internal `ms`, not wall.** `ab_rerun.py` folds
the binary's `ms` field; the row-grade driver folds process wall. This
session's internal-`ms` ratio is 0.9855 against plan17a's 0.9776, and the
wall ratio is 0.9901 against plan17's 1.0049. The lever is positive, but not
by the pre-registered 1% on the metric the ledger uses.

The held-out cells are all near 1.0 (0.9978-0.9984), so the gain is narrow:
the 144 MB table helps long searches and is neutral elsewhere. The hand
guard stays inside `PD21`'s 1.05 (`db6a` 1.0345, `core` 1.0014; `1eb`
unstable), as report17a predicted.

## Files

| File | Purpose |
| --- | --- |
| `gate2.py`, `gate2.json` | budget/allocation probe on `core` |
| `determinism.py`, `determinism.json` | three-repeat counters and proof bytes |
| `strong/` | driver row: `goal-v1` strong 20, baseline vs candidate, 5 repeats, claims |
| `held-out/` | driver row: the fixed held-out 5, after strong, 5 repeats, claims |
| `guard/` | driver row: `--guide hand`, baseline vs candidate, 5 repeats, claims |
| `env.json` | host, binaries, digests, plan values, runs, verdict |

There is no `row/`: gate 6 failed, so no `goal-v1` row against provari was
booked and the headline did not move.

The driver's per-row README prints "candidate `hand`" from its
`--candidate-guide` default; `--candidate-defaults` means the candidate ran
its built-in model default, so both sides of the strong and held-out A/B are
the learned guide.

## Reproduce

```
ORACLE_ROOT=/workspace/.oracle make oracle tablebases
mkdir -p /tmp/470M1-plan18/{baseline,candidate}
git archive HEAD | tar -x -C /tmp/470M1-plan18/baseline
git archive HEAD | tar -x -C /tmp/470M1-plan18/candidate
cp -r data /tmp/470M1-plan18/baseline/ /tmp/470M1-plan18/candidate/
# apply the 16 MB split to candidate/memory.rs, then build both:
(cd /tmp/470M1-plan18/baseline && cargo build --release --features bundled-data)
(cd /tmp/470M1-plan18/candidate && cargo build --release --features bundled-data)
taskset -c 4 python3 gate2.py
taskset -c 4 python3 determinism.py
B=/tmp/470M1-plan18/baseline/target/release/470MI
C=/tmp/470M1-plan18/candidate/target/release/470MI
taskset -c 4 python3 ../../../../../bench/run_bench.py --mode row --side cand \
  --baseline-bin $B --bin $C --set bench/sets/goal-v1.json --guide model \
  --threads 1 --seconds 10 --memory 192 --tablebases /tmp/470M1-oracle/tablebases/3-4-5 \
  --repeats 5 --candidate-defaults --candidate-bundled --claim --out strong
# held-out: the same with --split held-out --out held-out
# guard: --set bench/sets/guard.json --guide hand --candidate-guide hand --out guard
```

## Blind spots

- One aarch64 host; five repeats, and the sub-0.2 s cells remain noisy. The
  `4445` candidate walls are bimodal, so its median is the instrument's edge.
- The gate is the driver's wall; the plan17a anchor was the binary's `ms`.
  The two differ by ~0.5% here, which is the whole margin.
- The short-search stall is measured, not profiled: its cause (huge pages,
  first touch, or the non-power-of-two index) is left to a next plan.
- The held-out and guard rows were run as diagnostics after gate 6 failed;
  they are not adoption gates and book nothing.
