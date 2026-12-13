# best-v1 — row

- Set: `best-v1.json` sha256 `202b225d57fec0826a58f6b8bf42b08e8a2e5a07f216196f71419485e861bd40`
- Cap 10 s, memory 192 MB, `N=1`, repeats 5
- Reference: `provari 0.5.0, with its network and model built in` sha256 `19816d03f5a700d029ecaa120e2d5e2bfeb6836965b30c7d20cb62ff27504fec`
- Candidate: sha256 `f803b6aa76ef9e44aa88739973d52d76147450ae9365acf1e1ae98bf98c2d8a2`
- Candidate threads (effective, from --json): `[8]`
- Guide: reference `model`, candidate `hand`
- Coverage: `15/24`; geomean: `0.2471`
- Bands (bench/decompose.py): short W `0.3188` (2 cells), long W `0.2365` (12 cells), long node ratio `1.0999`, long time per node `0.215`

| Cell | Reference [s] | Candidate [s] | Factor | Status | Ref mate | Cand mate |
| --- | ---: | ---: | ---: | --- | ---: | ---: |
| `1051b3d28a27` | 8.9493 | 1.7359 | 0.194 | claimed | 32 | 36 |
| `18985b7b1ff9` | 2.4948 | 0.4803 | 0.1925 | claimed | 23 | 23 |
| `1afa6ba696a7` | 5.4384 | 1.0109 | 0.1859 | claimed | 37 | 34 |
| `1eb80b92f92c` | 0.0631 | 0.024 | - | unstable | 23 | 14 |
| `3004d09cef79` | 10.0315 | 4.546 | - | censored | None | 25 |
| `3f93a07c874f` | 0.4144 | 0.1044 | 0.2519 | claimed | 18 | 21 |
| `4445f150cfad` | 0.1239 | 0.0265 | - | unstable | 15 | 14 |
| `4610032faa96` | 0.1968 | 0.0693 | 0.3521 | claimed | 17 | 17 |
| `62e7209914b8` | 1.8706 | 0.5271 | 0.2818 | claimed | 19 | 21 |
| `69b38a99ef0a` | 0.7118 | 0.1528 | 0.2147 | claimed | 21 | 16 |
| `889610a7f3d7` | 3.4706 | 0.7236 | 0.2085 | claimed | 24 | 24 |
| `8ac94bdaadd9` | 6.8712 | 1.723 | 0.2508 | claimed | 35 | 31 |
| `9c659792e468` | 10.0348 | 2.662 | - | censored | None | 28 |
| `acb4a127c8c8` | 0.7205 | 0.2208 | 0.3065 | claimed | 28 | 25 |
| `ae8763570b09` | 0.0311 | 0.0126 | - | unstable | 7 | 7 |
| `b9a7ed7eb368` | 4.4004 | 0.9074 | 0.2062 | claimed | 31 | 23 |
| `c5809c3fdba1` | 0.1684 | 0.0486 | 0.2886 | claimed | 13 | 13 |
| `ca6a718431cc` | 10.0336 | 2.8693 | - | censored | None | 33 |
| `core` | 0.7158 | 0.2235 | 0.3122 | claimed | 15 | 16 |
| `d5fc1d4aa522` | 10.0322 | 2.4912 | - | censored | None | 35 |
| `dd3f89766a40` | 2.8155 | 0.6276 | 0.2229 | claimed | 24 | 24 |
| `dfc0cc9f9cf8` | 2.9679 | 0.9408 | 0.317 | claimed | 32 | 31 |
| `e026f93c8241` | 0.029 | 0.0101 | - | unstable | 7 | 7 |
| `faee216ab7f0` | 0.0563 | 0.0205 | - | unstable | 11 | 13 |
