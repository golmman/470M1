# best-v1 — row

- Set: `best-v1.json` sha256 `202b225d57fec0826a58f6b8bf42b08e8a2e5a07f216196f71419485e861bd40`
- Cap 10 s, memory 192 MB, `N=1`, repeats 5
- Reference: `provari 0.5.0, with its network and model built in` sha256 `3cd1a4ecf4aed82ca3b37f1e4a5af55d9457a0b1f4b44dfb8cb5abebe7118842`
- Candidate: sha256 `a7844942c9046c7e7576c906d63418fc8723fa24b69ed8fcc795668c591c447e`
- Candidate threads (effective, from --json): `[8]`
- Guide: reference `model`, candidate `hand`
- Coverage: `5/5`; geomean: `0.242`
- Bands (bench/decompose.py): short W `0.3277` (2 cells), long W `0.1977` (3 cells), long node ratio `1.2834`, long time per node `0.1518`

| Cell | Reference [s] | Candidate [s] | Factor | Status | Ref mate | Cand mate |
| --- | ---: | ---: | ---: | --- | ---: | ---: |
| `285455b84001` | 0.0523 | 0.0166 | 0.3174 | claimed | 14 | 15 |
| `61e7a0c5244b` | 1.174 | 0.2329 | 0.1984 | claimed | 25 | 32 |
| `9a8566095b1f` | 0.0198 | 0.0067 | 0.3384 | claimed | 11 | 11 |
| `c2bf494a61e0` | 4.5945 | 0.874 | 0.1902 | claimed | 36 | 34 |
| `db6a741c723f` | 0.8901 | 0.1822 | 0.2047 | claimed | 19 | 19 |
