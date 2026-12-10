# goal-v1 — row

- Set: `goal-v1.json` sha256 `0129ff7c2f8d4ceebffda316985d8d99b3ae302ff66028293701572ab8516e9f`
- Cap 10 s, memory 192 MB, `N=1`, repeats 3
- Reference: `provari 0.5.0, with its network and model built in` sha256 `3cd1a4ecf4aed82ca3b37f1e4a5af55d9457a0b1f4b44dfb8cb5abebe7118842`
- Candidate: sha256 `225d68bca22c05480c6078776f278f5e9c334b0ad1dd783f9e356adcfc33631f`
- Candidate threads (effective, from --json): `[1]`
- Guide: reference `model`, candidate `hand`
- Coverage: `5/5`; geomean: `0.8452`
- Bands (bench/decompose.py): short W `0.6653` (2 cells), long W `0.9469` (2 cells), long node ratio `1.0205`, long time per node `0.9346`

| Cell | Reference [s] | Candidate [s] | Factor | Status | Ref mate | Cand mate |
| --- | ---: | ---: | ---: | --- | ---: | ---: |
| `285455b84001` | 0.0522 | 0.0359 | 0.6877 | claimed | 14 | 15 |
| `62e7209914b8` | 1.3281 | 1.349 | 1.0157 | claimed | 19 | 26 |
| `acb4a127c8c8` | 0.5005 | 0.4418 | 0.8827 | claimed | 28 | 25 |
| `core` | 0.4972 | 0.5403 | 1.0867 | claimed | 15 | 15 |
| `faee216ab7f0` | 0.0261 | 0.0168 | 0.6437 | claimed | 11 | 13 |
