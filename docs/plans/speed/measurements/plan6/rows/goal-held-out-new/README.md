# goal-v1 — row

- Set: `goal-v1.json` sha256 `0129ff7c2f8d4ceebffda316985d8d99b3ae302ff66028293701572ab8516e9f`
- Cap 10 s, memory 192 MB, `N=1`, repeats 3
- Reference: `provari 0.5.0, with its network and model built in` sha256 `19816d03f5a700d029ecaa120e2d5e2bfeb6836965b30c7d20cb62ff27504fec`
- Candidate: sha256 `4a5d7e5bce9b407faf0739b7acf0cdf05f1d82f68322f6a524fdde26c198fcc1`
- Candidate threads (effective, from --json): `[1]`
- Guide: reference `model`, candidate `hand`
- Coverage: `4/5`; geomean: `0.8832`
- Bands (bench/decompose.py): short W `0.6349` (1 cells), long W `0.9859` (3 cells), long node ratio `1.0615`, long time per node `0.9515`

| Cell | Reference [s] | Candidate [s] | Factor | Status | Ref mate | Cand mate |
| --- | ---: | ---: | ---: | --- | ---: | ---: |
| `285455b84001` | 0.0756 | 0.048 | 0.6349 | claimed | 14 | 15 |
| `62e7209914b8` | 1.8673 | 1.9233 | 1.03 | claimed | 19 | 26 |
| `acb4a127c8c8` | 0.7149 | 0.6153 | 0.8607 | claimed | 28 | 25 |
| `core` | 0.7083 | 0.7657 | 1.081 | claimed | 15 | 15 |
| `faee216ab7f0` | 0.0381 | 0.0222 | - | unstable | 11 | 13 |
