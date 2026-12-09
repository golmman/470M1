# goal-v1 — row

- Set: `goal-v1.json` sha256 `0129ff7c2f8d4ceebffda316985d8d99b3ae302ff66028293701572ab8516e9f`
- Cap 10 s, memory 192 MB, `N=1`, repeats 20
- Cell repeats (override --repeats): `1eb80b92f92c=5`, `4445f150cfad=5`, `4610032faa96=5`, `9a8566095b1f=5`, `ae8763570b09=5`, `c5809c3fdba1=5`, `e026f93c8241=5`
- Reference: `provari 0.5.0, with its network and model built in` sha256 `3cd1a4ecf4aed82ca3b37f1e4a5af55d9457a0b1f4b44dfb8cb5abebe7118842`
- Candidate: sha256 `a7844942c9046c7e7576c906d63418fc8723fa24b69ed8fcc795668c591c447e`
- Candidate threads (effective, from --json): `[1]`
- Guide: reference `model`, candidate `hand`
- Coverage: `18/20`; geomean: `0.9297`
- Bands (bench/decompose.py): short W `0.7994` (6 cells), long W `1.0013` (11 cells), long node ratio `1.0`, long time per node `1.0034`

| Cell | Reference [s] | Candidate [s] | Factor | Status | Ref mate | Cand mate |
| --- | ---: | ---: | ---: | --- | ---: | ---: |
| `1051b3d28a27` | 7.2252 | 7.2545 | 1.0041 | claimed | 37 | 37 |
| `18985b7b1ff9` | 2.0358 | 2.0411 | 1.0026 | claimed | 28 | 28 |
| `1afa6ba696a7` | 3.7698 | 3.78 | 1.0027 | claimed | 37 | 37 |
| `1eb80b92f92c` | 0.0267 | 0.0207 | 0.7753 | claimed | 23 | 23 |
| `3f93a07c874f` | 0.2359 | 0.24 | 1.0174 | claimed | 18 | 18 |
| `4445f150cfad` | 0.0597 | 0.0553 | 0.9263 | claimed | 13 | 13 |
| `4610032faa96` | 0.1257 | 0.1287 | 1.0239 | claimed | 17 | 17 |
| `61e7a0c5244b` | 1.4068 | 1.4124 | 1.004 | claimed | 29 | 29 |
| `69b38a99ef0a` | 0.4548 | 0.4602 | - | unstable | 17 | 17 |
| `889610a7f3d7` | 3.184 | 3.1559 | 0.9912 | claimed | 31 | 31 |
| `8ac94bdaadd9` | 3.5744 | 3.5629 | 0.9968 | claimed | 27 | 27 |
| `9a8566095b1f` | 0.0217 | 0.0157 | 0.7235 | claimed | 11 | 11 |
| `ae8763570b09` | 0.0146 | 0.0074 | 0.5068 | claimed | 7 | 7 |
| `b9a7ed7eb368` | 4.178 | 4.201 | 1.0055 | claimed | 31 | 31 |
| `c2bf494a61e0` | 5.6303 | 5.6328 | 1.0004 | claimed | 37 | 37 |
| `c5809c3fdba1` | 0.0956 | 0.0925 | 0.9676 | claimed | 13 | 13 |
| `db6a741c723f` | 0.9878 | 0.9925 | 1.0048 | claimed | 20 | 20 |
| `dd3f89766a40` | 2.6615 | 2.6605 | 0.9996 | claimed | 24 | 24 |
| `dfc0cc9f9cf8` | 3.1352 | 3.1437 | 1.0027 | claimed | 34 | 34 |
| `e026f93c8241` | 0.0128 | 0.0054 | - | unstable | 7 | 7 |
