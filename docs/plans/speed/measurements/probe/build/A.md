# A — layout/build A/B, 12 long cells, 5 interleaved repeats, cpu 1, --seconds 10 --memory 192

Binaries: `close` (c6bb790, shipped, sha a7844942…) vs `probe-plain` (HEAD 12bb9a1 no line tables, sha a7844942… — **bit-identical to close**) vs `probe-lt` (HEAD + line-tables, sha a1cba928…). rustc 1.100.0 (0ef1bc386), close built with the same toolchain.

| cell | close ms | probe-plain ms | probe-lt ms | plain/close | lt/close | spread close | spread plain | spread lt |
|---|---|---|---|---|---|---|---|---|
| 1051b3d28a27 | 7258 | 7253 | 7249 | 0.9993 | 0.9988 | 0.029 | 0.023 | 0.019 |
| 18985b7b1ff9 | 1998 | 2000 | 1983 | 1.0007 | 0.9925 | 0.033 | 0.014 | 0.104 |
| 1afa6ba696a7 | 3779 | 3776 | 3780 | 0.9989 | 1.0001 | 0.010 | 0.022 | 0.022 |
| 61e7a0c5244b | 1410 | 1409 | 1414 | 0.9991 | 1.0023 | 0.013 | 0.012 | 0.021 |
| 69b38a99ef0a | 451 | 450 | 448 | 0.9972 | 0.9934 | 0.004 | 0.029 | 0.019 |
| 889610a7f3d7 | 3115 | 3099 | 3098 | 0.9949 | 0.9949 | 0.014 | 0.016 | 0.011 |
| 8ac94bdaadd9 | 3501 | 3526 | 3518 | 1.0070 | 1.0049 | 0.016 | 0.010 | 0.010 |
| b9a7ed7eb368 | 4141 | 4178 | 4176 | 1.0087 | 1.0084 | 0.010 | 0.012 | 0.108 |
| c2bf494a61e0 | 5625 | 5611 | 5585 | 0.9975 | 0.9930 | 0.010 | 0.025 | 0.012 |
| db6a741c723f | 988 | 987 | 986 | 0.9982 | 0.9983 | 0.008 | 0.006 | 0.012 |
| dd3f89766a40 | 2658 | 2643 | 2649 | 0.9939 | 0.9964 | 0.014 | 0.013 | 0.019 |
| dfc0cc9f9cf8 | 3111 | 3112 | 3112 | 1.0000 | 1.0003 | 0.017 | 0.026 | 0.012 |

geomean ratio probe-plain/close: **0.9996**; probe-lt/close: **0.9986**

counters_identical on all cells: True
