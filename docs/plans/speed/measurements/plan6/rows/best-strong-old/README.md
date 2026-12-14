# best-v1 — row

- Set: `best-v1.json` sha256 `202b225d57fec0826a58f6b8bf42b08e8a2e5a07f216196f71419485e861bd40`
- Cap 10 s, memory 192 MB, `N=1`, repeats 5
- Reference: `provari 0.5.0, with its network and model built in` sha256 `19816d03f5a700d029ecaa120e2d5e2bfeb6836965b30c7d20cb62ff27504fec`
- Candidate: sha256 `0134336183e7b426a2587f9146ea93a0e6ebb9e86c16e201adcf259df8fd2c32`
- Candidate threads (effective, from --json): `[8]`
- Guide: reference `model`, candidate `hand`
- Coverage: `15/24`; geomean: `0.2326`
- Bands (bench/decompose.py): short W `0.2628` (1 cells), long W `0.2237` (12 cells), long node ratio `1.1124`, long time per node `0.2011`

| Cell | Reference [s] | Candidate [s] | Factor | Status | Ref mate | Cand mate |
| --- | ---: | ---: | ---: | --- | ---: | ---: |
| `1051b3d28a27` | 8.9644 | 1.5227 | 0.1699 | claimed | 32 | 35 |
| `18985b7b1ff9` | 2.486 | 0.4549 | 0.183 | claimed | 23 | 22 |
| `1afa6ba696a7` | 5.4384 | 1.0114 | 0.186 | claimed | 37 | 37 |
| `1eb80b92f92c` | 0.061 | 0.0215 | - | unstable | 23 | 14 |
| `3004d09cef79` | 10.0322 | 3.7118 | - | censored | None | 28 |
| `3f93a07c874f` | 0.4295 | 0.1111 | 0.2587 | claimed | 18 | 21 |
| `4445f150cfad` | 0.1076 | 0.0307 | - | unstable | 15 | 14 |
| `4610032faa96` | 0.2071 | 0.0611 | 0.295 | claimed | 17 | 15 |
| `62e7209914b8` | 1.888 | 0.5039 | 0.2669 | claimed | 19 | 21 |
| `69b38a99ef0a` | 0.7092 | 0.1391 | 0.1961 | claimed | 21 | 21 |
| `889610a7f3d7` | 3.4652 | 0.6651 | 0.1919 | claimed | 24 | 24 |
| `8ac94bdaadd9` | 6.8819 | 1.5108 | 0.2195 | claimed | 35 | 31 |
| `9c659792e468` | 10.0392 | 2.2813 | - | censored | None | 28 |
| `acb4a127c8c8` | 0.7278 | 0.2384 | 0.3276 | claimed | 28 | 23 |
| `ae8763570b09` | 0.0324 | 0.0149 | - | unstable | 7 | 7 |
| `b9a7ed7eb368` | 4.4162 | 0.8756 | 0.1983 | claimed | 31 | 25 |
| `c5809c3fdba1` | 0.1602 | 0.0421 | 0.2628 | claimed | 13 | 13 |
| `ca6a718431cc` | 10.0287 | 2.7595 | - | censored | None | 33 |
| `core` | 0.7279 | 0.2034 | 0.2794 | claimed | 15 | 17 |
| `d5fc1d4aa522` | 10.0326 | 3.7252 | - | censored | None | 30 |
| `dd3f89766a40` | 2.8125 | 0.6204 | 0.2206 | claimed | 24 | 24 |
| `dfc0cc9f9cf8` | 2.9634 | 0.9108 | 0.3073 | claimed | 32 | 29 |
| `e026f93c8241` | 0.0289 | 0.0085 | - | unstable | 7 | 7 |
| `faee216ab7f0` | 0.0669 | 0.0184 | - | unstable | 11 | 13 |
