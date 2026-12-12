# best-v1 — row

- Set: `best-v1.json` sha256 `202b225d57fec0826a58f6b8bf42b08e8a2e5a07f216196f71419485e861bd40`
- Cap 10 s, memory 192 MB, `N=1`, repeats 5
- Reference: `provari 0.5.0, with its network and model built in` sha256 `19816d03f5a700d029ecaa120e2d5e2bfeb6836965b30c7d20cb62ff27504fec`
- Candidate: sha256 `f803b6aa76ef9e44aa88739973d52d76147450ae9365acf1e1ae98bf98c2d8a2`
- Candidate threads (effective, from --json): `[8]`
- Guide: reference `model`, candidate `hand`
- Coverage: `15/24`; geomean: `0.2377`
- Bands (bench/decompose.py): short W `0.2632` (2 cells), long W `0.2328` (12 cells), long node ratio `1.0941`, long time per node `0.2134`

| Cell | Reference [s] | Candidate [s] | Factor | Status | Ref mate | Cand mate |
| --- | ---: | ---: | ---: | --- | ---: | ---: |
| `1051b3d28a27` | 8.951 | 1.6296 | 0.1821 | claimed | 32 | 33 |
| `18985b7b1ff9` | 2.4804 | 0.4483 | 0.1807 | claimed | 23 | 22 |
| `1afa6ba696a7` | 5.435 | 0.9746 | 0.1793 | claimed | 37 | 34 |
| `1eb80b92f92c` | 0.0556 | 0.0218 | - | unstable | 23 | 15 |
| `3004d09cef79` | 10.0341 | 4.1658 | - | censored | None | 34 |
| `3f93a07c874f` | 0.4135 | 0.1029 | 0.2489 | claimed | 18 | 21 |
| `4445f150cfad` | 0.1247 | 0.0265 | 0.2125 | claimed | 15 | 14 |
| `4610032faa96` | 0.1969 | 0.0642 | 0.3261 | claimed | 17 | 15 |
| `62e7209914b8` | 1.8973 | 0.5273 | 0.2779 | claimed | 19 | 21 |
| `69b38a99ef0a` | 0.7254 | 0.147 | 0.2026 | claimed | 21 | 17 |
| `889610a7f3d7` | 3.461 | 0.715 | 0.2066 | claimed | 24 | 24 |
| `8ac94bdaadd9` | 6.895 | 1.6149 | 0.2342 | claimed | 35 | 31 |
| `9c659792e468` | 10.03 | 2.3661 | - | censored | None | 31 |
| `acb4a127c8c8` | 0.7238 | 0.2371 | 0.3276 | claimed | 28 | 25 |
| `ae8763570b09` | 0.0323 | 0.0154 | - | unstable | 7 | 7 |
| `b9a7ed7eb368` | 4.3783 | 0.9301 | 0.2124 | claimed | 31 | 26 |
| `c5809c3fdba1` | 0.1643 | 0.0463 | - | unstable | 13 | 13 |
| `ca6a718431cc` | 10.0322 | 2.4339 | - | censored | None | 31 |
| `core` | 0.7165 | 0.2134 | 0.2978 | claimed | 15 | 15 |
| `d5fc1d4aa522` | 10.0341 | 2.5842 | - | censored | None | 35 |
| `dd3f89766a40` | 2.808 | 0.6819 | 0.2428 | claimed | 24 | 31 |
| `dfc0cc9f9cf8` | 2.9454 | 0.9206 | 0.3126 | claimed | 32 | 34 |
| `e026f93c8241` | 0.0254 | 0.0149 | - | unstable | 7 | 7 |
| `faee216ab7f0` | 0.0553 | 0.0204 | - | unstable | 11 | 11 |
