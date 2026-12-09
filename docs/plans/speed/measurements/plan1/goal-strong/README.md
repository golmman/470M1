# goal-v1 — row

- Set: `goal-v1.json` sha256 `0129ff7c2f8d4ceebffda316985d8d99b3ae302ff66028293701572ab8516e9f`
- Cap 10 s, memory 192 MB, `N=1`, repeats 3
- Reference: `provari 0.5.0, with its network and model built in` sha256 `3cd1a4ecf4aed82ca3b37f1e4a5af55d9457a0b1f4b44dfb8cb5abebe7118842`
- Candidate: sha256 `657ec343b7a5eefcde2b152e0026b0448b98214cc8e8ea7d48005085027fa020`
- Candidate threads (effective, from --json): `[1]`
- Guide: reference `model`, candidate `hand`
- Coverage: `20/20`; geomean: `0.8866`
- Bands (bench/decompose.py): short W `0.7027` (7 cells), long W `1.0472` (11 cells), long node ratio `1.0804`, long time per node `0.9722`

| Cell | Reference [s] | Candidate [s] | Factor | Status | Ref mate | Cand mate |
| --- | ---: | ---: | ---: | --- | ---: | ---: |
| `1051b3d28a27` | 6.3179 | 6.5158 | 1.0313 | claimed | 32 | 37 |
| `18985b7b1ff9` | 1.7513 | 1.7967 | 1.0259 | claimed | 23 | 28 |
| `1afa6ba696a7` | 3.8782 | 3.4106 | 0.8794 | claimed | 37 | 37 |
| `1eb80b92f92c` | 0.0268 | 0.0194 | 0.7239 | claimed | 23 | 23 |
| `3f93a07c874f` | 0.2839 | 0.2198 | 0.7742 | claimed | 18 | 18 |
| `4445f150cfad` | 0.0651 | 0.0499 | 0.7665 | claimed | 15 | 13 |
| `4610032faa96` | 0.1269 | 0.1188 | 0.9362 | claimed | 17 | 17 |
| `61e7a0c5244b` | 1.1217 | 1.281 | 1.142 | claimed | 25 | 29 |
| `69b38a99ef0a` | 0.4967 | 0.4113 | 0.8281 | claimed | 21 | 17 |
| `889610a7f3d7` | 2.4577 | 2.8258 | 1.1498 | claimed | 24 | 31 |
| `8ac94bdaadd9` | 4.9201 | 3.1547 | 0.6412 | claimed | 35 | 27 |
| `9a8566095b1f` | 0.0216 | 0.0157 | 0.7269 | claimed | 11 | 11 |
| `ae8763570b09` | 0.0138 | 0.008 | 0.5797 | claimed | 7 | 7 |
| `b9a7ed7eb368` | 3.1187 | 3.7844 | 1.2135 | claimed | 31 | 31 |
| `c2bf494a61e0` | 4.5927 | 5.0382 | 1.097 | claimed | 36 | 37 |
| `c5809c3fdba1` | 0.0984 | 0.0833 | 0.8465 | claimed | 13 | 13 |
| `db6a741c723f` | 0.8832 | 0.9002 | 1.0192 | claimed | 19 | 20 |
| `dd3f89766a40` | 2.0212 | 2.4222 | 1.1984 | claimed | 24 | 24 |
| `dfc0cc9f9cf8` | 2.1465 | 2.7984 | 1.3037 | claimed | 32 | 34 |
| `e026f93c8241` | 0.0127 | 0.0058 | 0.4567 | claimed | 7 | 7 |
