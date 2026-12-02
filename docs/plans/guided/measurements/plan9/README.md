# `guided` plan9 evidence — `G11`, the learned guide as the default

One host (container UTS name `5c54c2eda3d3`), one session 2026-12-02,
`P = nproc = 4`, `N = 1`, cap 10 s, memory 192 MB per search, seed 0.
Reference provari `v0.5.0` (`b87d179`) sha256
`3cd1a4ec…7118842`; tablebase manifest `a0c7a69b…fdeefc37`. The candidate
is a `/tmp` copy of the release binary built with `--features bundled-data`,
sha256 `081adb77…c3a1`; the pre-change binary is the same build from HEAD
`19d1081`, sha256 `ea18febc…0882`. Data: `network.nnue`
`3d76258c…5c40b1`, `model.json` `51be8f47…31882b`. All in
[`env.json`](env.json).

| Directory / file | Reading |
| --- | --- |
| `fixtures/` | pre-change explicit hand and model runs on the three guard cells at `--evals 100000000`: counters, mates and `.pvr` bytes |
| `guard/` | `--guide hand` 3/3, geomean **0.9371**; mates 18/14/20, `child_evals` 904,368 / 3,896,430 / 44,828,946 and `.pvr` sha256 `32ffb30d…8684` / `71472321…54b3` / `50f062de…f5d0`, identical to plan 8's tree |
| `best-strong/` | multi-thread row: `best-v1` strong (24), reference `m1t`, candidate defaults (no guide flag), 5 interleaved repeats: **19/24**, geomean **1.5188**; 19/19 claims accepted by both checkers |
| `best-held-out/` | fixed held-out after strong: **4/5 claimed** (5/5 found), geomean **1.6853**, delta **+0.1665**; `285455b84001` unstable (reference spread 103.9%) |
| `goal-strong/` | single-thread row: `goal-v1` strong (20), reference `m1t`, candidate defaults, 3 repeats: **19/20**, geomean **1.5785**; 19/19 claims accepted |
| `goal-held-out/` | fixed held-out after strong: **5/5**, geomean **1.4948**, delta **−0.0837** |
| `determinism.json` | three 1-thread default repeats of `core`: identical `nodes` 304,690, `child_evals` 3,929,183, `expansions` 177,479, mate 15 |

Row commands (the make targets use the same argv):

```
python3 bench/run_bench.py --mode row --set bench/sets/best-v1.json \
  --guide model --threads 1 --tablebases /tmp/470M1-oracle/tablebases/3-4-5 \
  --repeats 5 --bin /tmp/470M1-plan9/470MI --candidate-defaults \
  --candidate-bundled --claim --out .../best-strong
python3 bench/run_bench.py ... --split held-out ... --out .../best-held-out
python3 bench/run_bench.py --mode row --set bench/sets/goal-v1.json \
  --guide model --threads 1 --tablebases /tmp/470M1-oracle/tablebases/3-4-5 \
  --repeats 3 --bin /tmp/470M1-plan9/470MI --candidate-defaults \
  --candidate-bundled --claim --out .../goal-strong
python3 bench/run_bench.py ... --split held-out ... --out .../goal-held-out
python3 bench/run_bench.py --mode row --set bench/sets/guard.json \
  --guide hand --threads 1 --candidate-guide hand --candidate-bundled \
  --bin /tmp/470M1-plan9/470MI --claim --out .../guard
```

`candidate_defaults: true` in each row's `env.json` means the argv carried no
`--guide`, `--seed`, `--model` or `--network`; the recorded
`candidate_guide` is the driver's unused option default. The binary embeds
the pinned data, so the default finds it. The guard row is the one exception:
it names `--guide hand` on purpose.

The reference missed `9c659792e468` on all five repeats of the multi-thread
row (reference coverage 23/24, no bound), so that cell carries no factor. No
set, digest, cap, memory, thread or tablebase setting changed; the hand
default's tree is pinned by the fixtures and the guard.
