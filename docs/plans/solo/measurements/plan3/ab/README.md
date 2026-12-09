# goal-v1 — row

- Set: `goal-v1.json` sha256 `0129ff7c2f8d4ceebffda316985d8d99b3ae302ff66028293701572ab8516e9f`
- Cap 10 s, memory 192 MB, `N=1`, repeats 10
- Reference: `provari 0.5.0, with its network and model built in` sha256 `3cd1a4ecf4aed82ca3b37f1e4a5af55d9457a0b1f4b44dfb8cb5abebe7118842`
- Candidate: sha256 `a7844942c9046c7e7576c906d63418fc8723fa24b69ed8fcc795668c591c447e`
- Candidate threads (effective, from --json): `[1]`
- Guide: reference `model`, candidate `hand`
- Coverage: `18/20`; geomean: `0.9666`
- Bands (bench/decompose.py): short W `0.8692` (5 cells), long W `1.0057` (11 cells), long node ratio `1.0`, long time per node `1.008`

| Cell | Reference [s] | Candidate [s] | Factor | Status | Ref mate | Cand mate |
| --- | ---: | ---: | ---: | --- | ---: | ---: |
| `1051b3d28a27` | 7.2931 | 7.2857 | 0.999 | claimed | 37 | 37 |
| `18985b7b1ff9` | 2.0175 | 2.0462 | 1.0142 | claimed | 28 | 28 |
| `1afa6ba696a7` | 3.8708 | 3.8716 | 1.0002 | claimed | 37 | 37 |
| `1eb80b92f92c` | 0.0268 | 0.0209 | 0.7799 | claimed | 23 | 23 |
| `3f93a07c874f` | 0.2378 | 0.243 | 1.0219 | claimed | 18 | 18 |
| `4445f150cfad` | 0.06 | 0.0554 | 0.9233 | claimed | 13 | 13 |
| `4610032faa96` | 0.1285 | 0.1318 | 1.0257 | claimed | 17 | 17 |
| `61e7a0c5244b` | 1.4205 | 1.4166 | 0.9973 | claimed | 29 | 29 |
| `69b38a99ef0a` | 0.4539 | 0.4562 | 1.0051 | claimed | 17 | 17 |
| `889610a7f3d7` | 3.1284 | 3.1486 | 1.0065 | claimed | 31 | 31 |
| `8ac94bdaadd9` | 3.5201 | 3.5387 | 1.0053 | claimed | 27 | 27 |
| `9a8566095b1f` | 0.0224 | 0.0155 | 0.692 | claimed | 11 | 11 |
| `ae8763570b09` | 0.0143 | 0.0077 | - | unstable | 7 | 7 |
| `b9a7ed7eb368` | 4.1776 | 4.1877 | 1.0024 | claimed | 31 | 31 |
| `c2bf494a61e0` | 5.6547 | 5.7519 | 1.0172 | claimed | 37 | 37 |
| `c5809c3fdba1` | 0.0965 | 0.0938 | 0.972 | claimed | 13 | 13 |
| `db6a741c723f` | 1.0124 | 1.0263 | 1.0137 | claimed | 20 | 20 |
| `dd3f89766a40` | 2.6894 | 2.7054 | 1.0059 | claimed | 24 | 24 |
| `dfc0cc9f9cf8` | 3.1053 | 3.1082 | 1.0009 | claimed | 34 | 34 |
| `e026f93c8241` | 0.0122 | 0.0054 | - | unstable | 7 | 7 |
