# goal-v1 — row

- Set: `goal-v1.json` sha256 `0129ff7c2f8d4ceebffda316985d8d99b3ae302ff66028293701572ab8516e9f`
- Cap 10 s, memory 192 MB, `N=1`, repeats 3
- Reference: `provari 0.5.0, with its network and model built in` sha256 `19816d03f5a700d029ecaa120e2d5e2bfeb6836965b30c7d20cb62ff27504fec`
- Candidate: sha256 `4a5d7e5bce9b407faf0739b7acf0cdf05f1d82f68322f6a524fdde26c198fcc1`
- Candidate threads (effective, from --json): `[1]`
- Guide: reference `model`, candidate `hand`
- Coverage: `18/20`; geomean: `0.7345`
- Bands (bench/decompose.py): short W `0.5172` (5 cells), long W `0.835` (12 cells), long node ratio `0.878`, long time per node `0.9594`

| Cell | Reference [s] | Candidate [s] | Factor | Status | Ref mate | Cand mate |
| --- | ---: | ---: | ---: | --- | ---: | ---: |
| `1051b3d28a27` | 8.9415 | 5.4596 | 0.6106 | claimed | 32 | 35 |
| `18985b7b1ff9` | 2.4794 | 2.2111 | 0.8918 | claimed | 23 | 26 |
| `1afa6ba696a7` | 5.4384 | 4.2329 | 0.7783 | claimed | 37 | 35 |
| `1eb80b92f92c` | 0.039 | 0.0239 | - | unstable | 23 | 23 |
| `3f93a07c874f` | 0.4005 | 0.365 | 0.9114 | claimed | 18 | 18 |
| `4445f150cfad` | 0.0941 | 0.0312 | 0.3316 | claimed | 15 | 14 |
| `4610032faa96` | 0.181 | 0.1385 | 0.7652 | claimed | 17 | 15 |
| `61e7a0c5244b` | 1.5825 | 1.2885 | 0.8142 | claimed | 25 | 26 |
| `69b38a99ef0a` | 0.704 | 0.5603 | 0.7959 | claimed | 21 | 16 |
| `889610a7f3d7` | 3.4581 | 2.6391 | 0.7632 | claimed | 24 | 27 |
| `8ac94bdaadd9` | 6.8884 | 6.5187 | 0.9463 | claimed | 35 | 37 |
| `9a8566095b1f` | 0.0315 | 0.0171 | 0.5429 | claimed | 11 | 11 |
| `ae8763570b09` | 0.021 | 0.0094 | 0.4476 | claimed | 7 | 7 |
| `b9a7ed7eb368` | 4.386 | 3.6931 | 0.842 | claimed | 31 | 28 |
| `c2bf494a61e0` | 6.3821 | 7.0381 | 1.1028 | claimed | 36 | 34 |
| `c5809c3fdba1` | 0.1378 | 0.0827 | 0.6001 | claimed | 13 | 13 |
| `db6a741c723f` | 1.2388 | 1.086 | 0.8767 | claimed | 19 | 20 |
| `dd3f89766a40` | 2.8067 | 2.2544 | 0.8032 | claimed | 24 | 24 |
| `dfc0cc9f9cf8` | 2.9485 | 2.61 | 0.8852 | claimed | 32 | 31 |
| `e026f93c8241` | 0.0195 | 0.0065 | - | unstable | 7 | 7 |
