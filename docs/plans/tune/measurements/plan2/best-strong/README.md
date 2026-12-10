# best-v1 — row

- Set: `best-v1.json` sha256 `202b225d57fec0826a58f6b8bf42b08e8a2e5a07f216196f71419485e861bd40`
- Cap 10 s, memory 192 MB, `N=1`, repeats 5
- Reference: `provari 0.5.0, with its network and model built in` sha256 `3cd1a4ecf4aed82ca3b37f1e4a5af55d9457a0b1f4b44dfb8cb5abebe7118842`
- Candidate: sha256 `225d68bca22c05480c6078776f278f5e9c334b0ad1dd783f9e356adcfc33631f`
- Candidate threads (effective, from --json): `[8]`
- Guide: reference `model`, candidate `hand`
- Coverage: `24/24`; geomean: `0.1908`
- Bands (bench/decompose.py): short W `0.2751` (7 cells), long W `0.1637` (16 cells), long node ratio `1.1522`, long time per node `0.1406`

| Cell | Reference [s] | Candidate [s] | Factor | Status | Ref mate | Cand mate |
| --- | ---: | ---: | ---: | --- | ---: | ---: |
| `1051b3d28a27` | 6.3916 | 0.8074 | 0.1263 | claimed | 32 | 36 |
| `18985b7b1ff9` | 1.7707 | 0.2419 | 0.1366 | claimed | 23 | 29 |
| `1afa6ba696a7` | 3.8928 | 0.4872 | 0.1252 | claimed | 37 | 32 |
| `1eb80b92f92c` | 0.0274 | 0.0089 | 0.3248 | claimed | 23 | 14 |
| `3004d09cef79` | 9.3203 | 2.0358 | 0.2184 | claimed | 25 | 25 |
| `3f93a07c874f` | 0.2988 | 0.051 | 0.1707 | claimed | 18 | 21 |
| `4445f150cfad` | 0.0668 | 0.01 | 0.1497 | claimed | 15 | 14 |
| `4610032faa96` | 0.1332 | 0.0325 | 0.244 | claimed | 17 | 15 |
| `62e7209914b8` | 1.3515 | 0.2543 | 0.1882 | claimed | 19 | 20 |
| `69b38a99ef0a` | 0.5114 | 0.0699 | 0.1367 | claimed | 21 | 17 |
| `889610a7f3d7` | 2.5057 | 0.3702 | 0.1477 | claimed | 24 | 24 |
| `8ac94bdaadd9` | 4.9204 | 0.7204 | 0.1464 | claimed | 35 | 28 |
| `9c659792e468` | 10.0759 | 1.2529 | 0.1243 | claimed | 28 | 28 |
| `acb4a127c8c8` | 0.5445 | 0.132 | 0.2424 | claimed | 28 | 25 |
| `ae8763570b09` | 0.0136 | 0.0058 | 0.4265 | claimed | 7 | 7 |
| `b9a7ed7eb368` | 3.2348 | 0.4475 | 0.1383 | claimed | 31 | 26 |
| `c5809c3fdba1` | 0.1009 | 0.0209 | 0.2071 | claimed | 13 | 13 |
| `ca6a718431cc` | 8.4173 | 1.3583 | 0.1614 | claimed | 29 | 30 |
| `core` | 0.5164 | 0.1024 | 0.1983 | claimed | 15 | 16 |
| `d5fc1d4aa522` | 8.1073 | 1.7992 | 0.2219 | claimed | 37 | 36 |
| `dd3f89766a40` | 2.0277 | 0.3317 | 0.1636 | claimed | 24 | 28 |
| `dfc0cc9f9cf8` | 2.1227 | 0.4427 | 0.2086 | claimed | 32 | 30 |
| `e026f93c8241` | 0.0123 | 0.0044 | 0.3577 | claimed | 7 | 7 |
| `faee216ab7f0` | 0.028 | 0.0089 | 0.3179 | claimed | 11 | 13 |
