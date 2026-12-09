# best-v1 — row

- Set: `best-v1.json` sha256 `202b225d57fec0826a58f6b8bf42b08e8a2e5a07f216196f71419485e861bd40`
- Cap 10 s, memory 192 MB, `N=1`, repeats 5
- Reference: `provari 0.5.0, with its network and model built in` sha256 `3cd1a4ecf4aed82ca3b37f1e4a5af55d9457a0b1f4b44dfb8cb5abebe7118842`
- Candidate: sha256 `a7844942c9046c7e7576c906d63418fc8723fa24b69ed8fcc795668c591c447e`
- Candidate threads (effective, from --json): `[8]`
- Guide: reference `model`, candidate `hand`
- Coverage: `24/24`; geomean: `0.2448`
- Bands (bench/decompose.py): short W `0.33` (7 cells), long W `0.2173` (16 cells), long node ratio `1.4198`, long time per node `0.1517`

| Cell | Reference [s] | Candidate [s] | Factor | Status | Ref mate | Cand mate |
| --- | ---: | ---: | ---: | --- | ---: | ---: |
| `1051b3d28a27` | 6.5726 | 1.2884 | 0.196 | claimed | 32 | 33 |
| `18985b7b1ff9` | 1.7795 | 2.1799 | 1.225 | claimed | 23 | 22 |
| `1afa6ba696a7` | 3.9926 | 0.7252 | 0.1816 | claimed | 37 | 34 |
| `1eb80b92f92c` | 0.0258 | 0.0103 | 0.3992 | claimed | 23 | 15 |
| `3004d09cef79` | 9.4888 | 2.1202 | 0.2234 | claimed | 25 | 29 |
| `3f93a07c874f` | 0.2989 | 0.0608 | 0.2034 | claimed | 18 | 18 |
| `4445f150cfad` | 0.0657 | 0.0176 | 0.2679 | claimed | 15 | 13 |
| `4610032faa96` | 0.1303 | 0.0318 | 0.2441 | claimed | 17 | 14 |
| `62e7209914b8` | 1.3637 | 0.2745 | 0.2013 | claimed | 19 | 21 |
| `69b38a99ef0a` | 0.5126 | 0.0963 | 0.1879 | claimed | 21 | 16 |
| `889610a7f3d7` | 2.5267 | 0.5072 | 0.2007 | claimed | 24 | 29 |
| `8ac94bdaadd9` | 5.0157 | 0.7289 | 0.1453 | claimed | 35 | 35 |
| `9c659792e468` | 10.0295 | 1.5196 | 0.1515 | claimed | 28 | 31 |
| `acb4a127c8c8` | 0.5279 | 0.1281 | 0.2427 | claimed | 28 | 24 |
| `ae8763570b09` | 0.0127 | 0.0055 | 0.4331 | claimed | 7 | 7 |
| `b9a7ed7eb368` | 3.2203 | 0.5865 | 0.1821 | claimed | 31 | 22 |
| `c5809c3fdba1` | 0.0985 | 0.0256 | 0.2599 | claimed | 13 | 13 |
| `ca6a718431cc` | 8.1887 | 1.4293 | 0.1745 | claimed | 29 | 35 |
| `core` | 0.5096 | 0.0967 | 0.1898 | claimed | 15 | 13 |
| `d5fc1d4aa522` | 8.0828 | 1.5603 | 0.193 | claimed | 37 | 36 |
| `dd3f89766a40` | 2.0309 | 0.4481 | 0.2206 | claimed | 24 | 24 |
| `dfc0cc9f9cf8` | 2.1307 | 0.5177 | 0.243 | claimed | 32 | 29 |
| `e026f93c8241` | 0.011 | 0.0047 | 0.4273 | claimed | 7 | 7 |
| `faee216ab7f0` | 0.0256 | 0.0087 | 0.3398 | claimed | 11 | 13 |
