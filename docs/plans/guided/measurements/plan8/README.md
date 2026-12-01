# `guided` plan8 evidence — `G12`, best provari and the multi-thread score

One host (`9e7adb19a83e`, container UTS name), one session 2026-12-01,
`P = nproc = 4`, `Nmax = 4`, cap 10 s, memory 192 MB per search, seed 0.
Reference provari `v0.5.0` (`b87d179`) sha256
`3cd1a4ec…7118842`; candidate `target/release/470MI` (default features,
`--guide hand`), sha256 `cf99c426…c81d`. Data: `network.nnue`
`3d76258c…5c40b1`, `model.json` `51be8f47…31882b`; tablebase manifest
`a0c7a69b…fdeefc37`. All in [`env.json`](env.json).

No candidate source changed: the only code change is `bench/run_bench.py`
(the per-set digest gate) and `bench/test_bench.py` (the threaded reference
command shape and the set gate).

| Directory | Reading |
| --- | --- |
| `grid-runs.json`, `grid.json` | the reference-only grid: 380 runs, 5 configurations, round-robin per cell over the `goal-v1` strong 20; 3 repeats at 1 thread, 5 above |
| `choice.json` | the pre-registered choice, written **2026-12-01T15:33:01Z**, before any candidate run: `m1t` (`model`, `N=1`, 3-4-5); `m2t` 9 unstable and `m4t` 5 unstable, both over the limit of 4; no single-thread swap (`m1` 1.0062 × `m1t`, not `<= 0.95`) |
| `select-best/` | `--mode select --column best-v1`: 193 eligible, **29 members** (27 at 1/1, two at 2/3), 24 strong, 5 held-out, sha256 `202b225d…861bd40` |
| `best-strong/` | multi-thread row: `best-v1` strong (24), reference `m1t`, candidate defaults, **5** interleaved repeats: **15/24**, geomean **2.2801**; 15/15 claims accepted by both checkers |
| `best-held-out/` | fixed held-out after strong: **4/5**, geomean **3.5932**, delta **+1.3131**, censored `c2bf494a61e0` (bound 2.2329) |
| `goal-refresh-strong/` | single-thread refresh: `goal-v1` strong (20), reference `m1t`, candidate defaults, 3 repeats: **15/20**, geomean **2.8373**; 15/15 claims accepted by both checkers |
| `hand-guard/` | `--guide hand` 3/3, geomean **0.9526**; mates 18/14/20 and `child_evals` 904,368 / 3,896,430 / 44,828,946 identical to the plan 4/6 tree; `.pvr` sha256 `32ffb30d…8684` / `71472321…54b3` / `50f062de…f5d0` |

The grid's summary (medians, spreads, mates and `nodes` per cell) is in
`grid.json`; the raw walls are in `grid-runs.json`. Ladder against the
chosen best, over cells both prove:

| Configuration | Proved | Unstable | Cells in the geomean | Geomean vs `m1t` |
| --- | ---: | ---: | ---: | ---: |
| `h1` (hand, 1, none) | 14/20 | 0 | 14 | 2.6751 |
| `m1` (model, 1, none) | 20/20 | 0 | 20 | 1.0062 |
| `m1t` (model, 1, 3-4-5) | 20/20 | 0 | 20 | 1.0000 |
| `m2t` (model, 2, 3-4-5) | 20/20 | **9** | out | 0.7114 on 11 stable common cells |
| `m4t` (model, 4, 3-4-5) | 20/20 | **5** | out | 0.4739 on 15 stable common cells |

Threads lowered the stable-cell walls, but the pre-registered instability
limit excluded both threaded configurations; the multi-thread score is
therefore measured against the single-thread reference.

Row commands:

```
python3 docs/plans/guided/measurements/plan8/grid.py
python3 bench/run_bench.py --mode select --column best-v1 \
  --set-out bench/sets/best-v1.json --guide model --threads 1 \
  --tablebases /tmp/470M1-oracle/tablebases/3-4-5 --out .../select-best
python3 bench/run_bench.py --mode row --set bench/sets/best-v1.json \
  --guide model --threads 1 --tablebases /tmp/470M1-oracle/tablebases/3-4-5 \
  --repeats 5 --candidate-guide hand --claim --out .../best-strong
python3 bench/run_bench.py ... --split held-out ... --out .../best-held-out
python3 bench/run_bench.py --mode row --set bench/sets/goal-v1.json \
  --guide model --threads 1 --tablebases /tmp/470M1-oracle/tablebases/3-4-5 \
  --repeats 3 --candidate-guide hand --claim --out .../goal-refresh-strong
```
