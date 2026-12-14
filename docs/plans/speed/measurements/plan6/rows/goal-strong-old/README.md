# goal-v1 — row

- Set: `goal-v1.json` sha256 `0129ff7c2f8d4ceebffda316985d8d99b3ae302ff66028293701572ab8516e9f`
- Cap 10 s, memory 192 MB, `N=1`, repeats 3
- Reference: `provari 0.5.0, with its network and model built in` sha256 `19816d03f5a700d029ecaa120e2d5e2bfeb6836965b30c7d20cb62ff27504fec`
- Candidate: sha256 `0134336183e7b426a2587f9146ea93a0e6ebb9e86c16e201adcf259df8fd2c32`
- Candidate threads (effective, from --json): `[1]`
- Guide: reference `model`, candidate `hand`
- Coverage: `18/20`; geomean: `0.7442`
- Bands (bench/decompose.py): short W `0.5304` (5 cells), long W `0.8429` (12 cells), long node ratio `0.878`, long time per node `0.9684`

| Cell | Reference [s] | Candidate [s] | Factor | Status | Ref mate | Cand mate |
| --- | ---: | ---: | ---: | --- | ---: | ---: |
| `1051b3d28a27` | 9.0054 | 5.5062 | 0.6114 | claimed | 32 | 35 |
| `18985b7b1ff9` | 2.4808 | 2.2376 | 0.902 | claimed | 23 | 26 |
| `1afa6ba696a7` | 5.4343 | 4.2651 | 0.7848 | claimed | 37 | 35 |
| `1eb80b92f92c` | 0.042 | 0.0242 | - | unstable | 23 | 23 |
| `3f93a07c874f` | 0.4072 | 0.3697 | 0.9079 | claimed | 18 | 18 |
| `4445f150cfad` | 0.0937 | 0.0326 | 0.3479 | claimed | 15 | 14 |
| `4610032faa96` | 0.1819 | 0.1409 | 0.7746 | claimed | 17 | 15 |
| `61e7a0c5244b` | 1.5798 | 1.3101 | 0.8293 | claimed | 25 | 26 |
| `69b38a99ef0a` | 0.7028 | 0.5637 | 0.8021 | claimed | 21 | 16 |
| `889610a7f3d7` | 3.4649 | 2.6692 | 0.7704 | claimed | 24 | 27 |
| `8ac94bdaadd9` | 6.894 | 6.603 | 0.9578 | claimed | 35 | 37 |
| `9a8566095b1f` | 0.0309 | 0.0172 | 0.5566 | claimed | 11 | 11 |
| `ae8763570b09` | 0.0209 | 0.0096 | 0.4593 | claimed | 7 | 7 |
| `b9a7ed7eb368` | 4.3844 | 3.7168 | 0.8477 | claimed | 31 | 28 |
| `c2bf494a61e0` | 6.397 | 7.1175 | 1.1126 | claimed | 36 | 34 |
| `c5809c3fdba1` | 0.1384 | 0.0843 | 0.6091 | claimed | 13 | 13 |
| `db6a741c723f` | 1.2336 | 1.0935 | 0.8864 | claimed | 19 | 20 |
| `dd3f89766a40` | 2.7999 | 2.2825 | 0.8152 | claimed | 24 | 24 |
| `dfc0cc9f9cf8` | 2.9688 | 2.637 | 0.8882 | claimed | 32 | 31 |
| `e026f93c8241` | 0.0237 | 0.0068 | - | unstable | 7 | 7 |
