# best-v1 — row

- Set: `best-v1.json` sha256 `202b225d57fec0826a58f6b8bf42b08e8a2e5a07f216196f71419485e861bd40`
- Cap 10 s, memory 192 MB, `N=1`, repeats 5
- Reference: `provari 0.5.0, with its network and model built in` sha256 `19816d03f5a700d029ecaa120e2d5e2bfeb6836965b30c7d20cb62ff27504fec`
- Candidate: sha256 `065cf6d2cd0b760e55fd097ad011c12242e9bd073bf87c3418a41f125f9fb042`
- Candidate threads (effective, from --json): `[8]`
- Guide: reference `model`, candidate `hand`
- Coverage: `16/24`; geomean: `0.2397`
- Bands (bench/decompose.py): short W `0.2517` (2 cells), long W `0.2319` (12 cells), long node ratio `1.1`, long time per node `0.2108`

| Cell | Reference [s] | Candidate [s] | Factor | Status | Ref mate | Cand mate |
| --- | ---: | ---: | ---: | --- | ---: | ---: |
| `1051b3d28a27` | 9.0125 | 1.5589 | 0.173 | claimed | 32 | 28 |
| `18985b7b1ff9` | 2.5088 | 0.4795 | 0.1911 | claimed | 23 | 23 |
| `1afa6ba696a7` | 5.477 | 1.0562 | 0.1928 | claimed | 37 | 33 |
| `1eb80b92f92c` | 0.0601 | 0.0214 | - | unstable | 23 | 14 |
| `3004d09cef79` | 10.0244 | 4.0492 | - | censored | None | 27 |
| `3f93a07c874f` | 0.4233 | 0.1096 | 0.2589 | claimed | 18 | 18 |
| `4445f150cfad` | 0.1148 | 0.0256 | 0.223 | claimed | 15 | 14 |
| `4610032faa96` | 0.2081 | 0.0622 | 0.2989 | claimed | 17 | 18 |
| `62e7209914b8` | 1.8945 | 0.5242 | 0.2767 | claimed | 19 | 23 |
| `69b38a99ef0a` | 0.7267 | 0.1444 | 0.1987 | claimed | 21 | 19 |
| `889610a7f3d7` | 3.4895 | 0.7052 | 0.2021 | claimed | 24 | 24 |
| `8ac94bdaadd9` | 6.9257 | 1.6096 | 0.2324 | claimed | 35 | 31 |
| `9c659792e468` | 10.0338 | 2.6599 | - | censored | None | 30 |
| `acb4a127c8c8` | 0.7346 | 0.2215 | 0.3015 | claimed | 28 | 25 |
| `ae8763570b09` | 0.0348 | 0.0147 | - | unstable | 7 | 7 |
| `b9a7ed7eb368` | 4.4163 | 0.9824 | 0.2224 | claimed | 31 | 26 |
| `c5809c3fdba1` | 0.1503 | 0.0427 | 0.2841 | claimed | 13 | 13 |
| `ca6a718431cc` | 10.0277 | 2.8653 | - | censored | None | 32 |
| `core` | 0.7228 | 0.2146 | 0.2969 | claimed | 15 | 17 |
| `d5fc1d4aa522` | 10.0318 | 3.3025 | - | censored | None | 26 |
| `dd3f89766a40` | 2.8247 | 0.6429 | 0.2276 | claimed | 24 | 22 |
| `dfc0cc9f9cf8` | 2.9869 | 0.9703 | 0.3249 | claimed | 32 | 29 |
| `e026f93c8241` | 0.0277 | 0.0119 | - | unstable | 7 | 7 |
| `faee216ab7f0` | 0.0592 | 0.0201 | - | unstable | 11 | 13 |
