# B — PGO A/B: pgo-use vs probe-plain, 5 interleaved repeats, cpu 1, --seconds 10 --memory 192

Training: `-Cprofile-generate` build (pgo-gen) run once on 6 non-bench cells from bench/high200.jsonl (2a0443d446ee dd28b23a52e8 ac6ebb9faf3c ebb49629fe77 bcc5c3ebe435 d5e2011583d9) at --threads 1 --seconds 10 --memory 192; merged with rustup llvm-profdata (LLVM 23.1.5, matches rustc). **Deviation:** no high200.jsonl cell outside the bench sets finishes within 10 s (all 172 timed out), so all 6 training runs ran to their 10 s cap unproved.

| cell | group | probe-plain ms | pgo-use ms | ratio |
|---|---|---|---|---|
| 1051b3d28a27 | long | 7320 | 6599 | 0.9017 |
| 18985b7b1ff9 | long | 2012 | 1818 | 0.9044 |
| 1afa6ba696a7 | long | 3826 | 3467 | 0.9063 |
| 61e7a0c5244b | long | 1427 | 1287 | 0.9030 |
| 69b38a99ef0a | long | 455 | 412 | 0.9096 |
| 889610a7f3d7 | long | 3141 | 2850 | 0.9077 |
| 8ac94bdaadd9 | long | 3537 | 3183 | 0.9002 |
| b9a7ed7eb368 | long | 4202 | 3829 | 0.9114 |
| c2bf494a61e0 | long | 5662 | 5081 | 0.8977 |
| db6a741c723f | long | 1003 | 902 | 0.9013 |
| dd3f89766a40 | long | 2671 | 2435 | 0.9121 |
| dfc0cc9f9cf8 | long | 3138 | 2808 | 0.8950 |
| 1eb80b92f92c | short | 16 | 15 | 0.9564 |
| 3f93a07c874f | short | 236 | 215 | 0.9156 |
| 4445f150cfad | short | 50 | 46 | 0.9246 |
| 4610032faa96 | short | 123 | 114 | 0.9262 |
| 9a8566095b1f | short | 11 | 11 | 0.9743 |
| c5809c3fdba1 | short | 87 | 79 | 0.9123 |

geomean pgo-use/probe-plain — **all cells: 0.9142**; long group: **0.9042**; short group: **0.9273**

counters_identical on all cells: True
