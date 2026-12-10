# goal-v1 — row

- Set: `goal-v1.json` sha256 `0129ff7c2f8d4ceebffda316985d8d99b3ae302ff66028293701572ab8516e9f`
- Cap 10 s, memory 192 MB, `N=1`, repeats 5
- Cell repeats (override --repeats): `1eb80b92f92c=20`, `4445f150cfad=20`, `4610032faa96=20`, `9a8566095b1f=20`, `ae8763570b09=20`, `c5809c3fdba1=20`, `e026f93c8241=20`
- Reference: `provari 0.5.0, with its network and model built in` sha256 `3cd1a4ecf4aed82ca3b37f1e4a5af55d9457a0b1f4b44dfb8cb5abebe7118842`
- Candidate: sha256 `657ec343b7a5eefcde2b152e0026b0448b98214cc8e8ea7d48005085027fa020`
- Candidate threads (effective, from --json): `[1]`
- Guide: reference `model`, candidate `hand`
- Coverage: `16/20`; geomean: `1.0017`
- Bands (bench/decompose.py): short W `1.0009` (3 cells), long W `1.0024` (11 cells), long node ratio `1.0`, long time per node `1.0023`

| Cell | Reference [s] | Candidate [s] | Factor | Status | Ref mate | Cand mate |
| --- | ---: | ---: | ---: | --- | ---: | ---: |
| `1051b3d28a27` | 6.4875 | 6.5325 | 1.0069 | claimed | 37 | 37 |
| `18985b7b1ff9` | 1.7991 | 1.8106 | 1.0064 | claimed | 28 | 28 |
| `1afa6ba696a7` | 3.4288 | 3.4262 | 0.9992 | claimed | 37 | 37 |
| `1eb80b92f92c` | 0.0186 | 0.0186 | 1.0 | claimed | 23 | 23 |
| `3f93a07c874f` | 0.2204 | 0.2202 | 0.9991 | claimed | 18 | 18 |
| `4445f150cfad` | 0.0503 | 0.0503 | 1.0 | claimed | 13 | 13 |
| `4610032faa96` | 0.1179 | 0.1179 | 1.0 | claimed | 17 | 17 |
| `61e7a0c5244b` | 1.2829 | 1.2847 | 1.0014 | claimed | 29 | 29 |
| `69b38a99ef0a` | 0.4121 | 0.4132 | 1.0027 | claimed | 17 | 17 |
| `889610a7f3d7` | 2.8442 | 2.8531 | 1.0031 | claimed | 31 | 31 |
| `8ac94bdaadd9` | 3.1611 | 3.1699 | 1.0028 | claimed | 27 | 27 |
| `9a8566095b1f` | 0.0144 | 0.0141 | - | unstable | 11 | 11 |
| `ae8763570b09` | 0.0069 | 0.0068 | - | unstable | 7 | 7 |
| `b9a7ed7eb368` | 3.8191 | 3.8064 | 0.9967 | claimed | 31 | 31 |
| `c2bf494a61e0` | 5.059 | 5.0833 | 1.0048 | claimed | 37 | 37 |
| `c5809c3fdba1` | 0.0834 | 0.0838 | - | unstable | 13 | 13 |
| `db6a741c723f` | 0.9026 | 0.9059 | 1.0037 | claimed | 20 | 20 |
| `dd3f89766a40` | 2.4334 | 2.4304 | 0.9988 | claimed | 24 | 24 |
| `dfc0cc9f9cf8` | 2.8127 | 2.8189 | 1.0022 | claimed | 34 | 34 |
| `e026f93c8241` | 0.0048 | 0.0048 | - | unstable | 7 | 7 |
