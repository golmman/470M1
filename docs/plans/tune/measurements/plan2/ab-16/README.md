# goal-v1 — row

- Set: `goal-v1.json` sha256 `0129ff7c2f8d4ceebffda316985d8d99b3ae302ff66028293701572ab8516e9f`
- Cap 10 s, memory 192 MB, `N=1`, repeats 5
- Cell repeats (override --repeats): `1eb80b92f92c=20`, `4445f150cfad=20`, `4610032faa96=20`, `9a8566095b1f=20`, `ae8763570b09=20`, `c5809c3fdba1=20`, `e026f93c8241=20`
- Reference: `provari 0.5.0, with its network and model built in` sha256 `3cd1a4ecf4aed82ca3b37f1e4a5af55d9457a0b1f4b44dfb8cb5abebe7118842`
- Candidate: sha256 `7f30ec19f4b3fe33e109a37adc9cce2a9dfab447a3e1daf5b1efa495c7dc7097`
- Candidate threads (effective, from --json): `[1]`
- Guide: reference `model`, candidate `hand`
- Coverage: `18/20`; geomean: `0.7865`
- Bands (bench/decompose.py): short W `1.1407` (5 cells), long W `0.651` (11 cells), long node ratio `0.6691`, long time per node `0.9718`

| Cell | Reference [s] | Candidate [s] | Factor | Status | Ref mate | Cand mate |
| --- | ---: | ---: | ---: | --- | ---: | ---: |
| `1051b3d28a27` | 6.5756 | 2.941 | 0.4473 | claimed | 37 | 35 |
| `18985b7b1ff9` | 1.8056 | 0.8707 | 0.4822 | claimed | 28 | 24 |
| `1afa6ba696a7` | 3.4057 | 1.9422 | 0.5703 | claimed | 37 | 37 |
| `1eb80b92f92c` | 0.0192 | 0.0174 | 0.9062 | claimed | 23 | 14 |
| `3f93a07c874f` | 0.2198 | 0.232 | 1.0555 | claimed | 18 | 22 |
| `4445f150cfad` | 0.0507 | 0.1318 | 2.5996 | claimed | 13 | 15 |
| `4610032faa96` | 0.118 | 0.1494 | 1.2661 | claimed | 17 | 16 |
| `61e7a0c5244b` | 1.2807 | 1.4733 | 1.1504 | claimed | 29 | 25 |
| `69b38a99ef0a` | 0.4104 | 0.3004 | 0.732 | claimed | 17 | 16 |
| `889610a7f3d7` | 2.8264 | 1.59 | 0.5626 | claimed | 31 | 24 |
| `8ac94bdaadd9` | 3.1434 | 2.8864 | 0.9182 | claimed | 27 | 30 |
| `9a8566095b1f` | 0.015 | 0.0151 | 1.0067 | claimed | 11 | 11 |
| `ae8763570b09` | 0.0072 | 0.0087 | - | unstable | 7 | 7 |
| `b9a7ed7eb368` | 3.7577 | 2.4214 | 0.6444 | claimed | 31 | 34 |
| `c2bf494a61e0` | 4.9903 | 3.3647 | 0.6742 | claimed | 37 | 31 |
| `c5809c3fdba1` | 0.0829 | 0.0533 | 0.6429 | claimed | 13 | 13 |
| `db6a741c723f` | 0.8926 | 0.703 | 0.7876 | claimed | 20 | 25 |
| `dd3f89766a40` | 2.3969 | 1.2395 | 0.5171 | claimed | 24 | 24 |
| `dfc0cc9f9cf8` | 2.7936 | 1.9225 | 0.6882 | claimed | 34 | 33 |
| `e026f93c8241` | 0.0051 | 0.0049 | - | unstable | 7 | 7 |
