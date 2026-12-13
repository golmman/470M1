# goal-v1 — row

- Set: `goal-v1.json` sha256 `0129ff7c2f8d4ceebffda316985d8d99b3ae302ff66028293701572ab8516e9f`
- Cap 10 s, memory 192 MB, `N=1`, repeats 3
- Reference: `provari 0.5.0, with its network and model built in` sha256 `19816d03f5a700d029ecaa120e2d5e2bfeb6836965b30c7d20cb62ff27504fec`
- Candidate: sha256 `0134336183e7b426a2587f9146ea93a0e6ebb9e86c16e201adcf259df8fd2c32`
- Candidate threads (effective, from --json): `[1]`
- Guide: reference `model`, candidate `hand`
- Coverage: `4/5`; geomean: `0.8932`
- Bands (bench/decompose.py): short W `0.6489` (1 cells), long W `0.9935` (3 cells), long node ratio `1.0615`, long time per node `0.9605`

| Cell | Reference [s] | Candidate [s] | Factor | Status | Ref mate | Cand mate |
| --- | ---: | ---: | ---: | --- | ---: | ---: |
| `285455b84001` | 0.0752 | 0.0488 | 0.6489 | claimed | 14 | 15 |
| `62e7209914b8` | 1.8699 | 1.9364 | 1.0356 | claimed | 19 | 26 |
| `acb4a127c8c8` | 0.7141 | 0.6218 | 0.8707 | claimed | 28 | 25 |
| `core` | 0.7097 | 0.7719 | 1.0876 | claimed | 15 | 15 |
| `faee216ab7f0` | 0.0386 | 0.0221 | - | unstable | 11 | 13 |
