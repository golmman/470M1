# best-v1 — row

- Set: `best-v1.json` sha256 `202b225d57fec0826a58f6b8bf42b08e8a2e5a07f216196f71419485e861bd40`
- Cap 10 s, memory 192 MB, `N=1`, repeats 5
- Reference: `provari 0.5.0, with its network and model built in` sha256 `19816d03f5a700d029ecaa120e2d5e2bfeb6836965b30c7d20cb62ff27504fec`
- Candidate: sha256 `0134336183e7b426a2587f9146ea93a0e6ebb9e86c16e201adcf259df8fd2c32`
- Candidate threads (effective, from --json): `[8]`
- Guide: reference `model`, candidate `hand`
- Coverage: `13/24`; geomean: `0.9137`
- Bands (bench/decompose.py): short W `0.9655` (1 cells), long W `0.9178` (9 cells), long node ratio `0.9838`, long time per node `0.9316`

| Cell | Reference [s] | Candidate [s] | Factor | Status | Ref mate | Cand mate |
| --- | ---: | ---: | ---: | --- | ---: | ---: |
| `1051b3d28a27` | 1.7001 | 1.6 | 0.9411 | claimed | 36 | 29 |
| `18985b7b1ff9` | 0.5052 | 0.4607 | 0.9119 | claimed | 25 | 27 |
| `1afa6ba696a7` | 1.2162 | 1.0821 | - | unstable | 35 | 34 |
| `1eb80b92f92c` | 0.0249 | 0.0201 | - | unstable | 13 | 13 |
| `3004d09cef79` | 6.6082 | 5.8358 | 0.8831 | claimed | 28 | 28 |
| `3f93a07c874f` | 0.1501 | 0.1469 | - | unstable | 18 | 21 |
| `4445f150cfad` | 0.0261 | 0.0252 | 0.9655 | claimed | 14 | 14 |
| `4610032faa96` | 0.0833 | 0.0749 | - | unstable | 16 | 15 |
| `62e7209914b8` | 0.7516 | 0.7081 | 0.9421 | claimed | 19 | 20 |
| `69b38a99ef0a` | 0.2123 | 0.2112 | 0.9948 | claimed | 16 | 18 |
| `889610a7f3d7` | 1.175 | 1.1183 | 0.9517 | claimed | 24 | 24 |
| `8ac94bdaadd9` | 2.732 | 2.1334 | 0.7809 | claimed | 31 | 30 |
| `9c659792e468` | 4.3088 | 4.0645 | - | unstable | 35 | 30 |
| `acb4a127c8c8` | 0.4238 | 0.3389 | 0.7997 | claimed | 25 | 25 |
| `ae8763570b09` | 0.0115 | 0.0166 | - | unstable | 7 | 7 |
| `b9a7ed7eb368` | 1.6055 | 1.4561 | 0.9069 | claimed | 25 | 26 |
| `c5809c3fdba1` | 0.064 | 0.0535 | - | unstable | 13 | 13 |
| `ca6a718431cc` | 4.7363 | 4.8473 | 1.0234 | claimed | 33 | 29 |
| `core` | 0.3825 | 0.3333 | 0.8714 | claimed | 16 | 17 |
| `d5fc1d4aa522` | 6.5566 | 5.7985 | - | unstable | 32 | 33 |
| `dd3f89766a40` | 1.1248 | 1.055 | 0.9379 | claimed | 23 | 24 |
| `dfc0cc9f9cf8` | 1.5723 | 1.5327 | - | unstable | 30 | 31 |
| `e026f93c8241` | 0.0111 | 0.0149 | - | unstable | 7 | 7 |
| `faee216ab7f0` | 0.0213 | 0.0196 | - | unstable | 13 | 13 |
