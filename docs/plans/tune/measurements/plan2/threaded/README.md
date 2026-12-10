# best-v1 — row

- Set: `best-v1.json` sha256 `202b225d57fec0826a58f6b8bf42b08e8a2e5a07f216196f71419485e861bd40`
- Cap 10 s, memory 192 MB, `N=1`, repeats 5
- Reference: `provari 0.5.0, with its network and model built in` sha256 `3cd1a4ecf4aed82ca3b37f1e4a5af55d9457a0b1f4b44dfb8cb5abebe7118842`
- Candidate: sha256 `225d68bca22c05480c6078776f278f5e9c334b0ad1dd783f9e356adcfc33631f`
- Candidate threads (effective, from --json): `[8]`
- Guide: reference `model`, candidate `hand`
- Coverage: `12/24`; geomean: `0.9067`
- Bands (bench/decompose.py): short W `1.0241` (5 cells), long W `0.8` (4 cells), long node ratio `0.8051`, long time per node `0.9928`

| Cell | Reference [s] | Candidate [s] | Factor | Status | Ref mate | Cand mate |
| --- | ---: | ---: | ---: | --- | ---: | ---: |
| `1051b3d28a27` | 1.1486 | 0.8174 | 0.7116 | claimed | 36 | 33 |
| `18985b7b1ff9` | 0.297 | 0.2414 | - | unstable | 22 | 22 |
| `1afa6ba696a7` | 0.6687 | 0.4864 | 0.7274 | claimed | 35 | 34 |
| `1eb80b92f92c` | 0.0092 | 0.0092 | - | unstable | 15 | 14 |
| `3004d09cef79` | 2.1011 | 2.2765 | - | unstable | 26 | 28 |
| `3f93a07c874f` | 0.0577 | 0.0609 | - | unstable | 18 | 21 |
| `4445f150cfad` | 0.0165 | 0.0097 | - | unstable | 13 | 14 |
| `4610032faa96` | 0.0304 | 0.0302 | 0.9934 | claimed | 16 | 15 |
| `62e7209914b8` | 0.2513 | 0.2638 | 1.0497 | claimed | 28 | 21 |
| `69b38a99ef0a` | 0.0867 | 0.0741 | - | unstable | 17 | 19 |
| `889610a7f3d7` | 0.4648 | 0.3789 | 0.8152 | claimed | 26 | 24 |
| `8ac94bdaadd9` | 0.8056 | 0.8746 | - | unstable | 33 | 32 |
| `9c659792e468` | 1.5554 | 1.3553 | - | unstable | 27 | 33 |
| `acb4a127c8c8` | 0.1227 | 0.133 | - | unstable | 26 | 25 |
| `ae8763570b09` | 0.0058 | 0.006 | 1.0345 | claimed | 7 | 7 |
| `b9a7ed7eb368` | 0.5648 | 0.4808 | - | unstable | 24 | 31 |
| `c5809c3fdba1` | 0.0238 | 0.0209 | 0.8782 | claimed | 13 | 12 |
| `ca6a718431cc` | 1.6597 | 1.3947 | 0.8403 | claimed | 29 | 31 |
| `core` | 0.0938 | 0.1225 | 1.306 | claimed | 13 | 14 |
| `d5fc1d4aa522` | 1.6721 | 1.8111 | - | unstable | 35 | 30 |
| `dd3f89766a40` | 0.4377 | 0.3422 | 0.7818 | claimed | 24 | 25 |
| `dfc0cc9f9cf8` | 0.5083 | 0.4786 | 0.9416 | claimed | 30 | 37 |
| `e026f93c8241` | 0.0047 | 0.0046 | - | unstable | 7 | 7 |
| `faee216ab7f0` | 0.009 | 0.0086 | 0.9556 | claimed | 13 | 13 |
