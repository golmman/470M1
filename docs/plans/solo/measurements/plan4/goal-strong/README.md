# goal-v1 — row

- Set: `goal-v1.json` sha256 `0129ff7c2f8d4ceebffda316985d8d99b3ae302ff66028293701572ab8516e9f`
- Cap 10 s, memory 192 MB, `N=1`, repeats 3
- Reference: `provari 0.5.0, with its network and model built in` sha256 `3cd1a4ecf4aed82ca3b37f1e4a5af55d9457a0b1f4b44dfb8cb5abebe7118842`
- Candidate: sha256 `a7844942c9046c7e7576c906d63418fc8723fa24b69ed8fcc795668c591c447e`
- Candidate threads (effective, from --json): `[1]`
- Guide: reference `model`, candidate `hand`
- Coverage: `20/20`; geomean: `0.9791`
- Bands (bench/decompose.py): short W `0.7771` (7 cells), long W `1.1594` (11 cells), long node ratio `1.0804`, long time per node `1.0759`

| Cell | Reference [s] | Candidate [s] | Factor | Status | Ref mate | Cand mate |
| --- | ---: | ---: | ---: | --- | ---: | ---: |
| `1051b3d28a27` | 6.5174 | 7.35 | 1.1278 | claimed | 32 | 37 |
| `18985b7b1ff9` | 1.7923 | 2.0386 | 1.1374 | claimed | 23 | 28 |
| `1afa6ba696a7` | 3.9578 | 3.8372 | 0.9695 | claimed | 37 | 37 |
| `1eb80b92f92c` | 0.025 | 0.0209 | 0.836 | claimed | 23 | 23 |
| `3f93a07c874f` | 0.2983 | 0.2449 | 0.821 | claimed | 18 | 18 |
| `4445f150cfad` | 0.0657 | 0.0578 | 0.8798 | claimed | 15 | 13 |
| `4610032faa96` | 0.1278 | 0.129 | 1.0094 | claimed | 17 | 17 |
| `61e7a0c5244b` | 1.1357 | 1.4395 | 1.2675 | claimed | 25 | 29 |
| `69b38a99ef0a` | 0.4984 | 0.4564 | 0.9157 | claimed | 21 | 17 |
| `889610a7f3d7` | 2.4845 | 3.1017 | 1.2484 | claimed | 24 | 31 |
| `8ac94bdaadd9` | 4.9009 | 3.5219 | 0.7186 | claimed | 35 | 27 |
| `9a8566095b1f` | 0.0196 | 0.015 | 0.7653 | claimed | 11 | 11 |
| `ae8763570b09` | 0.0121 | 0.0078 | 0.6446 | claimed | 7 | 7 |
| `b9a7ed7eb368` | 3.1078 | 4.1277 | 1.3282 | claimed | 31 | 31 |
| `c2bf494a61e0` | 4.5372 | 5.5649 | 1.2265 | claimed | 36 | 37 |
| `c5809c3fdba1` | 0.0962 | 0.0899 | 0.9345 | claimed | 13 | 13 |
| `db6a741c723f` | 0.8708 | 0.9887 | 1.1354 | claimed | 19 | 20 |
| `dd3f89766a40` | 1.9899 | 2.6307 | 1.322 | claimed | 24 | 24 |
| `dfc0cc9f9cf8` | 2.0994 | 3.0905 | 1.4721 | claimed | 32 | 34 |
| `e026f93c8241` | 0.0112 | 0.0056 | 0.5 | claimed | 7 | 7 |
