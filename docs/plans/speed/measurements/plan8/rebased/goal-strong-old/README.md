# goal-v1 — row

- Set: `goal-v1.json` sha256 `0129ff7c2f8d4ceebffda316985d8d99b3ae302ff66028293701572ab8516e9f`
- Cap 10 s, memory 192 MB, `N=1`, repeats 3
- Reference: `provari 0.5.0, with its network and model built in` sha256 `19816d03f5a700d029ecaa120e2d5e2bfeb6836965b30c7d20cb62ff27504fec`
- Candidate: sha256 `065cf6d2cd0b760e55fd097ad011c12242e9bd073bf87c3418a41f125f9fb042`
- Candidate threads (effective, from --json): `[1]`
- Guide: reference `model`, candidate `hand`
- Coverage: `17/20`; geomean: `0.7904`
- Bands (bench/decompose.py): short W `0.5394` (4 cells), long W `0.885` (12 cells), long node ratio `0.878`, long time per node `1.0156`

| Cell | Reference [s] | Candidate [s] | Factor | Status | Ref mate | Cand mate |
| --- | ---: | ---: | ---: | --- | ---: | ---: |
| `1051b3d28a27` | 8.9928 | 5.8517 | 0.6507 | claimed | 32 | 35 |
| `18985b7b1ff9` | 2.5004 | 2.3569 | 0.9426 | claimed | 23 | 26 |
| `1afa6ba696a7` | 5.4634 | 4.5178 | 0.8269 | claimed | 37 | 35 |
| `1eb80b92f92c` | 0.0387 | 0.0239 | - | unstable | 23 | 23 |
| `3f93a07c874f` | 0.4086 | 0.3838 | 0.9393 | claimed | 18 | 18 |
| `4445f150cfad` | 0.0935 | 0.0326 | 0.3487 | claimed | 15 | 14 |
| `4610032faa96` | 0.1797 | 0.1461 | 0.813 | claimed | 17 | 15 |
| `61e7a0c5244b` | 1.5859 | 1.3705 | 0.8642 | claimed | 25 | 26 |
| `69b38a99ef0a` | 0.7027 | 0.5972 | 0.8499 | claimed | 21 | 16 |
| `889610a7f3d7` | 3.475 | 2.7927 | 0.8037 | claimed | 24 | 27 |
| `8ac94bdaadd9` | 6.9133 | 6.9641 | 1.0073 | claimed | 35 | 37 |
| `9a8566095b1f` | 0.0307 | 0.0178 | - | unstable | 11 | 11 |
| `ae8763570b09` | 0.0208 | 0.0097 | 0.4663 | claimed | 7 | 7 |
| `b9a7ed7eb368` | 4.4102 | 3.9075 | 0.886 | claimed | 31 | 28 |
| `c2bf494a61e0` | 6.42 | 7.5021 | 1.1686 | claimed | 36 | 34 |
| `c5809c3fdba1` | 0.1376 | 0.0881 | 0.6403 | claimed | 13 | 13 |
| `db6a741c723f` | 1.2456 | 1.1545 | 0.9269 | claimed | 19 | 20 |
| `dd3f89766a40` | 2.8211 | 2.3928 | 0.8482 | claimed | 24 | 24 |
| `dfc0cc9f9cf8` | 2.9705 | 2.7935 | 0.9404 | claimed | 32 | 31 |
| `e026f93c8241` | 0.0197 | 0.0067 | - | unstable | 7 | 7 |
