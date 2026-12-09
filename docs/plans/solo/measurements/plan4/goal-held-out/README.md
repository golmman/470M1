# goal-v1 — row

- Set: `goal-v1.json` sha256 `0129ff7c2f8d4ceebffda316985d8d99b3ae302ff66028293701572ab8516e9f`
- Cap 10 s, memory 192 MB, `N=1`, repeats 3
- Reference: `provari 0.5.0, with its network and model built in` sha256 `3cd1a4ecf4aed82ca3b37f1e4a5af55d9457a0b1f4b44dfb8cb5abebe7118842`
- Candidate: sha256 `a7844942c9046c7e7576c906d63418fc8723fa24b69ed8fcc795668c591c447e`
- Candidate threads (effective, from --json): `[1]`
- Guide: reference `model`, candidate `hand`
- Coverage: `5/5`; geomean: `0.9424`
- Bands (bench/decompose.py): short W `0.8454` (2 cells), long W `1.0133` (3 cells), long node ratio `0.9736`, long time per node `1.0484`

| Cell | Reference [s] | Candidate [s] | Factor | Status | Ref mate | Cand mate |
| --- | ---: | ---: | ---: | --- | ---: | ---: |
| `285455b84001` | 0.0539 | 0.0482 | 0.8942 | claimed | 14 | 14 |
| `62e7209914b8` | 1.3827 | 1.3474 | 0.9745 | claimed | 19 | 27 |
| `acb4a127c8c8` | 0.5075 | 0.5529 | 1.0895 | claimed | 28 | 27 |
| `core` | 0.5022 | 0.4921 | 0.9799 | claimed | 15 | 15 |
| `faee216ab7f0` | 0.0254 | 0.0203 | 0.7992 | claimed | 11 | 13 |
