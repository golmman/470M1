# goal-v1 — row

- Set: `goal-v1.json` sha256 `0129ff7c2f8d4ceebffda316985d8d99b3ae302ff66028293701572ab8516e9f`
- Cap 10 s, memory 192 MB, `N=1`, repeats 10
- Reference: `provari 0.5.0, with its network and model built in` sha256 `3cd1a4ecf4aed82ca3b37f1e4a5af55d9457a0b1f4b44dfb8cb5abebe7118842`
- Candidate: sha256 `64012768fe2cf9727ba0bd4168bcb8fe33be896dd613138df5825699727c5189`
- Candidate threads (effective, from --json): `[1]`
- Guide: reference `model`, candidate `hand`
- Coverage: `19/20`; geomean: `1.0`
- Bands (bench/decompose.py): short W `1.0028` (6 cells), long W `0.9982` (11 cells), long node ratio `1.0`, long time per node `0.9982`

| Cell | Reference [s] | Candidate [s] | Factor | Status | Ref mate | Cand mate |
| --- | ---: | ---: | ---: | --- | ---: | ---: |
| `1051b3d28a27` | 7.3754 | 7.3831 | 1.001 | claimed | 37 | 37 |
| `18985b7b1ff9` | 2.0293 | 2.0135 | 0.9922 | claimed | 28 | 28 |
| `1afa6ba696a7` | 3.8138 | 3.7904 | 0.9939 | claimed | 37 | 37 |
| `1eb80b92f92c` | 0.0256 | 0.0258 | 1.0078 | claimed | 23 | 23 |
| `3f93a07c874f` | 0.2361 | 0.2369 | 1.0034 | claimed | 18 | 18 |
| `4445f150cfad` | 0.0598 | 0.0598 | 1.0 | claimed | 13 | 13 |
| `4610032faa96` | 0.1305 | 0.1307 | 1.0015 | claimed | 17 | 17 |
| `61e7a0c5244b` | 1.4206 | 1.4233 | 1.0019 | claimed | 29 | 29 |
| `69b38a99ef0a` | 0.4544 | 0.4529 | 0.9967 | claimed | 17 | 17 |
| `889610a7f3d7` | 3.1006 | 3.096 | 0.9985 | claimed | 31 | 31 |
| `8ac94bdaadd9` | 3.5644 | 3.5414 | 0.9935 | claimed | 27 | 27 |
| `9a8566095b1f` | 0.0231 | 0.0231 | 1.0 | claimed | 11 | 11 |
| `ae8763570b09` | 0.0133 | 0.0132 | 0.9925 | claimed | 7 | 7 |
| `b9a7ed7eb368` | 4.1562 | 4.1709 | 1.0035 | claimed | 31 | 31 |
| `c2bf494a61e0` | 5.5919 | 5.5869 | 0.9991 | claimed | 37 | 37 |
| `c5809c3fdba1` | 0.0963 | 0.098 | 1.0177 | claimed | 13 | 13 |
| `db6a741c723f` | 0.9921 | 0.9899 | 0.9978 | claimed | 20 | 20 |
| `dd3f89766a40` | 2.7228 | 2.7248 | 1.0007 | claimed | 24 | 24 |
| `dfc0cc9f9cf8` | 3.2085 | 3.2018 | 0.9979 | claimed | 34 | 34 |
| `e026f93c8241` | 0.0128 | 0.0112 | - | unstable | 7 | 7 |
