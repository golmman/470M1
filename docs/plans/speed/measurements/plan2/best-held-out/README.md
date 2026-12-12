# best-v1 — row

- Set: `best-v1.json` sha256 `202b225d57fec0826a58f6b8bf42b08e8a2e5a07f216196f71419485e861bd40`
- Cap 10 s, memory 192 MB, `N=1`, repeats 5
- Reference: `provari 0.5.0, with its network and model built in` sha256 `19816d03f5a700d029ecaa120e2d5e2bfeb6836965b30c7d20cb62ff27504fec`
- Candidate: sha256 `f803b6aa76ef9e44aa88739973d52d76147450ae9365acf1e1ae98bf98c2d8a2`
- Candidate threads (effective, from --json): `[8]`
- Guide: reference `model`, candidate `hand`
- Coverage: `4/5`; geomean: `0.2787`
- Bands (bench/decompose.py): short W `0.435` (1 cells), long W `0.2403` (3 cells), long node ratio `1.1226`, long time per node `0.2145`

| Cell | Reference [s] | Candidate [s] | Factor | Status | Ref mate | Cand mate |
| --- | ---: | ---: | ---: | --- | ---: | ---: |
| `285455b84001` | 0.0915 | 0.0398 | 0.435 | claimed | 14 | 15 |
| `61e7a0c5244b` | 1.5915 | 0.4055 | 0.2548 | claimed | 25 | 23 |
| `9a8566095b1f` | 0.0475 | 0.0172 | - | unstable | 11 | 11 |
| `c2bf494a61e0` | 6.3798 | 1.4227 | 0.223 | claimed | 36 | 29 |
| `db6a741c723f` | 1.246 | 0.3042 | 0.2441 | claimed | 19 | 19 |
