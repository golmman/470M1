# `parallel` plan3 evidence — the 8-core host

One session, 2026-12-08 (UTC), 17:00–17:34: aarch64 Apple VM, 8 CPUs
online, cgroup quota 8, `available_parallelism` 8 (4 under `taskset -c 0-3`,
1 under `taskset -c 1`), 15 GB, 4 KB pages, no PMU. Cap 10 s, 192 MB, seed 0,
one process at a time. Every command is in [`readings.sh`](readings.sh)
(`env r1 r2 r3 r4 r5 r6`); host probe in [`env.json`](env.json). The oracle
and the 3-4-5 tablebases (445 MB, manifest verified) live on disk under
`/var/tmp/470M1-oracle`, linked from `/tmp/470M1-oracle`; `/tmp` is a
RAM-backed tmpfs. `make test-full` green (45 s) before the readings.

Binary: `final` = `scripts/build_bin.sh final HEAD` at `c344687` (plan 2's
tree plus docs), sha256 `64012768…7c5189`, **the same digest as plan 2's
`final`** ([`builds/final.json`](builds/final.json)). Single-thread rows run
the driver and both sides under `taskset -c 1` with `--candidate-threads 1`;
default rows run unpinned (8 threads). The plan-session probe is in
[`probe/`](probe/README.md).

## Result

| Reading | Value | File |
| --- | --- | --- |
| 1. Tree | `tree-v1` **48/48**; `--repeat` on the 3 guard cells identical counters and bytes; `.pvr` sha256 and counters equal to plan 2's | [`identity/`](identity/) |
| 2. Single-thread, `goal-v1` strong vs `m1t`, 3 repeats | **1.0828**, 20/20, claims 20/20 both checkers; every cell's lengths and counters equal plan 2's on both sides | [`goal-strong/`](goal-strong/) |
| 2. `goal-v1` held-out 5 | **0.9912**, 5/5 | [`goal-held-out/`](goal-held-out/) |
| 2. Guard, hand, 3 cells | **0.9427**, 3/3 | [`guard/`](guard/) |
| 3. Multi-thread, `best-v1` strong vs `m1t`, defaults (8 threads), 5 repeats | **0.2447** over 23 cells; both sides proved 24/24 in 5 of 5 runs; `e026` unstable on the reference (spread 24%, an 11 ms cell); claims 23/23 both checkers | [`best-strong/`](best-strong/) |
| 3. `best-v1` held-out 5 | **0.2981**, 5/5, delta **+0.0534** | [`best-held-out/`](best-held-out/) |
| 4. Scaling, `ab.py`, `best-v1` strong, 5 repeats, CPUs 0-7 | against `d8` (`--threads 8`, the default here): `t4` **1.4552**, `t8m` (`--threads 8 --memory 336`, 128 MB table) **1.0001** | [`scaling.json`](scaling.json) |
| 5. Equal threads, `m4t` vs `t4`, CPUs 0-3 | **0.9737** over the 15 cells where `m4t` is stable and both found 5/5 (plan 1's rule); 0.9677 over all 24 | [`equal-threads-4.json`](equal-threads-4.json) |
| 5. Equal threads, `m8t` vs `d8`, CPUs 0-7 | **0.8667** over 17 such cells; 0.8664 over all 24 | [`equal-threads-8.json`](equal-threads-8.json) |
| 6. Stress, defaults, unpinned, `best-v1` 29 cells x 10 | 289/290 found and accepted by both checkers; 1 stall (`18985`); max wall 10.01 s, 2.99 s without `18985` | [`stress-best.json`](stress-best.json) |
| 6. Stress, `18985` x 50 more | 49/50 found and accepted; **1 stall**; max wall 10.01 s | [`stress-18985.json`](stress-18985.json) |

Every run recorded its effective `config.threads`: 1 in the single-thread
rows, 8 in the default rows, `d8` and `t8m`, 4 in `t4`. No veto, panic,
non-zero exit or run past cap + 1 s in 338 stress proofs and 56 claims.

## The single-thread move, 1.0340 -> 1.0828

Same binary and, on both sides, the same lengths, nodes and `child_evals` in
every cell. Both sides run faster here (reference walls 0.892 of plan 2's,
ours 0.934). The 12 cells of 0.5 s or more read **1.1396** (plan 2 1.1442);
the 7 cells under 0.2 s read **1.0344** (plan 2 0.8984). On the four cells
under 50 ms ours minus provari's wall was -2.1 to -3.4 ms in plan 2 and
+0.3 to +2.1 ms here: provari's fixed per-run cost fell by about 6 ms on this
host and ours by about 1 ms. Cause not isolated (start-up, allocation or
network load); the cheapest check is a start-up wall of both binaries on a
trivial budget on each host.

## `18985` over 60 default runs

53 under 1 s (median 0.45 s), 4 at 1–3 s, 1 at 3–10 s, **2 without a win**
in 10 s (plan 2 on 4 threads: 2 of 60). In the booked row all five runs took
0.33–0.35 s (factor 0.18).

## Notes

- **Scaling.** `d8` beats `t4` by more on long cells (`t4`/`d8` 1.61 on the
  10 cells of 0.5 s or more, 1.25 on the 9 under 0.1 s). The 72 MB table
  and memo 0 cost nothing measurable (`t8m`/`d8` 0.99 long, 1.02 short).
- **Thread noise.** Six cells spread 20% or more on our side in reading 3
  (`3f93`, `8ac9`, `9c65`, `acb4`, `d5fc`, `dfc0`); the reference's largest
  is 24% (`e026`, unpinned on 8 CPUs).
- **Blind spots.** No PMU, so no `instructions:u`; threaded counters vary
  by design and are not compared; the reference runs one thread unpinned on
  8 CPUs; one host, one session.
