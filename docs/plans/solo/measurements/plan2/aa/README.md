# goal-v1 — row

- Set: `goal-v1.json` sha256 `0129ff7c2f8d4ceebffda316985d8d99b3ae302ff66028293701572ab8516e9f`
- Cap 10 s, memory 192 MB, `N=1`, repeats 5
- Reference: `provari 0.5.0, with its network and model built in` sha256 `3cd1a4ecf4aed82ca3b37f1e4a5af55d9457a0b1f4b44dfb8cb5abebe7118842`
- Candidate: sha256 `64012768fe2cf9727ba0bd4168bcb8fe33be896dd613138df5825699727c5189`
- Candidate threads (effective, from --json): `[1]`
- Guide: reference `model`, candidate `hand`
- Coverage: `20/20`; geomean: `0.9942`
- Bands (bench/decompose.py): short W `0.9862` (7 cells), long W `0.9978` (11 cells), long node ratio `1.0`, long time per node `0.9977`

| Cell | Reference [s] | Candidate [s] | Factor | Status | Ref mate | Cand mate |
| --- | ---: | ---: | ---: | --- | ---: | ---: |
| `1051b3d28a27` | 7.5651 | 7.5975 | 1.0043 | claimed | 37 | 37 |
| `18985b7b1ff9` | 2.1014 | 2.0893 | 0.9942 | claimed | 28 | 28 |
| `1afa6ba696a7` | 3.988 | 3.964 | 0.994 | claimed | 37 | 37 |
| `1eb80b92f92c` | 0.0272 | 0.0275 | 1.011 | claimed | 23 | 23 |
| `3f93a07c874f` | 0.2474 | 0.2477 | 1.0012 | claimed | 18 | 18 |
| `4445f150cfad` | 0.0616 | 0.0613 | 0.9951 | claimed | 13 | 13 |
| `4610032faa96` | 0.1305 | 0.1305 | 1.0 | claimed | 17 | 17 |
| `61e7a0c5244b` | 1.4792 | 1.48 | 1.0005 | claimed | 29 | 29 |
| `69b38a99ef0a` | 0.4712 | 0.4737 | 1.0053 | claimed | 17 | 17 |
| `889610a7f3d7` | 3.2495 | 3.254 | 1.0014 | claimed | 31 | 31 |
| `8ac94bdaadd9` | 3.6702 | 3.6536 | 0.9955 | claimed | 27 | 27 |
| `9a8566095b1f` | 0.0221 | 0.0229 | 1.0362 | claimed | 11 | 11 |
| `ae8763570b09` | 0.0147 | 0.0141 | 0.9592 | claimed | 7 | 7 |
| `b9a7ed7eb368` | 4.3103 | 4.2922 | 0.9958 | claimed | 31 | 31 |
| `c2bf494a61e0` | 5.7764 | 5.7803 | 1.0007 | claimed | 37 | 37 |
| `c5809c3fdba1` | 0.0982 | 0.098 | 0.998 | claimed | 13 | 13 |
| `db6a741c723f` | 1.0246 | 1.0265 | 1.0019 | claimed | 20 | 20 |
| `dd3f89766a40` | 2.757 | 2.7401 | 0.9939 | claimed | 24 | 24 |
| `dfc0cc9f9cf8` | 3.2363 | 3.215 | 0.9934 | claimed | 34 | 34 |
| `e026f93c8241` | 0.0132 | 0.012 | 0.9091 | claimed | 7 | 7 |
