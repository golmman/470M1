# best-v1 — row

- Set: `best-v1.json` sha256 `202b225d57fec0826a58f6b8bf42b08e8a2e5a07f216196f71419485e861bd40`
- Cap 10 s, memory 192 MB, `N=1`, repeats 5
- Reference: `provari 0.5.0, with its network and model built in` sha256 `3cd1a4ecf4aed82ca3b37f1e4a5af55d9457a0b1f4b44dfb8cb5abebe7118842`
- Candidate: sha256 `657ec343b7a5eefcde2b152e0026b0448b98214cc8e8ea7d48005085027fa020`
- Candidate threads (effective, from --json): `[8]`
- Guide: reference `model`, candidate `hand`
- Coverage: `24/24`; geomean: `0.2065`
- Bands (bench/decompose.py): short W `0.2922` (7 cells), long W `0.1779` (16 cells), long node ratio `1.2413`, long time per node `0.142`

| Cell | Reference [s] | Candidate [s] | Factor | Status | Ref mate | Cand mate |
| --- | ---: | ---: | ---: | --- | ---: | ---: |
| `1051b3d28a27` | 6.5466 | 1.04 | 0.1589 | claimed | 32 | 36 |
| `18985b7b1ff9` | 1.7938 | 0.2797 | 0.1559 | claimed | 23 | 28 |
| `1afa6ba696a7` | 3.9222 | 0.6426 | 0.1638 | claimed | 37 | 34 |
| `1eb80b92f92c` | 0.0273 | 0.0091 | 0.3333 | claimed | 23 | 14 |
| `3004d09cef79` | 9.3688 | 1.8343 | 0.1958 | claimed | 25 | 25 |
| `3f93a07c874f` | 0.2993 | 0.0593 | 0.1981 | claimed | 18 | 18 |
| `4445f150cfad` | 0.0669 | 0.0162 | 0.2422 | claimed | 15 | 14 |
| `4610032faa96` | 0.1314 | 0.0296 | 0.2253 | claimed | 17 | 15 |
| `62e7209914b8` | 1.3527 | 0.2459 | 0.1818 | claimed | 19 | 21 |
| `69b38a99ef0a` | 0.5125 | 0.0842 | 0.1643 | claimed | 21 | 18 |
| `889610a7f3d7` | 2.5092 | 0.4821 | 0.1921 | claimed | 24 | 27 |
| `8ac94bdaadd9` | 4.9857 | 0.8277 | 0.166 | claimed | 35 | 35 |
| `9c659792e468` | 9.8783 | 1.4798 | 0.1498 | claimed | 28 | 29 |
| `acb4a127c8c8` | 0.5228 | 0.1144 | 0.2188 | claimed | 28 | 26 |
| `ae8763570b09` | 0.0143 | 0.0054 | 0.3776 | claimed | 7 | 7 |
| `b9a7ed7eb368` | 3.1721 | 0.5479 | 0.1727 | claimed | 31 | 25 |
| `c5809c3fdba1` | 0.1005 | 0.0233 | 0.2318 | claimed | 13 | 13 |
| `ca6a718431cc` | 8.183 | 1.3971 | 0.1707 | claimed | 29 | 29 |
| `core` | 0.5127 | 0.0897 | 0.175 | claimed | 15 | 12 |
| `d5fc1d4aa522` | 7.9867 | 1.4275 | 0.1787 | claimed | 37 | 33 |
| `dd3f89766a40` | 2.0409 | 0.4145 | 0.2031 | claimed | 24 | 23 |
| `dfc0cc9f9cf8` | 2.1376 | 0.462 | 0.2161 | claimed | 32 | 34 |
| `e026f93c8241` | 0.0129 | 0.0047 | 0.3643 | claimed | 7 | 7 |
| `faee216ab7f0` | 0.0284 | 0.0089 | 0.3134 | claimed | 11 | 13 |
