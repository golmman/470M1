# best-v1 — row

- Set: `best-v1.json` sha256 `202b225d57fec0826a58f6b8bf42b08e8a2e5a07f216196f71419485e861bd40`
- Cap 10 s, memory 192 MB, `N=1`, repeats 5
- Reference: `provari 0.5.0, with its network and model built in` sha256 `19816d03f5a700d029ecaa120e2d5e2bfeb6836965b30c7d20cb62ff27504fec`
- Candidate: sha256 `4a5d7e5bce9b407faf0739b7acf0cdf05f1d82f68322f6a524fdde26c198fcc1`
- Candidate threads (effective, from --json): `[8]`
- Guide: reference `model`, candidate `hand`
- Coverage: `17/24`; geomean: `0.2354`
- Bands (bench/decompose.py): short W `0.2636` (3 cells), long W `0.222` (12 cells), long node ratio `1.1126`, long time per node `0.1999`

| Cell | Reference [s] | Candidate [s] | Factor | Status | Ref mate | Cand mate |
| --- | ---: | ---: | ---: | --- | ---: | ---: |
| `1051b3d28a27` | 8.9532 | 1.7934 | 0.2003 | claimed | 32 | 30 |
| `18985b7b1ff9` | 2.4883 | 0.4399 | 0.1768 | claimed | 23 | 22 |
| `1afa6ba696a7` | 5.4381 | 0.9691 | 0.1782 | claimed | 37 | 33 |
| `1eb80b92f92c` | 0.062 | 0.0216 | - | unstable | 23 | 14 |
| `3004d09cef79` | 10.0301 | 3.8749 | - | censored | None | 25 |
| `3f93a07c874f` | 0.416 | 0.1045 | 0.2512 | claimed | 18 | 21 |
| `4445f150cfad` | 0.1223 | 0.0249 | 0.2036 | claimed | 15 | 14 |
| `4610032faa96` | 0.2059 | 0.0655 | 0.3181 | claimed | 17 | 16 |
| `62e7209914b8` | 1.8839 | 0.4991 | 0.2649 | claimed | 19 | 24 |
| `69b38a99ef0a` | 0.7272 | 0.1354 | 0.1862 | claimed | 21 | 16 |
| `889610a7f3d7` | 3.4693 | 0.7041 | 0.203 | claimed | 24 | 22 |
| `8ac94bdaadd9` | 6.8858 | 1.2405 | 0.1802 | claimed | 35 | 28 |
| `9c659792e468` | 10.032 | 2.5248 | - | censored | None | 31 |
| `acb4a127c8c8` | 0.7212 | 0.2282 | 0.3164 | claimed | 28 | 25 |
| `ae8763570b09` | 0.0382 | 0.0126 | 0.3298 | claimed | 7 | 7 |
| `b9a7ed7eb368` | 4.3932 | 0.8958 | 0.2039 | claimed | 31 | 26 |
| `c5809c3fdba1` | 0.157 | 0.0428 | 0.2726 | claimed | 13 | 13 |
| `ca6a718431cc` | 10.0305 | 2.7743 | - | censored | None | 30 |
| `core` | 0.7193 | 0.209 | 0.2906 | claimed | 15 | 15 |
| `d5fc1d4aa522` | 10.0309 | 2.777 | - | censored | None | 32 |
| `dd3f89766a40` | 2.8175 | 0.607 | 0.2154 | claimed | 24 | 22 |
| `dfc0cc9f9cf8` | 2.9681 | 0.9255 | 0.3118 | claimed | 32 | 31 |
| `e026f93c8241` | 0.0231 | 0.0096 | - | unstable | 7 | 7 |
| `faee216ab7f0` | 0.0543 | 0.0194 | - | unstable | 11 | 11 |
