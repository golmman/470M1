# goal-v1 — row

- Set: `goal-v1.json` sha256 `0129ff7c2f8d4ceebffda316985d8d99b3ae302ff66028293701572ab8516e9f`
- Cap 10 s, memory 192 MB, `N=1`, repeats 5
- Reference: `provari 0.5.0, with its network and model built in` sha256 `3cd1a4ecf4aed82ca3b37f1e4a5af55d9457a0b1f4b44dfb8cb5abebe7118842`
- Candidate: sha256 `cdede11d814a5dbf2c8a86df3c4d4476056c1658ee014b458b4d27dcffdfd6f1`
- Candidate threads (effective, from --json): `[1]`
- Guide: reference `model`, candidate `hand`
- Coverage: `20/20`; geomean: `0.9081`
- Bands (bench/decompose.py): short W `0.7358` (7 cells), long W `1.0188` (11 cells), long node ratio `1.0`, long time per node `1.0215`

| Cell | Reference [s] | Candidate [s] | Factor | Status | Ref mate | Cand mate |
| --- | ---: | ---: | ---: | --- | ---: | ---: |
| `1051b3d28a27` | 7.4907 | 7.665 | 1.0233 | claimed | 37 | 37 |
| `18985b7b1ff9` | 2.0633 | 2.1024 | 1.019 | claimed | 28 | 28 |
| `1afa6ba696a7` | 3.8902 | 3.9858 | 1.0246 | claimed | 37 | 37 |
| `1eb80b92f92c` | 0.0271 | 0.0214 | 0.7897 | claimed | 23 | 23 |
| `3f93a07c874f` | 0.2456 | 0.2463 | 1.0029 | claimed | 18 | 18 |
| `4445f150cfad` | 0.0611 | 0.0571 | 0.9345 | claimed | 13 | 13 |
| `4610032faa96` | 0.1295 | 0.127 | 0.9807 | claimed | 17 | 17 |
| `61e7a0c5244b` | 1.4611 | 1.4837 | 1.0155 | claimed | 29 | 29 |
| `69b38a99ef0a` | 0.4683 | 0.4733 | 1.0107 | claimed | 17 | 17 |
| `889610a7f3d7` | 3.2113 | 3.2607 | 1.0154 | claimed | 31 | 31 |
| `8ac94bdaadd9` | 3.6268 | 3.7084 | 1.0225 | claimed | 27 | 27 |
| `9a8566095b1f` | 0.0229 | 0.0165 | 0.7205 | claimed | 11 | 11 |
| `ae8763570b09` | 0.0157 | 0.008 | 0.5096 | claimed | 7 | 7 |
| `b9a7ed7eb368` | 4.3106 | 4.3773 | 1.0155 | claimed | 31 | 31 |
| `c2bf494a61e0` | 5.792 | 5.8785 | 1.0149 | claimed | 37 | 37 |
| `c5809c3fdba1` | 0.0987 | 0.0948 | 0.9605 | claimed | 13 | 13 |
| `db6a741c723f` | 1.0231 | 1.0468 | 1.0232 | claimed | 20 | 20 |
| `dd3f89766a40` | 2.7389 | 2.7929 | 1.0197 | claimed | 24 | 24 |
| `dfc0cc9f9cf8` | 3.217 | 3.2609 | 1.0136 | claimed | 34 | 34 |
| `e026f93c8241` | 0.0129 | 0.0059 | 0.4574 | claimed | 7 | 7 |
