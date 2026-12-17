# best-v1 — row

- Set: `best-v1.json` sha256 `202b225d57fec0826a58f6b8bf42b08e8a2e5a07f216196f71419485e861bd40`
- Cap 10 s, memory 192 MB, `N=1`, repeats 5
- Reference: `provari 0.5.0, with its network and model built in` sha256 `19816d03f5a700d029ecaa120e2d5e2bfeb6836965b30c7d20cb62ff27504fec`
- Candidate: sha256 `0eb4443d7d81aac0bae4eea6c22f80116a9626653c3c628786a18a3b6a6a11a7`
- Candidate threads (effective, from --json): `[8]`
- Guide: reference `model`, candidate `hand`
- Coverage: `11/24`; geomean: `0.9539`
- Bands (bench/decompose.py): short W `0.9413` (2 cells), long W `0.9539` (7 cells), long node ratio `0.9917`, long time per node `0.9619`

| Cell | Reference [s] | Candidate [s] | Factor | Status | Ref mate | Cand mate |
| --- | ---: | ---: | ---: | --- | ---: | ---: |
| `1051b3d28a27` | 1.6676 | 1.7822 | 1.0687 | claimed | 35 | 39 |
| `18985b7b1ff9` | 0.6064 | 0.5522 | 0.9106 | claimed | 24 | 22 |
| `1afa6ba696a7` | 1.4343 | 1.3147 | - | unstable | 35 | 37 |
| `1eb80b92f92c` | 0.0256 | 0.0207 | - | unstable | 14 | 15 |
| `3004d09cef79` | 7.2851 | 6.6165 | 0.9082 | claimed | 27 | 27 |
| `3f93a07c874f` | 0.1554 | 0.1454 | - | unstable | 18 | 18 |
| `4445f150cfad` | 0.0243 | 0.0251 | 1.0329 | claimed | 14 | 14 |
| `4610032faa96` | 0.0893 | 0.0792 | - | unstable | 16 | 16 |
| `62e7209914b8` | 0.8235 | 0.8315 | 1.0097 | claimed | 29 | 21 |
| `69b38a99ef0a` | 0.2326 | 0.2148 | 0.9235 | claimed | 18 | 15 |
| `889610a7f3d7` | 1.2319 | 1.1147 | 0.9049 | claimed | 25 | 22 |
| `8ac94bdaadd9` | 2.8341 | 2.6653 | - | unstable | 33 | 34 |
| `9c659792e468` | 3.9902 | 4.0054 | 1.0038 | claimed | 34 | 32 |
| `acb4a127c8c8` | 0.3682 | 0.3945 | - | unstable | 25 | 30 |
| `ae8763570b09` | 0.0117 | 0.0142 | - | unstable | 7 | 7 |
| `b9a7ed7eb368` | 1.5432 | 1.5785 | - | unstable | 32 | 25 |
| `c5809c3fdba1` | 0.0646 | 0.054 | - | unstable | 13 | 13 |
| `ca6a718431cc` | 4.9159 | 4.7331 | - | unstable | 39 | 29 |
| `core` | 0.3439 | 0.3481 | 1.0122 | claimed | 17 | 15 |
| `d5fc1d4aa522` | 4.9696 | 5.1691 | - | unstable | 30 | 35 |
| `dd3f89766a40` | 1.1618 | 1.0303 | 0.8868 | claimed | 24 | 24 |
| `dfc0cc9f9cf8` | 1.7067 | 1.4352 | - | unstable | 31 | 29 |
| `e026f93c8241` | 0.0104 | 0.0105 | - | unstable | 7 | 7 |
| `faee216ab7f0` | 0.0232 | 0.0199 | 0.8578 | claimed | 13 | 13 |
