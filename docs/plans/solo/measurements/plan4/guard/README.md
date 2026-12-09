# guard — row

- Set: `guard.json` sha256 `199c03ab144958e59a35669e4b59f55807e3d683493d15bdfd6439abbcf60bfb`
- Cap 10 s, memory 192 MB, `N=1`, repeats 3
- Reference: `provari 0.5.0, with its network and model built in` sha256 `3cd1a4ecf4aed82ca3b37f1e4a5af55d9457a0b1f4b44dfb8cb5abebe7118842`
- Candidate: sha256 `a7844942c9046c7e7576c906d63418fc8723fa24b69ed8fcc795668c591c447e`
- Candidate threads (effective, from --json): `[1]`
- Guide: reference `hand`, candidate `hand`
- Coverage: `3/3`; geomean: `0.9417`
- Bands (bench/decompose.py): short W `1.0039` (1 cells), long W `0.8272` (1 cells), long node ratio `0.7766`, long time per node `1.0657`

| Cell | Reference [s] | Candidate [s] | Factor | Status | Ref mate | Cand mate |
| --- | ---: | ---: | ---: | --- | ---: | ---: |
| `1eb80b92f92c` | 0.0764 | 0.0767 | 1.0039 | claimed | 15 | 18 |
| `core` | 0.3498 | 0.3518 | 1.0057 | claimed | 17 | 14 |
| `db6a741c723f` | 4.5945 | 3.8007 | 0.8272 | claimed | 22 | 20 |
