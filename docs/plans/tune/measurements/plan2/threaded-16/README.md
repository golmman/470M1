# best-v1 — row

- Set: `best-v1.json` sha256 `202b225d57fec0826a58f6b8bf42b08e8a2e5a07f216196f71419485e861bd40`
- Cap 10 s, memory 192 MB, `N=1`, repeats 5
- Reference: `provari 0.5.0, with its network and model built in` sha256 `3cd1a4ecf4aed82ca3b37f1e4a5af55d9457a0b1f4b44dfb8cb5abebe7118842`
- Candidate: sha256 `7f30ec19f4b3fe33e109a37adc9cce2a9dfab447a3e1daf5b1efa495c7dc7097`
- Candidate threads (effective, from --json): `[8]`
- Guide: reference `model`, candidate `hand`
- Coverage: `11/24`; geomean: `0.7909`
- Bands (bench/decompose.py): short W `0.8435` (5 cells), long W `0.8532` (2 cells), long node ratio `0.8565`, long time per node `0.994`

| Cell | Reference [s] | Candidate [s] | Factor | Status | Ref mate | Cand mate |
| --- | ---: | ---: | ---: | --- | ---: | ---: |
| `1051b3d28a27` | 1.1337 | 0.6043 | - | unstable | 28 | 34 |
| `18985b7b1ff9` | 0.2795 | 0.1778 | 0.6361 | claimed | 23 | 21 |
| `1afa6ba696a7` | 0.6526 | 0.4044 | - | unstable | 34 | 35 |
| `1eb80b92f92c` | 0.0087 | 0.0088 | 1.0115 | claimed | 14 | 14 |
| `3004d09cef79` | 2.1181 | 1.6097 | - | unstable | 25 | 32 |
| `3f93a07c874f` | 0.0536 | 0.0862 | - | unstable | 18 | 22 |
| `4445f150cfad` | 0.0171 | 0.0199 | - | unstable | 14 | 13 |
| `4610032faa96` | 0.0257 | 0.0316 | - | unstable | 15 | 16 |
| `62e7209914b8` | 0.2497 | 0.197 | 0.7889 | claimed | 21 | 19 |
| `69b38a99ef0a` | 0.0839 | 0.0608 | 0.7247 | claimed | 20 | 18 |
| `889610a7f3d7` | 0.4984 | 0.2853 | 0.5724 | claimed | 27 | 24 |
| `8ac94bdaadd9` | 0.8562 | 0.5381 | - | unstable | 27 | 23 |
| `9c659792e468` | 1.5195 | 1.4003 | 0.9216 | claimed | 29 | 30 |
| `acb4a127c8c8` | 0.113 | 0.1634 | - | unstable | 22 | 25 |
| `ae8763570b09` | 0.0057 | 0.0067 | - | unstable | 7 | 7 |
| `b9a7ed7eb368` | 0.5441 | 0.4298 | 0.7899 | claimed | 25 | 29 |
| `c5809c3fdba1` | 0.0243 | 0.0165 | 0.679 | claimed | 13 | 13 |
| `ca6a718431cc` | 1.64 | 0.863 | - | unstable | 30 | 24 |
| `core` | 0.0872 | 0.0824 | 0.945 | claimed | 14 | 15 |
| `d5fc1d4aa522` | 1.729 | 0.8297 | - | unstable | 35 | 30 |
| `dd3f89766a40` | 0.4328 | 0.2573 | - | unstable | 24 | 24 |
| `dfc0cc9f9cf8` | 0.4944 | 0.4192 | 0.8479 | claimed | 31 | 31 |
| `e026f93c8241` | 0.0044 | 0.0045 | - | unstable | 7 | 7 |
| `faee216ab7f0` | 0.0087 | 0.0079 | 0.908 | claimed | 13 | 13 |
