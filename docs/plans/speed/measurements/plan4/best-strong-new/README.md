# best-v1 — row

- Set: `best-v1.json` sha256 `202b225d57fec0826a58f6b8bf42b08e8a2e5a07f216196f71419485e861bd40`
- Cap 10 s, memory 192 MB, `N=1`, repeats 5
- Reference: `provari 0.5.0, with its network and model built in` sha256 `19816d03f5a700d029ecaa120e2d5e2bfeb6836965b30c7d20cb62ff27504fec`
- Candidate: sha256 `0134336183e7b426a2587f9146ea93a0e6ebb9e86c16e201adcf259df8fd2c32`
- Candidate threads (effective, from --json): `[8]`
- Guide: reference `model`, candidate `hand`
- Coverage: `17/24`; geomean: `0.2404`
- Bands (bench/decompose.py): short W `0.315` (3 cells), long W `0.2205` (12 cells), long node ratio `1.0842`, long time per node `0.2037`

| Cell | Reference [s] | Candidate [s] | Factor | Status | Ref mate | Cand mate |
| --- | ---: | ---: | ---: | --- | ---: | ---: |
| `1051b3d28a27` | 8.9184 | 1.5757 | 0.1767 | claimed | 32 | 34 |
| `18985b7b1ff9` | 2.5068 | 0.4584 | 0.1829 | claimed | 23 | 23 |
| `1afa6ba696a7` | 5.4332 | 0.9094 | 0.1674 | claimed | 37 | 32 |
| `1eb80b92f92c` | 0.0538 | 0.0217 | - | unstable | 23 | 13 |
| `3004d09cef79` | 10.0338 | 4.6528 | - | censored | None | 25 |
| `3f93a07c874f` | 0.4241 | 0.1136 | 0.2679 | claimed | 18 | 18 |
| `4445f150cfad` | 0.1199 | 0.0265 | 0.221 | claimed | 15 | 14 |
| `4610032faa96` | 0.2081 | 0.0565 | 0.2715 | claimed | 17 | 16 |
| `62e7209914b8` | 1.8731 | 0.4706 | 0.2512 | claimed | 19 | 23 |
| `69b38a99ef0a` | 0.7086 | 0.146 | 0.206 | claimed | 21 | 16 |
| `889610a7f3d7` | 3.4742 | 0.69 | 0.1986 | claimed | 24 | 24 |
| `8ac94bdaadd9` | 6.8934 | 1.4498 | 0.2103 | claimed | 35 | 32 |
| `9c659792e468` | 10.0316 | 2.3026 | - | censored | None | 30 |
| `acb4a127c8c8` | 0.7219 | 0.2264 | 0.3136 | claimed | 28 | 25 |
| `ae8763570b09` | 0.0305 | 0.0149 | 0.4885 | claimed | 7 | 7 |
| `b9a7ed7eb368` | 4.3844 | 0.8679 | 0.198 | claimed | 31 | 25 |
| `c5809c3fdba1` | 0.1652 | 0.0478 | 0.2893 | claimed | 13 | 13 |
| `ca6a718431cc` | 10.026 | 2.862 | - | censored | None | 35 |
| `core` | 0.7172 | 0.2012 | 0.2805 | claimed | 15 | 13 |
| `d5fc1d4aa522` | 10.0394 | 2.5804 | - | censored | None | 31 |
| `dd3f89766a40` | 2.8106 | 0.6181 | 0.2199 | claimed | 24 | 29 |
| `dfc0cc9f9cf8` | 2.9623 | 0.8729 | 0.2947 | claimed | 32 | 30 |
| `e026f93c8241` | 0.0242 | 0.0111 | - | unstable | 7 | 7 |
| `faee216ab7f0` | 0.0608 | 0.0204 | - | unstable | 11 | 13 |
