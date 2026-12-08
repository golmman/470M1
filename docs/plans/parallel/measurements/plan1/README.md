# `parallel` plan1 evidence — threads behind `--threads N`

One session, 2026-12-08 (UTC), container `60c38d6404a7`: aarch64 Apple VM
(SME2), 6 CPUs visible, cgroup quota 4 (`P = 4`), 15.9 GB, 4 KB pages, no
PMU (`instructions:u` unsupported). Cap 10 s, 192 MB, seed 0. One-thread
readings run the driver and both sides under `taskset -c 1`; threaded
readings under `taskset -c 0-3`. Host probe in [`env.json`](env.json).

Binaries (`scripts/build_bin.sh`, `bundled-data`; [`builds/`](builds/)):
`pre` = `86c003a` (before this plan), sha256 `0a0969a7…d2318d`, the same
digest as guided plan 20's adopted binary; `final` = this plan's worktree,
sha256 `8b3e6158…aeca28`.

## Result

| Reading | Value | File |
| --- | --- | --- |
| 1. Single-thread line, `goal-v1` strong 20 vs `m1t`, `pre`, 3 repeats | **1.0407**, 20/20, claims 20/20 both checkers | [`goal-strong/`](goal-strong/) |
| 1. Multi-thread line, `best-v1` strong 24 vs `m1t`, `pre`, 5 repeats | **1.0124** over 21 cells; `3004`, `9c65`, `ca6a` censored (ours) | [`best-strong/`](best-strong/) |
| 2. Tree, `final` | `tree-v1` **48/48**; `--repeat` on the 3 guard cells identical counters and bytes; guard `.pvr` `cmp`-equal to `pre` | [`identity/`](identity/) |
| 2. A/A `pre` vs `pre`, `goal-v1` strong, 5 repeats | **1.0006** (19/20, `e026` unstable) | [`aa/`](aa/) |
| 2. A/B `pre` vs `final`, same | **1.0007**, 20/20, no unstable, claims 20/20 | [`wall-ab/`](wall-ab/) |
| 3. Stop rule, `deep-win`, 9 repeats, `final` 2 vs 1 thread | **0.572** (1.018 s -> 0.582 s) | [`stop-rule.json`](stop-rule.json) |
| 4. Scaling, `goal-v1` strong, 5 repeats, 2 and 4 vs 1 thread | **0.612** and **0.379**; 100/100 runs found | [`scaling.json`](scaling.json) |
| 4. A/A at 4 threads | **1.0077**; 10 of 20 cells spread >= 20% on one side | [`aa-t4.json`](aa-t4.json) |
| 5. Stress, `goal-v1` 25 cells x 3 at 4 threads, every `.pvr` | **75/75** found, **75/75** accepted by both checkers, 0 vetoes, 0 panics, max wall 5.20 s | [`stress.json`](stress.json), [`stress.py`](stress.py) |
| 6. Opt-in, `best-v1` strong vs `m1t`, `--threads 4`, 5 repeats | **0.3859** over 21 cells; claims 21/21 both checkers | [`optin-best-strong/`](optin-best-strong/) |
| 6. Opt-in held-out 5, after strong | **0.4323**, 5/5, delta **+0.046** | [`optin-best-held-out/`](optin-best-held-out/) |
| 6. Equal threads, `m4t` vs `--threads 4`, `ab.py`, 5 repeats | **0.921** over 18 cells stable and 5/5 on both sides; 0.997 over all 24 | [`equal-threads.json`](equal-threads.json) |
| Diagnostics: guard A/B after each stage | Stage A 0.992; Stage B 1.0091, then 0.9985 after the fix | [`diag/`](diag/) |

## Scaling by length band (reading 4, median walls at one thread)

| Band | Cells | 2 threads | 4 threads | provari `m4t`/`m1t` (plan 8) |
| --- | ---: | ---: | ---: | ---: |
| < 0.05 s | 4 | 0.864 | 0.827 | 0.89 |
| 0.05–0.5 s | 5 | 0.639 | 0.402 | — |
| >= 0.5 s | 11 | 0.530 | 0.277 | 0.348 |
| all | 20 | **0.612** | **0.379** | 0.447 |

## Notes

- **Censoring in reading 6.** `18985` is censored on our side: one of five
  4-thread runs found no win in 10 s (the others 0.59–3.27 s; one thread
  takes 2.09 s). `3004` and `9c65` are censored on the
  reference side: `m1t` missed the cap on 1 and 3 of 5 runs, while 4 threads
  proved them in 2.6–3.5 s every time. `ca6a`, censored at one thread, is
  proved at 4.
- **The `18985` tail.** Over all 28 four-thread runs of `18985` (readings
  4–6, the 4-thread A/A and the equal-threads line), 17 took 0.47–0.65 s, 7
  took 2.6–5.2 s and 4 found no win in 10 s; provari `m4t` is unstable there
  too (spread 3.51). No other cell missed the cap at 4 threads.
- **Equal threads.** `run_bench.py` refuses a reference `--threads 4`
  against `best-v1` (its set was selected at one thread), so this line is an
  `ab.py` diagnostic with provari as one side; it has no claims of its own
  (readings 5 and 6 claim our 4-thread proofs). provari's six unstable cells
  are `18985`, `1afa`, `4445`, `8ac9`, `acb4`, `dfc0`.
- **Blind spots.** No PMU, so no `instructions:u`; threaded counters vary by
  design and are not compared; reading 6's reference runs single-threaded
  inside the 4-CPU pin; one host and one session.
