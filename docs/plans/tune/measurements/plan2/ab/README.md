# goal-v1 — row

- Set: `goal-v1.json` sha256 `0129ff7c2f8d4ceebffda316985d8d99b3ae302ff66028293701572ab8516e9f`
- Cap 10 s, memory 192 MB, `N=1`, repeats 5
- Cell repeats (override --repeats): `1eb80b92f92c=20`, `4445f150cfad=20`, `4610032faa96=20`, `9a8566095b1f=20`, `ae8763570b09=20`, `c5809c3fdba1=20`, `e026f93c8241=20`
- Reference: `provari 0.5.0, with its network and model built in` sha256 `3cd1a4ecf4aed82ca3b37f1e4a5af55d9457a0b1f4b44dfb8cb5abebe7118842`
- Candidate: sha256 `225d68bca22c05480c6078776f278f5e9c334b0ad1dd783f9e356adcfc33631f`
- Candidate threads (effective, from --json): `[1]`
- Guide: reference `model`, candidate `hand`
- Coverage: `18/20`; geomean: `0.8115`
- Bands (bench/decompose.py): short W `0.7549` (5 cells), long W `0.7988` (11 cells), long node ratio `0.8112`, long time per node `0.9839`

| Cell | Reference [s] | Candidate [s] | Factor | Status | Ref mate | Cand mate |
| --- | ---: | ---: | ---: | --- | ---: | ---: |
| `1051b3d28a27` | 6.6277 | 3.9421 | 0.5948 | claimed | 37 | 35 |
| `18985b7b1ff9` | 1.8225 | 1.5796 | 0.8667 | claimed | 28 | 26 |
| `1afa6ba696a7` | 3.542 | 3.1012 | 0.8756 | claimed | 37 | 35 |
| `1eb80b92f92c` | 0.0203 | 0.0195 | 0.9606 | claimed | 23 | 23 |
| `3f93a07c874f` | 0.2269 | 0.2685 | 1.1833 | claimed | 18 | 18 |
| `4445f150cfad` | 0.051 | 0.0242 | 0.4745 | claimed | 13 | 14 |
| `4610032faa96` | 0.1195 | 0.0953 | 0.7975 | claimed | 17 | 15 |
| `61e7a0c5244b` | 1.2985 | 0.9349 | 0.72 | claimed | 29 | 26 |
| `69b38a99ef0a` | 0.4402 | 0.4179 | 0.9493 | claimed | 17 | 16 |
| `889610a7f3d7` | 2.8959 | 1.9262 | 0.6651 | claimed | 31 | 27 |
| `8ac94bdaadd9` | 3.1907 | 4.6986 | 1.4726 | claimed | 27 | 37 |
| `9a8566095b1f` | 0.0148 | 0.0136 | 0.9189 | claimed | 11 | 11 |
| `ae8763570b09` | 0.0073 | 0.0076 | - | unstable | 7 | 7 |
| `b9a7ed7eb368` | 3.8401 | 2.6589 | 0.6924 | claimed | 31 | 28 |
| `c2bf494a61e0` | 5.1324 | 5.1145 | 0.9965 | claimed | 37 | 34 |
| `c5809c3fdba1` | 0.0867 | 0.0637 | 0.7347 | claimed | 13 | 13 |
| `db6a741c723f` | 0.9222 | 0.7869 | 0.8533 | claimed | 20 | 20 |
| `dd3f89766a40` | 2.4433 | 1.6457 | 0.6736 | claimed | 24 | 24 |
| `dfc0cc9f9cf8` | 2.8339 | 1.8966 | 0.6693 | claimed | 34 | 31 |
| `e026f93c8241` | 0.0052 | 0.0052 | - | unstable | 7 | 7 |
