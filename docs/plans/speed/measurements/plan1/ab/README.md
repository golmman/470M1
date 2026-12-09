# goal-v1 — row

- Set: `goal-v1.json` sha256 `0129ff7c2f8d4ceebffda316985d8d99b3ae302ff66028293701572ab8516e9f`
- Cap 10 s, memory 192 MB, `N=1`, repeats 20
- Cell repeats (override --repeats): `1eb80b92f92c=20`, `4445f150cfad=20`, `4610032faa96=20`, `9a8566095b1f=20`, `ae8763570b09=20`, `c5809c3fdba1=20`, `e026f93c8241=20`
- Reference: `provari 0.5.0, with its network and model built in` sha256 `3cd1a4ecf4aed82ca3b37f1e4a5af55d9457a0b1f4b44dfb8cb5abebe7118842`
- Candidate: sha256 `657ec343b7a5eefcde2b152e0026b0448b98214cc8e8ea7d48005085027fa020`
- Candidate threads (effective, from --json): `[1]`
- Guide: reference `model`, candidate `hand`
- Coverage: `17/20`; geomean: `0.9112`
- Bands (bench/decompose.py): short W `0.925` (4 cells), long W `0.9066` (11 cells), long node ratio `1.0`, long time per node `0.9061`

| Cell | Reference [s] | Candidate [s] | Factor | Status | Ref mate | Cand mate |
| --- | ---: | ---: | ---: | --- | ---: | ---: |
| `1051b3d28a27` | 7.2157 | 6.5804 | 0.912 | claimed | 37 | 37 |
| `18985b7b1ff9` | 2.0045 | 1.8216 | 0.9088 | claimed | 28 | 28 |
| `1afa6ba696a7` | 3.8009 | 3.4242 | 0.9009 | claimed | 37 | 37 |
| `1eb80b92f92c` | 0.0206 | 0.0195 | 0.9466 | claimed | 23 | 23 |
| `3f93a07c874f` | 0.2404 | 0.2196 | 0.9135 | claimed | 18 | 18 |
| `4445f150cfad` | 0.0548 | 0.0506 | 0.9234 | claimed | 13 | 13 |
| `4610032faa96` | 0.1283 | 0.1177 | 0.9174 | claimed | 17 | 17 |
| `61e7a0c5244b` | 1.4103 | 1.2814 | 0.9086 | claimed | 29 | 29 |
| `69b38a99ef0a` | 0.4536 | 0.4107 | 0.9054 | claimed | 17 | 17 |
| `889610a7f3d7` | 3.086 | 2.8192 | 0.9135 | claimed | 31 | 31 |
| `8ac94bdaadd9` | 3.4944 | 3.1364 | 0.8976 | claimed | 27 | 27 |
| `9a8566095b1f` | 0.0154 | 0.0149 | - | unstable | 11 | 11 |
| `ae8763570b09` | 0.0071 | 0.0069 | - | unstable | 7 | 7 |
| `b9a7ed7eb368` | 4.125 | 3.7755 | 0.9153 | claimed | 31 | 31 |
| `c2bf494a61e0` | 5.5549 | 5.0057 | 0.9011 | claimed | 37 | 37 |
| `c5809c3fdba1` | 0.0905 | 0.0826 | 0.9127 | claimed | 13 | 13 |
| `db6a741c723f` | 0.9875 | 0.8921 | 0.9034 | claimed | 20 | 20 |
| `dd3f89766a40` | 2.63 | 2.4021 | 0.9133 | claimed | 24 | 24 |
| `dfc0cc9f9cf8` | 3.0972 | 2.7824 | 0.8984 | claimed | 34 | 34 |
| `e026f93c8241` | 0.0055 | 0.0056 | - | unstable | 7 | 7 |
