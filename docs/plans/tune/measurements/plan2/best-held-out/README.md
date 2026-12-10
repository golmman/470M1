# best-v1 — row

- Set: `best-v1.json` sha256 `202b225d57fec0826a58f6b8bf42b08e8a2e5a07f216196f71419485e861bd40`
- Cap 10 s, memory 192 MB, `N=1`, repeats 5
- Reference: `provari 0.5.0, with its network and model built in` sha256 `3cd1a4ecf4aed82ca3b37f1e4a5af55d9457a0b1f4b44dfb8cb5abebe7118842`
- Candidate: sha256 `225d68bca22c05480c6078776f278f5e9c334b0ad1dd783f9e356adcfc33631f`
- Candidate threads (effective, from --json): `[8]`
- Guide: reference `model`, candidate `hand`
- Coverage: `5/5`; geomean: `0.2218`
- Bands (bench/decompose.py): short W `0.3048` (2 cells), long W `0.1795` (3 cells), long node ratio `1.2682`, long time per node `0.1396`

| Cell | Reference [s] | Candidate [s] | Factor | Status | Ref mate | Cand mate |
| --- | ---: | ---: | ---: | --- | ---: | ---: |
| `285455b84001` | 0.0524 | 0.0154 | 0.2939 | claimed | 14 | 14 |
| `61e7a0c5244b` | 1.139 | 0.2135 | 0.1874 | claimed | 25 | 26 |
| `9a8566095b1f` | 0.0212 | 0.0067 | 0.316 | claimed | 11 | 11 |
| `c2bf494a61e0` | 4.5937 | 0.9145 | 0.1991 | claimed | 36 | 29 |
| `db6a741c723f` | 0.8966 | 0.139 | 0.155 | claimed | 19 | 19 |
