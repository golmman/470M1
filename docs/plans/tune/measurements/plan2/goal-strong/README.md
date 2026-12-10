# goal-v1 — row

- Set: `goal-v1.json` sha256 `0129ff7c2f8d4ceebffda316985d8d99b3ae302ff66028293701572ab8516e9f`
- Cap 10 s, memory 192 MB, `N=1`, repeats 3
- Reference: `provari 0.5.0, with its network and model built in` sha256 `3cd1a4ecf4aed82ca3b37f1e4a5af55d9457a0b1f4b44dfb8cb5abebe7118842`
- Candidate: sha256 `225d68bca22c05480c6078776f278f5e9c334b0ad1dd783f9e356adcfc33631f`
- Candidate threads (effective, from --json): `[1]`
- Guide: reference `model`, candidate `hand`
- Coverage: `20/20`; geomean: `0.738`
- Bands (bench/decompose.py): short W `0.5757` (7 cells), long W `0.8414` (11 cells), long node ratio `0.8764`, long time per node `0.9622`

| Cell | Reference [s] | Candidate [s] | Factor | Status | Ref mate | Cand mate |
| --- | ---: | ---: | ---: | --- | ---: | ---: |
| `1051b3d28a27` | 6.4614 | 3.9073 | 0.6047 | claimed | 32 | 35 |
| `18985b7b1ff9` | 1.7547 | 1.5709 | 0.8953 | claimed | 23 | 26 |
| `1afa6ba696a7` | 3.8476 | 3.0216 | 0.7853 | claimed | 37 | 35 |
| `1eb80b92f92c` | 0.0268 | 0.0191 | 0.7127 | claimed | 23 | 23 |
| `3f93a07c874f` | 0.2856 | 0.2601 | 0.9107 | claimed | 18 | 18 |
| `4445f150cfad` | 0.0653 | 0.0245 | 0.3752 | claimed | 15 | 14 |
| `4610032faa96` | 0.1268 | 0.0955 | 0.7532 | claimed | 17 | 15 |
| `61e7a0c5244b` | 1.1098 | 0.914 | 0.8236 | claimed | 25 | 26 |
| `69b38a99ef0a` | 0.4947 | 0.3979 | 0.8043 | claimed | 21 | 16 |
| `889610a7f3d7` | 2.5325 | 1.9176 | 0.7572 | claimed | 24 | 27 |
| `8ac94bdaadd9` | 4.8628 | 4.6476 | 0.9557 | claimed | 35 | 37 |
| `9a8566095b1f` | 0.0213 | 0.013 | 0.6103 | claimed | 11 | 11 |
| `ae8763570b09` | 0.0138 | 0.0081 | 0.587 | claimed | 7 | 7 |
| `b9a7ed7eb368` | 3.1536 | 2.6979 | 0.8555 | claimed | 31 | 28 |
| `c2bf494a61e0` | 4.5587 | 4.9607 | 1.0882 | claimed | 36 | 34 |
| `c5809c3fdba1` | 0.0974 | 0.0617 | 0.6335 | claimed | 13 | 13 |
| `db6a741c723f` | 0.8741 | 0.7701 | 0.881 | claimed | 19 | 20 |
| `dd3f89766a40` | 1.9895 | 1.6149 | 0.8117 | claimed | 24 | 24 |
| `dfc0cc9f9cf8` | 2.085 | 1.8484 | 0.8865 | claimed | 32 | 31 |
| `e026f93c8241` | 0.012 | 0.0055 | 0.4583 | claimed | 7 | 7 |
