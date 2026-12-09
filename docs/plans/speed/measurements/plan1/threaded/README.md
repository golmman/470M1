# best-v1 — row

- Set: `best-v1.json` sha256 `202b225d57fec0826a58f6b8bf42b08e8a2e5a07f216196f71419485e861bd40`
- Cap 10 s, memory 192 MB, `N=1`, repeats 5
- Reference: `provari 0.5.0, with its network and model built in` sha256 `3cd1a4ecf4aed82ca3b37f1e4a5af55d9457a0b1f4b44dfb8cb5abebe7118842`
- Candidate: sha256 `657ec343b7a5eefcde2b152e0026b0448b98214cc8e8ea7d48005085027fa020`
- Candidate threads (effective, from --json): `[8]`
- Guide: reference `model`, candidate `hand`
- Coverage: `15/24`; geomean: `0.9652`
- Bands (bench/decompose.py): short W `0.9761` (7 cells), long W `0.9581` (6 cells), long node ratio `1.0331`, long time per node `0.9265`

| Cell | Reference [s] | Candidate [s] | Factor | Status | Ref mate | Cand mate |
| --- | ---: | ---: | ---: | --- | ---: | ---: |
| `1051b3d28a27` | 1.1673 | 1.0807 | - | unstable | 34 | 34 |
| `18985b7b1ff9` | 0.3206 | 0.2765 | - | unstable | 23 | 23 |
| `1afa6ba696a7` | 0.6816 | 0.5957 | 0.874 | claimed | 34 | 33 |
| `1eb80b92f92c` | 0.0089 | 0.0096 | - | unstable | 14 | 15 |
| `3004d09cef79` | 1.8486 | 2.0726 | 1.1212 | claimed | 26 | 26 |
| `3f93a07c874f` | 0.0554 | 0.0575 | 1.0379 | claimed | 18 | 18 |
| `4445f150cfad` | 0.0163 | 0.0168 | - | unstable | 13 | 13 |
| `4610032faa96` | 0.0319 | 0.0292 | 0.9154 | claimed | 16 | 15 |
| `62e7209914b8` | 0.2611 | 0.2447 | 0.9372 | claimed | 26 | 24 |
| `69b38a99ef0a` | 0.0881 | 0.0921 | - | unstable | 18 | 20 |
| `889610a7f3d7` | 0.5307 | 0.4977 | 0.9378 | claimed | 24 | 24 |
| `8ac94bdaadd9` | 0.7668 | 0.7435 | - | unstable | 32 | 28 |
| `9c659792e468` | 1.6154 | 1.5125 | 0.9363 | claimed | 30 | 27 |
| `acb4a127c8c8` | 0.1639 | 0.1106 | - | unstable | 26 | 23 |
| `ae8763570b09` | 0.0057 | 0.0056 | 0.9825 | claimed | 7 | 7 |
| `b9a7ed7eb368` | 0.5922 | 0.5517 | 0.9316 | claimed | 25 | 27 |
| `c5809c3fdba1` | 0.0257 | 0.0241 | 0.9377 | claimed | 13 | 13 |
| `ca6a718431cc` | 1.7237 | 1.5469 | - | unstable | 31 | 30 |
| `core` | 0.0953 | 0.0913 | 0.958 | claimed | 12 | 13 |
| `d5fc1d4aa522` | 1.6461 | 1.5889 | 0.9653 | claimed | 32 | 37 |
| `dd3f89766a40` | 0.456 | 0.4376 | 0.9596 | claimed | 27 | 24 |
| `dfc0cc9f9cf8` | 0.5352 | 0.4544 | - | unstable | 37 | 29 |
| `e026f93c8241` | 0.0046 | 0.0048 | 1.0435 | claimed | 7 | 7 |
| `faee216ab7f0` | 0.0086 | 0.0083 | 0.9651 | claimed | 13 | 11 |
