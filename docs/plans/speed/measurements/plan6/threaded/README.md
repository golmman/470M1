# best-v1 — row

- Set: `best-v1.json` sha256 `202b225d57fec0826a58f6b8bf42b08e8a2e5a07f216196f71419485e861bd40`
- Cap 10 s, memory 192 MB, `N=1`, repeats 5
- Reference: `provari 0.5.0, with its network and model built in` sha256 `19816d03f5a700d029ecaa120e2d5e2bfeb6836965b30c7d20cb62ff27504fec`
- Candidate: sha256 `4a5d7e5bce9b407faf0739b7acf0cdf05f1d82f68322f6a524fdde26c198fcc1`
- Candidate threads (effective, from --json): `[8]`
- Guide: reference `model`, candidate `hand`
- Coverage: `11/24`; geomean: `0.9881`
- Bands (bench/decompose.py): short W `0.8642` (2 cells), long W `1.0191` (6 cells), long node ratio `1.0339`, long time per node `0.9859`

| Cell | Reference [s] | Candidate [s] | Factor | Status | Ref mate | Cand mate |
| --- | ---: | ---: | ---: | --- | ---: | ---: |
| `1051b3d28a27` | 1.6064 | 1.5481 | 0.9637 | claimed | 34 | 30 |
| `18985b7b1ff9` | 0.4485 | 0.4826 | 1.076 | claimed | 25 | 24 |
| `1afa6ba696a7` | 1.1672 | 1.1746 | 1.0063 | claimed | 33 | 37 |
| `1eb80b92f92c` | 0.0245 | 0.0185 | 0.7551 | claimed | 14 | 14 |
| `3004d09cef79` | 6.5323 | 5.5187 | - | unstable | 30 | 27 |
| `3f93a07c874f` | 0.1514 | 0.1433 | - | unstable | 21 | 21 |
| `4445f150cfad` | 0.0261 | 0.0266 | - | unstable | 14 | 14 |
| `4610032faa96` | 0.0734 | 0.0746 | - | unstable | 16 | 15 |
| `62e7209914b8` | 0.7476 | 0.7619 | - | unstable | 24 | 27 |
| `69b38a99ef0a` | 0.2131 | 0.2139 | 1.0038 | claimed | 18 | 16 |
| `889610a7f3d7` | 1.0927 | 1.086 | 0.9939 | claimed | 22 | 24 |
| `8ac94bdaadd9` | 1.825 | 2.3774 | - | unstable | 24 | 33 |
| `9c659792e468` | 3.7648 | 4.3891 | 1.1658 | claimed | 34 | 30 |
| `acb4a127c8c8` | 0.3257 | 0.3345 | - | unstable | 25 | 25 |
| `ae8763570b09` | 0.0131 | 0.0159 | - | unstable | 7 | 7 |
| `b9a7ed7eb368` | 1.3977 | 1.3951 | 0.9981 | claimed | 22 | 23 |
| `c5809c3fdba1` | 0.0547 | 0.0541 | 0.989 | claimed | 13 | 13 |
| `ca6a718431cc` | 4.4876 | 4.7288 | - | unstable | 29 | 32 |
| `core` | 0.3342 | 0.3243 | 0.9704 | claimed | 17 | 15 |
| `d5fc1d4aa522` | 4.9363 | 5.5414 | - | unstable | 30 | 30 |
| `dd3f89766a40` | 1.07 | 1.0685 | 0.9986 | claimed | 24 | 24 |
| `dfc0cc9f9cf8` | 1.611 | 1.5477 | - | unstable | 31 | 32 |
| `e026f93c8241` | 0.0136 | 0.013 | - | unstable | 7 | 7 |
| `faee216ab7f0` | 0.0173 | 0.0196 | - | unstable | 13 | 12 |
