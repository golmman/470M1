# goal-v1 — row

- Set: `goal-v1.json` sha256 `0129ff7c2f8d4ceebffda316985d8d99b3ae302ff66028293701572ab8516e9f`
- Cap 10 s, memory 192 MB, `N=1`, repeats 20
- Cell repeats (override --repeats): `1eb80b92f92c=20`, `4445f150cfad=20`, `4610032faa96=20`, `9a8566095b1f=20`, `ae8763570b09=20`, `c5809c3fdba1=20`, `e026f93c8241=20`
- Reference: `provari 0.5.0, with its network and model built in` sha256 `3cd1a4ecf4aed82ca3b37f1e4a5af55d9457a0b1f4b44dfb8cb5abebe7118842`
- Candidate: sha256 `a7844942c9046c7e7576c906d63418fc8723fa24b69ed8fcc795668c591c447e`
- Candidate threads (effective, from --json): `[1]`
- Guide: reference `model`, candidate `hand`
- Coverage: `16/20`; geomean: `1.0002`
- Bands (bench/decompose.py): short W `1.0016` (3 cells), long W `1.0001` (11 cells), long node ratio `1.0`, long time per node `1.0`

| Cell | Reference [s] | Candidate [s] | Factor | Status | Ref mate | Cand mate |
| --- | ---: | ---: | ---: | --- | ---: | ---: |
| `1051b3d28a27` | 7.2168 | 7.2188 | 1.0003 | claimed | 37 | 37 |
| `18985b7b1ff9` | 2.0044 | 2.0071 | 1.0013 | claimed | 28 | 28 |
| `1afa6ba696a7` | 3.8007 | 3.8015 | 1.0002 | claimed | 37 | 37 |
| `1eb80b92f92c` | 0.0202 | 0.0198 | - | unstable | 23 | 23 |
| `3f93a07c874f` | 0.2406 | 0.2397 | 0.9963 | claimed | 18 | 18 |
| `4445f150cfad` | 0.0548 | 0.0549 | 1.0018 | claimed | 13 | 13 |
| `4610032faa96` | 0.1273 | 0.1279 | 1.0047 | claimed | 17 | 17 |
| `61e7a0c5244b` | 1.4158 | 1.4158 | 1.0 | claimed | 29 | 29 |
| `69b38a99ef0a` | 0.4544 | 0.4546 | 1.0004 | claimed | 17 | 17 |
| `889610a7f3d7` | 3.0896 | 3.0931 | 1.0011 | claimed | 31 | 31 |
| `8ac94bdaadd9` | 3.4906 | 3.4932 | 1.0007 | claimed | 27 | 27 |
| `9a8566095b1f` | 0.0143 | 0.0155 | - | unstable | 11 | 11 |
| `ae8763570b09` | 0.0068 | 0.0071 | - | unstable | 7 | 7 |
| `b9a7ed7eb368` | 4.1292 | 4.1289 | 0.9999 | claimed | 31 | 31 |
| `c2bf494a61e0` | 5.5577 | 5.5591 | 1.0003 | claimed | 37 | 37 |
| `c5809c3fdba1` | 0.0906 | 0.0905 | 0.9989 | claimed | 13 | 13 |
| `db6a741c723f` | 0.9858 | 0.9877 | 1.0019 | claimed | 20 | 20 |
| `dd3f89766a40` | 2.6364 | 2.6306 | 0.9978 | claimed | 24 | 24 |
| `dfc0cc9f9cf8` | 3.0989 | 3.0904 | 0.9973 | claimed | 34 | 34 |
| `e026f93c8241` | 0.0047 | 0.0049 | - | unstable | 7 | 7 |
