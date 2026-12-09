# goal-v1 — row

- Set: `goal-v1.json` sha256 `0129ff7c2f8d4ceebffda316985d8d99b3ae302ff66028293701572ab8516e9f`
- Cap 10 s, memory 192 MB, `N=1`, repeats 20
- Cell repeats (override --repeats): `1eb80b92f92c=5`, `4445f150cfad=5`, `4610032faa96=5`, `9a8566095b1f=5`, `ae8763570b09=5`, `c5809c3fdba1=5`, `e026f93c8241=5`
- Reference: `provari 0.5.0, with its network and model built in` sha256 `3cd1a4ecf4aed82ca3b37f1e4a5af55d9457a0b1f4b44dfb8cb5abebe7118842`
- Candidate: sha256 `a7844942c9046c7e7576c906d63418fc8723fa24b69ed8fcc795668c591c447e`
- Candidate threads (effective, from --json): `[1]`
- Guide: reference `model`, candidate `hand`
- Coverage: `19/20`; geomean: `0.9917`
- Bands (bench/decompose.py): short W `0.9725` (6 cells), long W `1.0005` (11 cells), long node ratio `1.0`, long time per node `1.0004`

| Cell | Reference [s] | Candidate [s] | Factor | Status | Ref mate | Cand mate |
| --- | ---: | ---: | ---: | --- | ---: | ---: |
| `1051b3d28a27` | 7.2511 | 7.2577 | 1.0009 | claimed | 37 | 37 |
| `18985b7b1ff9` | 2.0061 | 2.0038 | 0.9989 | claimed | 28 | 28 |
| `1afa6ba696a7` | 3.7946 | 3.7896 | 0.9987 | claimed | 37 | 37 |
| `1eb80b92f92c` | 0.0209 | 0.0195 | 0.933 | claimed | 23 | 23 |
| `3f93a07c874f` | 0.2394 | 0.2395 | 1.0004 | claimed | 18 | 18 |
| `4445f150cfad` | 0.0534 | 0.0538 | 1.0075 | claimed | 13 | 13 |
| `4610032faa96` | 0.1273 | 0.1274 | 1.0008 | claimed | 17 | 17 |
| `61e7a0c5244b` | 1.41 | 1.4118 | 1.0013 | claimed | 29 | 29 |
| `69b38a99ef0a` | 0.4529 | 0.454 | 1.0024 | claimed | 17 | 17 |
| `889610a7f3d7` | 3.096 | 3.0927 | 0.9989 | claimed | 31 | 31 |
| `8ac94bdaadd9` | 3.4879 | 3.498 | 1.0029 | claimed | 27 | 27 |
| `9a8566095b1f` | 0.0156 | 0.0147 | 0.9423 | claimed | 11 | 11 |
| `ae8763570b09` | 0.0075 | 0.0071 | 0.9467 | claimed | 7 | 7 |
| `b9a7ed7eb368` | 4.1231 | 4.1223 | 0.9998 | claimed | 31 | 31 |
| `c2bf494a61e0` | 5.5432 | 5.5641 | 1.0038 | claimed | 37 | 37 |
| `c5809c3fdba1` | 0.09 | 0.0907 | 1.0078 | claimed | 13 | 13 |
| `db6a741c723f` | 0.9861 | 0.9841 | 0.998 | claimed | 20 | 20 |
| `dd3f89766a40` | 2.6234 | 2.6313 | 1.003 | claimed | 24 | 24 |
| `dfc0cc9f9cf8` | 3.0956 | 3.0941 | 0.9995 | claimed | 34 | 34 |
| `e026f93c8241` | 0.0051 | 0.0048 | - | unstable | 7 | 7 |
