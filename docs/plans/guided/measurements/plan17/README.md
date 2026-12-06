# `guided` plan17 evidence — `G8`, the table size

One session, 2026-12-06, container `f2b6c2efbcae`, **aarch64** (Apple M1, 8
online cores, cgroup quota 4), `N = 1`, cap 10 s, 192 MB, seed 0, one process
pinned to Firestorm CPU 4. Reference provari `v0.5.0` (`b87d179`), sha256
`19816d03…7504fec`. Baseline `git archive HEAD` (plan16 product, 128 MB
table), sha256 `df4b8e2b…ec42d58`; candidate with the 128 -> 144 MB auto
split, sha256 `bda409f3…926b05e8`. Hashes, host and plan values are in
[`env.json`](env.json).

**Verdict: not adopted.** The split was implemented and measured; gate 6
fails (strong-20 candidate/baseline **1.0049**, not `<= 0.99`) and the guard
reads **1.0654**, over its 1.05. The working tree therefore shipped the table
size rule unchanged and only its tests: the budget-invariant cases and a
144 MB table-index test. No ledger row is booked.

## Result

| Item | Reading | File |
| --- | --- | --- |
| Table sweep, forced 128/144/160/176 MB, four model cells | 144 is **0.9264** of 128; `1afa` nodes 2.396M -> 1.884M | [`table_sweep.json`](table_sweep.json) |
| Table sweep, three hand cells | 144 is **1.0418**; `db6a` nodes 3.553M -> 3.670M | [`table_sweep.json`](table_sweep.json) |
| Four-cell wall, 3 interleaved repeats | geomean **0.9429** (0.9994 / 0.7897 / 1.0037 / 0.998) | [`wall/`](wall/), `wall/summary.json` |
| `goal-v1` strong 20, baseline vs candidate | **1.0049**, 16 stable claimed cells; coverage base 19/20, cand 20/20 | [`strong-baseline/`](strong-baseline/) |
| Same, cells of 0.3 s or more | **0.9697** on 12 cells; sub-0.2 s cells 1.16-1.30 | [`strong-baseline/`](strong-baseline/) |
| Hand guard, baseline vs candidate | **1.0654**; `1eb` 1.1605, `core` 1.0096, `db6a` 1.0321 | [`guard-ab/`](guard-ab/) |
| Budgets, 192/10, 192/30, 192/60, 128/10, 64/10, 16/1 | all allocated, all found | [`gate2.json`](gate2.json) |
| Three repeats, `core` and `18985`, logs and proofs on | counters identical | [`determinism.json`](determinism.json) |

## Mechanism

The table's node win is real where the search is long: `1afa` falls 21% in
nodes and wall, and the four-cell diagnostic reads 0.926. But the larger,
non-power-of-two table also adds a cost that short searches pay: the strong
set's sub-0.2 s cells read 1.16-1.30 against the baseline with identical
counters, and the 0.12 s guard cell `1eb` reads 1.1605. The strong-20
geomean is therefore neutral (1.0049) even though cells of 0.3 s or more
read 0.9697. The hand tree also moves on `db6a` (3.553M -> 3.670M nodes), as
plan16's diagnostic predicted, so the guard's identity clause cannot hold;
the owner's PD21 amendment allows a wall/claims guard, and that guard reads
1.0654 because of the same small-search cost.

## Files

| File | Purpose |
| --- | --- |
| `cells-four.json`, `cells-five.json` | fixed wall and gate cells (same as plan16) |
| `table_sweep.py`, `table_sweep.json` | forced-table diagnostic (never booked) |
| `wall/` | bench driver row: baseline vs candidate, four cells, 3 repeats |
| `strong-baseline/` | bench driver row: `goal-v1` strong 20, baseline vs candidate |
| `guard-ab/` | bench driver row: `--guide hand` guard cells, baseline vs candidate |
| `gate2.json` | budget plan and allocation probes |
| `determinism.json` | three-repeat counters |
| `env.json` | host, binaries, digests, plan values, command shape |

## Reproduce

```
ORACLE_ROOT=/workspace/.oracle make oracle tablebases
mkdir -p /tmp/470M1-plan17/{baseline,candidate}
git archive HEAD | tar -x -C /tmp/470M1-plan17/baseline
git archive HEAD | tar -x -C /tmp/470M1-plan17/candidate
cp -r data /tmp/470M1-plan17/baseline/ /tmp/470M1-plan17/candidate/
# apply the 16 MB split to candidate, then build both:
(cd /tmp/470M1-plan17/baseline && cargo build --release --features bundled-data)
(cd /tmp/470M1-plan17/candidate && cargo build --release --features bundled-data)
python3 table_sweep.py
taskset -c 4 python3 ../../../../../bench/run_bench.py --mode row --side cand \
  --baseline-bin /tmp/470M1-plan17/baseline/target/release/470MI \
  --bin /tmp/470M1-plan17/candidate/target/release/470MI \
  --set cells-four.json --guide model --threads 1 --seconds 10 --memory 192 \
  --repeats 3 --candidate-defaults --candidate-bundled --out wall
# strong: --set bench/sets/goal-v1.json, add --tablebases /tmp/470M1-oracle/tablebases/3-4-5
# guard: --set bench/sets/guard.json --guide hand --candidate-guide hand
```

## Blind spots

- One aarch64 host; the table's sign may differ on x86 and non-`dotprod`
  aarch64 (`PD19`).
- The four-cell diagnostic forces the split at 192 MB and runs with
  `--memo 0`; it sizes the lever, it is not the product path. The strong A/B
  is the product build.
- The short-cell cost is measured, not profiled: its cause (allocation,
  first-touch pages, or the non-power-of-two index) is a hypothesis for a
  later plan.
- No `goal-v1` row against provari was booked after gate 6 failed, so the
  report states the A/B mechanism, not a headline reading.