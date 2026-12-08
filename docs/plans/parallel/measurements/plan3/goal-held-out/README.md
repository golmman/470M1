# goal-v1 — row

- Set: `goal-v1.json` sha256 `0129ff7c2f8d4ceebffda316985d8d99b3ae302ff66028293701572ab8516e9f`
- Cap 10 s, memory 192 MB, `N=1`, repeats 3
- Reference: `provari 0.5.0, with its network and model built in` sha256 `3cd1a4ecf4aed82ca3b37f1e4a5af55d9457a0b1f4b44dfb8cb5abebe7118842`
- Candidate: sha256 `64012768fe2cf9727ba0bd4168bcb8fe33be896dd613138df5825699727c5189`
- Candidate threads (effective, from --json): `[1]`
- Guide: reference `model`, candidate `hand`
- Coverage: `5/5`; geomean: `0.9912`

| Cell | Reference [s] | Candidate [s] | Factor | Status | Ref mate | Cand mate |
| --- | ---: | ---: | ---: | --- | ---: | ---: |
| `285455b84001` | 0.0534 | 0.0489 | 0.9157 | claimed | 14 | 14 |
| `62e7209914b8` | 1.3855 | 1.3877 | 1.0016 | claimed | 19 | 27 |
| `acb4a127c8c8` | 0.5297 | 0.571 | 1.078 | claimed | 28 | 27 |
| `core` | 0.5232 | 0.5142 | 0.9828 | claimed | 15 | 15 |
| `faee216ab7f0` | 0.0264 | 0.026 | 0.9848 | claimed | 11 | 13 |
