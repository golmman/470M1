# goal-v1 — row

- Set: `goal-v1.json` sha256 `0129ff7c2f8d4ceebffda316985d8d99b3ae302ff66028293701572ab8516e9f`
- Cap 10 s, memory 192 MB, `N=1`, repeats 3
- Reference: `provari 0.5.0, with its network and model built in` sha256 `3cd1a4ecf4aed82ca3b37f1e4a5af55d9457a0b1f4b44dfb8cb5abebe7118842`
- Candidate: sha256 `a7844942c9046c7e7576c906d63418fc8723fa24b69ed8fcc795668c591c447e`
- Candidate threads (effective, from --json): `[1]`
- Guide: reference `model`, candidate `hand`
- Coverage: `20/20`; geomean: `0.986`
- Bands (bench/decompose.py): short W `0.7881` (7 cells), long W `1.1588` (11 cells), long node ratio `1.0804`, long time per node `1.0752`

| Cell | Reference [s] | Candidate [s] | Factor | Status | Ref mate | Cand mate |
| --- | ---: | ---: | ---: | --- | ---: | ---: |
| `1051b3d28a27` | 6.5704 | 7.3974 | 1.1259 | claimed | 32 | 37 |
| `18985b7b1ff9` | 1.8142 | 2.0586 | 1.1347 | claimed | 23 | 28 |
| `1afa6ba696a7` | 4.0638 | 4.0127 | 0.9874 | claimed | 37 | 37 |
| `1eb80b92f92c` | 0.0255 | 0.0211 | 0.8275 | claimed | 23 | 23 |
| `3f93a07c874f` | 0.2866 | 0.244 | 0.8514 | claimed | 18 | 18 |
| `4445f150cfad` | 0.0658 | 0.0563 | 0.8556 | claimed | 15 | 13 |
| `4610032faa96` | 0.127 | 0.1314 | 1.0346 | claimed | 17 | 17 |
| `61e7a0c5244b` | 1.1523 | 1.4319 | 1.2426 | claimed | 25 | 29 |
| `69b38a99ef0a` | 0.497 | 0.4609 | 0.9274 | claimed | 21 | 17 |
| `889610a7f3d7` | 2.5339 | 3.1406 | 1.2394 | claimed | 24 | 31 |
| `8ac94bdaadd9` | 4.9536 | 3.5613 | 0.7189 | claimed | 35 | 27 |
| `9a8566095b1f` | 0.0206 | 0.0171 | 0.8301 | claimed | 11 | 11 |
| `ae8763570b09` | 0.0129 | 0.0088 | 0.6822 | claimed | 7 | 7 |
| `b9a7ed7eb368` | 3.1929 | 4.1894 | 1.3121 | claimed | 31 | 31 |
| `c2bf494a61e0` | 4.5639 | 5.5932 | 1.2255 | claimed | 36 | 37 |
| `c5809c3fdba1` | 0.0964 | 0.0919 | 0.9533 | claimed | 13 | 13 |
| `db6a741c723f` | 0.8737 | 0.9959 | 1.1399 | claimed | 19 | 20 |
| `dd3f89766a40` | 2.0516 | 2.781 | 1.3555 | claimed | 24 | 24 |
| `dfc0cc9f9cf8` | 2.1953 | 3.2012 | 1.4582 | claimed | 32 | 34 |
| `e026f93c8241` | 0.0111 | 0.0053 | 0.4775 | claimed | 7 | 7 |
