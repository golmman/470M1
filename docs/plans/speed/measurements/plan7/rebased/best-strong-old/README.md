# best-v1 — row

- Set: `best-v1.json` sha256 `202b225d57fec0826a58f6b8bf42b08e8a2e5a07f216196f71419485e861bd40`
- Cap 10 s, memory 192 MB, `N=1`, repeats 5
- Reference: `provari 0.5.0, with its network and model built in` sha256 `19816d03f5a700d029ecaa120e2d5e2bfeb6836965b30c7d20cb62ff27504fec`
- Candidate: sha256 `4a5d7e5bce9b407faf0739b7acf0cdf05f1d82f68322f6a524fdde26c198fcc1`
- Candidate threads (effective, from --json): `[8]`
- Guide: reference `model`, candidate `hand`
- Coverage: `15/24`; geomean: `0.221`
- Bands (bench/decompose.py): short W `0.2763` (1 cells), long W `0.2116` (12 cells), long node ratio `1.0543`, long time per node `0.2003`

| Cell | Reference [s] | Candidate [s] | Factor | Status | Ref mate | Cand mate |
| --- | ---: | ---: | ---: | --- | ---: | ---: |
| `1051b3d28a27` | 8.9431 | 1.5509 | 0.1734 | claimed | 32 | 30 |
| `18985b7b1ff9` | 2.4899 | 0.4243 | 0.1704 | claimed | 23 | 27 |
| `1afa6ba696a7` | 5.4314 | 0.9484 | 0.1746 | claimed | 37 | 35 |
| `1eb80b92f92c` | 0.055 | 0.0216 | - | unstable | 23 | 14 |
| `3004d09cef79` | 10.0326 | 4.0508 | - | censored | None | 28 |
| `3f93a07c874f` | 0.4157 | 0.0908 | 0.2184 | claimed | 18 | 21 |
| `4445f150cfad` | 0.1243 | 0.0255 | - | unstable | 15 | 14 |
| `4610032faa96` | 0.2066 | 0.0621 | 0.3006 | claimed | 17 | 17 |
| `62e7209914b8` | 1.8818 | 0.4767 | 0.2533 | claimed | 19 | 21 |
| `69b38a99ef0a` | 0.7095 | 0.1377 | 0.1941 | claimed | 21 | 17 |
| `889610a7f3d7` | 3.4618 | 0.6641 | 0.1918 | claimed | 24 | 24 |
| `8ac94bdaadd9` | 6.8778 | 1.1247 | 0.1635 | claimed | 35 | 31 |
| `9c659792e468` | 10.0334 | 2.4526 | - | censored | None | 29 |
| `acb4a127c8c8` | 0.7245 | 0.2116 | 0.2921 | claimed | 28 | 25 |
| `ae8763570b09` | 0.0339 | 0.0134 | - | unstable | 7 | 7 |
| `b9a7ed7eb368` | 4.3956 | 0.8327 | 0.1894 | claimed | 31 | 28 |
| `c5809c3fdba1` | 0.1618 | 0.0447 | 0.2763 | claimed | 13 | 12 |
| `ca6a718431cc` | 10.034 | 2.6893 | - | censored | None | 34 |
| `core` | 0.7189 | 0.2036 | 0.2832 | claimed | 15 | 17 |
| `d5fc1d4aa522` | 10.0323 | 3.8771 | - | censored | None | 37 |
| `dd3f89766a40` | 2.8084 | 0.6167 | 0.2196 | claimed | 24 | 23 |
| `dfc0cc9f9cf8` | 2.9739 | 0.8761 | 0.2946 | claimed | 32 | 30 |
| `e026f93c8241` | 0.0237 | 0.0108 | - | unstable | 7 | 7 |
| `faee216ab7f0` | 0.0552 | 0.0191 | - | unstable | 11 | 13 |
