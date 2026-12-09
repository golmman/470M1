# goal-v1 — row

- Set: `goal-v1.json` sha256 `0129ff7c2f8d4ceebffda316985d8d99b3ae302ff66028293701572ab8516e9f`
- Cap 10 s, memory 192 MB, `N=1`, repeats 3
- Reference: `provari 0.5.0, with its network and model built in` sha256 `3cd1a4ecf4aed82ca3b37f1e4a5af55d9457a0b1f4b44dfb8cb5abebe7118842`
- Candidate: sha256 `657ec343b7a5eefcde2b152e0026b0448b98214cc8e8ea7d48005085027fa020`
- Candidate threads (effective, from --json): `[1]`
- Guide: reference `model`, candidate `hand`
- Coverage: `5/5`; geomean: `0.84`
- Bands (bench/decompose.py): short W `0.7414` (2 cells), long W `0.9129` (3 cells), long node ratio `0.9736`, long time per node `0.9448`

| Cell | Reference [s] | Candidate [s] | Factor | Status | Ref mate | Cand mate |
| --- | ---: | ---: | ---: | --- | ---: | ---: |
| `285455b84001` | 0.0535 | 0.0403 | 0.7533 | claimed | 14 | 14 |
| `62e7209914b8` | 1.3447 | 1.2022 | 0.894 | claimed | 19 | 27 |
| `acb4a127c8c8` | 0.5139 | 0.4928 | 0.9589 | claimed | 28 | 27 |
| `core` | 0.5028 | 0.4462 | 0.8874 | claimed | 15 | 15 |
| `faee216ab7f0` | 0.027 | 0.0197 | 0.7296 | claimed | 11 | 13 |
