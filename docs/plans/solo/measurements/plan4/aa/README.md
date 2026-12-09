# goal-v1 — row

- Set: `goal-v1.json` sha256 `0129ff7c2f8d4ceebffda316985d8d99b3ae302ff66028293701572ab8516e9f`
- Cap 10 s, memory 192 MB, `N=1`, repeats 20
- Cell repeats (override --repeats): `1eb80b92f92c=5`, `4445f150cfad=5`, `4610032faa96=5`, `9a8566095b1f=5`, `ae8763570b09=5`, `c5809c3fdba1=5`, `e026f93c8241=5`
- Reference: `provari 0.5.0, with its network and model built in` sha256 `3cd1a4ecf4aed82ca3b37f1e4a5af55d9457a0b1f4b44dfb8cb5abebe7118842`
- Candidate: sha256 `64012768fe2cf9727ba0bd4168bcb8fe33be896dd613138df5825699727c5189`
- Candidate threads (effective, from --json): `[1]`
- Guide: reference `model`, candidate `hand`
- Coverage: `19/20`; geomean: `0.9951`
- Bands (bench/decompose.py): short W `0.9864` (6 cells), long W `0.9989` (11 cells), long node ratio `1.0`, long time per node `0.9988`

| Cell | Reference [s] | Candidate [s] | Factor | Status | Ref mate | Cand mate |
| --- | ---: | ---: | ---: | --- | ---: | ---: |
| `1051b3d28a27` | 7.3577 | 7.3339 | 0.9968 | claimed | 37 | 37 |
| `18985b7b1ff9` | 2.0051 | 1.9925 | 0.9937 | claimed | 28 | 28 |
| `1afa6ba696a7` | 3.7906 | 3.7977 | 1.0019 | claimed | 37 | 37 |
| `1eb80b92f92c` | 0.0257 | 0.0255 | 0.9922 | claimed | 23 | 23 |
| `3f93a07c874f` | 0.2354 | 0.2359 | 1.0021 | claimed | 18 | 18 |
| `4445f150cfad` | 0.0589 | 0.0595 | 1.0102 | claimed | 13 | 13 |
| `4610032faa96` | 0.1251 | 0.1229 | 0.9824 | claimed | 17 | 17 |
| `61e7a0c5244b` | 1.4157 | 1.4111 | 0.9968 | claimed | 29 | 29 |
| `69b38a99ef0a` | 0.4526 | 0.4522 | 0.9991 | claimed | 17 | 17 |
| `889610a7f3d7` | 3.102 | 3.1029 | 1.0003 | claimed | 31 | 31 |
| `8ac94bdaadd9` | 3.5202 | 3.5247 | 1.0013 | claimed | 27 | 27 |
| `9a8566095b1f` | 0.0203 | 0.0215 | 1.0591 | claimed | 11 | 11 |
| `ae8763570b09` | 0.0149 | 0.0132 | 0.8859 | claimed | 7 | 7 |
| `b9a7ed7eb368` | 4.1109 | 4.1146 | 1.0009 | claimed | 31 | 31 |
| `c2bf494a61e0` | 5.5374 | 5.536 | 0.9997 | claimed | 37 | 37 |
| `c5809c3fdba1` | 0.0947 | 0.0944 | 0.9968 | claimed | 13 | 13 |
| `db6a741c723f` | 0.9823 | 0.9797 | 0.9974 | claimed | 20 | 20 |
| `dd3f89766a40` | 2.6258 | 2.6247 | 0.9996 | claimed | 24 | 24 |
| `dfc0cc9f9cf8` | 3.0865 | 3.0856 | 0.9997 | claimed | 34 | 34 |
| `e026f93c8241` | 0.013 | 0.0106 | - | unstable | 7 | 7 |
