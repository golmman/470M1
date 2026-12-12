# goal-v1 — row

- Set: `goal-v1.json` sha256 `0129ff7c2f8d4ceebffda316985d8d99b3ae302ff66028293701572ab8516e9f`
- Cap 10 s, memory 192 MB, `N=1`, repeats 3
- Reference: `provari 0.5.0, with its network and model built in` sha256 `19816d03f5a700d029ecaa120e2d5e2bfeb6836965b30c7d20cb62ff27504fec`
- Candidate: sha256 `f803b6aa76ef9e44aa88739973d52d76147450ae9365acf1e1ae98bf98c2d8a2`
- Candidate threads (effective, from --json): `[1]`
- Guide: reference `model`, candidate `hand`
- Coverage: `4/5`; geomean: `0.9822`
- Bands (bench/decompose.py): short W `0.702` (1 cells), long W `1.0986` (3 cells), long node ratio `1.0615`, long time per node `1.0612`

| Cell | Reference [s] | Candidate [s] | Factor | Status | Ref mate | Cand mate |
| --- | ---: | ---: | ---: | --- | ---: | ---: |
| `285455b84001` | 0.0745 | 0.0523 | 0.702 | claimed | 14 | 15 |
| `62e7209914b8` | 1.8675 | 2.147 | 1.1497 | claimed | 19 | 26 |
| `acb4a127c8c8` | 0.7123 | 0.6832 | 0.9591 | claimed | 28 | 25 |
| `core` | 0.7056 | 0.8485 | 1.2025 | claimed | 15 | 15 |
| `faee216ab7f0` | 0.0389 | 0.0236 | - | unstable | 11 | 13 |
