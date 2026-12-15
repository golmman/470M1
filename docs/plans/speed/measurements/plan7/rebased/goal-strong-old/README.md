# goal-v1 — row

- Set: `goal-v1.json` sha256 `0129ff7c2f8d4ceebffda316985d8d99b3ae302ff66028293701572ab8516e9f`
- Cap 10 s, memory 192 MB, `N=1`, repeats 3
- Reference: `provari 0.5.0, with its network and model built in` sha256 `19816d03f5a700d029ecaa120e2d5e2bfeb6836965b30c7d20cb62ff27504fec`
- Candidate: sha256 `4a5d7e5bce9b407faf0739b7acf0cdf05f1d82f68322f6a524fdde26c198fcc1`
- Candidate threads (effective, from --json): `[1]`
- Guide: reference `model`, candidate `hand`
- Coverage: `17/20`; geomean: `0.7464`
- Bands (bench/decompose.py): short W `0.5093` (4 cells), long W `0.835` (12 cells), long node ratio `0.878`, long time per node `0.9595`

| Cell | Reference [s] | Candidate [s] | Factor | Status | Ref mate | Cand mate |
| --- | ---: | ---: | ---: | --- | ---: | ---: |
| `1051b3d28a27` | 8.9656 | 5.4802 | 0.6112 | claimed | 32 | 35 |
| `18985b7b1ff9` | 2.4785 | 2.2091 | 0.8913 | claimed | 23 | 26 |
| `1afa6ba696a7` | 5.4403 | 4.2284 | 0.7772 | claimed | 37 | 35 |
| `1eb80b92f92c` | 0.0387 | 0.0238 | - | unstable | 23 | 23 |
| `3f93a07c874f` | 0.4081 | 0.3657 | 0.8961 | claimed | 18 | 18 |
| `4445f150cfad` | 0.0939 | 0.0314 | 0.3344 | claimed | 15 | 14 |
| `4610032faa96` | 0.1812 | 0.1374 | 0.7583 | claimed | 17 | 15 |
| `61e7a0c5244b` | 1.584 | 1.2923 | 0.8158 | claimed | 25 | 26 |
| `69b38a99ef0a` | 0.7042 | 0.561 | 0.7966 | claimed | 21 | 16 |
| `889610a7f3d7` | 3.4607 | 2.641 | 0.7631 | claimed | 24 | 27 |
| `8ac94bdaadd9` | 6.8806 | 6.526 | 0.9485 | claimed | 35 | 37 |
| `9a8566095b1f` | 0.0316 | 0.0171 | - | unstable | 11 | 11 |
| `ae8763570b09` | 0.0213 | 0.0095 | 0.446 | claimed | 7 | 7 |
| `b9a7ed7eb368` | 4.3803 | 3.6704 | 0.8379 | claimed | 31 | 28 |
| `c2bf494a61e0` | 6.408 | 7.0719 | 1.1036 | claimed | 36 | 34 |
| `c5809c3fdba1` | 0.1402 | 0.0834 | 0.5949 | claimed | 13 | 13 |
| `db6a741c723f` | 1.2372 | 1.0871 | 0.8787 | claimed | 19 | 20 |
| `dd3f89766a40` | 2.8114 | 2.2643 | 0.8054 | claimed | 24 | 24 |
| `dfc0cc9f9cf8` | 2.9665 | 2.6131 | 0.8809 | claimed | 32 | 31 |
| `e026f93c8241` | 0.0195 | 0.0068 | - | unstable | 7 | 7 |
