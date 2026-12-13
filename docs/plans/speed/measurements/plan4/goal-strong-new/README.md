# goal-v1 — row

- Set: `goal-v1.json` sha256 `0129ff7c2f8d4ceebffda316985d8d99b3ae302ff66028293701572ab8516e9f`
- Cap 10 s, memory 192 MB, `N=1`, repeats 3
- Reference: `provari 0.5.0, with its network and model built in` sha256 `19816d03f5a700d029ecaa120e2d5e2bfeb6836965b30c7d20cb62ff27504fec`
- Candidate: sha256 `0134336183e7b426a2587f9146ea93a0e6ebb9e86c16e201adcf259df8fd2c32`
- Candidate threads (effective, from --json): `[1]`
- Guide: reference `model`, candidate `hand`
- Coverage: `17/20`; geomean: `0.7551`
- Bands (bench/decompose.py): short W `0.5192` (4 cells), long W `0.8427` (12 cells), long node ratio `0.878`, long time per node `0.9682`

| Cell | Reference [s] | Candidate [s] | Factor | Status | Ref mate | Cand mate |
| --- | ---: | ---: | ---: | --- | ---: | ---: |
| `1051b3d28a27` | 8.9207 | 5.5254 | 0.6194 | claimed | 32 | 35 |
| `18985b7b1ff9` | 2.4732 | 2.229 | 0.9013 | claimed | 23 | 26 |
| `1afa6ba696a7` | 5.4286 | 4.2618 | 0.7851 | claimed | 37 | 35 |
| `1eb80b92f92c` | 0.0381 | 0.0237 | - | unstable | 23 | 23 |
| `3f93a07c874f` | 0.4066 | 0.3682 | 0.9056 | claimed | 18 | 18 |
| `4445f150cfad` | 0.0923 | 0.0312 | 0.338 | claimed | 15 | 14 |
| `4610032faa96` | 0.1805 | 0.1387 | 0.7684 | claimed | 17 | 15 |
| `61e7a0c5244b` | 1.5793 | 1.2973 | 0.8214 | claimed | 25 | 26 |
| `69b38a99ef0a` | 0.7035 | 0.5632 | 0.8006 | claimed | 21 | 16 |
| `889610a7f3d7` | 3.4468 | 2.6574 | 0.771 | claimed | 24 | 27 |
| `8ac94bdaadd9` | 6.8663 | 6.5747 | 0.9575 | claimed | 35 | 37 |
| `9a8566095b1f` | 0.0308 | 0.017 | - | unstable | 11 | 11 |
| `ae8763570b09` | 0.0208 | 0.0096 | 0.4615 | claimed | 7 | 7 |
| `b9a7ed7eb368` | 4.3692 | 3.6835 | 0.8431 | claimed | 31 | 28 |
| `c2bf494a61e0` | 6.3987 | 7.1115 | 1.1114 | claimed | 36 | 34 |
| `c5809c3fdba1` | 0.1386 | 0.084 | 0.6061 | claimed | 13 | 13 |
| `db6a741c723f` | 1.2338 | 1.0911 | 0.8843 | claimed | 19 | 20 |
| `dd3f89766a40` | 2.7947 | 2.2762 | 0.8145 | claimed | 24 | 24 |
| `dfc0cc9f9cf8` | 2.9449 | 2.6294 | 0.8929 | claimed | 32 | 31 |
| `e026f93c8241` | 0.0203 | 0.0065 | - | unstable | 7 | 7 |
