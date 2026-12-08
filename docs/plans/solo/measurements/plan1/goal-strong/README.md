# goal-v1 — row

- Set: `goal-v1.json` sha256 `0129ff7c2f8d4ceebffda316985d8d99b3ae302ff66028293701572ab8516e9f`
- Cap 10 s, memory 192 MB, `N=1`, repeats 3
- Reference: `provari 0.5.0, with its network and model built in` sha256 `3cd1a4ecf4aed82ca3b37f1e4a5af55d9457a0b1f4b44dfb8cb5abebe7118842`
- Candidate: sha256 `64012768fe2cf9727ba0bd4168bcb8fe33be896dd613138df5825699727c5189`
- Candidate threads (effective, from --json): `[1]`
- Guide: reference `model`, candidate `hand`
- Coverage: `20/20`; geomean: `1.0837`
- Bands (bench/decompose.py): short W `1.03` (7 cells), long W `1.1407` (12 cells), long node ratio `1.0628`, long time per node `1.0738`

| Cell | Reference [s] | Candidate [s] | Factor | Status | Ref mate | Cand mate |
| --- | ---: | ---: | ---: | --- | ---: | ---: |
| `1051b3d28a27` | 6.7261 | 7.5949 | 1.1292 | claimed | 32 | 37 |
| `18985b7b1ff9` | 1.8575 | 2.1211 | 1.1419 | claimed | 23 | 28 |
| `1afa6ba696a7` | 4.0889 | 4.013 | 0.9814 | claimed | 37 | 37 |
| `1eb80b92f92c` | 0.0259 | 0.0267 | 1.0309 | claimed | 23 | 23 |
| `3f93a07c874f` | 0.2986 | 0.2499 | 0.8369 | claimed | 18 | 18 |
| `4445f150cfad` | 0.0664 | 0.0619 | 0.9322 | claimed | 15 | 13 |
| `4610032faa96` | 0.1321 | 0.132 | 0.9992 | claimed | 17 | 17 |
| `61e7a0c5244b` | 1.1926 | 1.5075 | 1.264 | claimed | 25 | 29 |
| `69b38a99ef0a` | 0.5269 | 0.4795 | 0.91 | claimed | 21 | 17 |
| `889610a7f3d7` | 2.6176 | 3.3141 | 1.2661 | claimed | 24 | 31 |
| `8ac94bdaadd9` | 5.2312 | 3.7331 | 0.7136 | claimed | 35 | 27 |
| `9a8566095b1f` | 0.0206 | 0.0223 | 1.0825 | claimed | 11 | 11 |
| `ae8763570b09` | 0.0132 | 0.0144 | 1.0909 | claimed | 7 | 7 |
| `b9a7ed7eb368` | 3.3302 | 4.4366 | 1.3322 | claimed | 31 | 31 |
| `c2bf494a61e0` | 4.8644 | 5.961 | 1.2254 | claimed | 36 | 37 |
| `c5809c3fdba1` | 0.1018 | 0.101 | 0.9921 | claimed | 13 | 13 |
| `db6a741c723f` | 0.9283 | 1.0594 | 1.1412 | claimed | 19 | 20 |
| `dd3f89766a40` | 2.1332 | 2.8199 | 1.3219 | claimed | 24 | 24 |
| `dfc0cc9f9cf8` | 2.2248 | 3.3331 | 1.4982 | claimed | 32 | 34 |
| `e026f93c8241` | 0.0118 | 0.0129 | 1.0932 | claimed | 7 | 7 |
