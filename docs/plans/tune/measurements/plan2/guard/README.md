# guard — row

- Set: `guard.json` sha256 `199c03ab144958e59a35669e4b59f55807e3d683493d15bdfd6439abbcf60bfb`
- Cap 10 s, memory 192 MB, `N=1`, repeats 3
- Reference: `provari 0.5.0, with its network and model built in` sha256 `3cd1a4ecf4aed82ca3b37f1e4a5af55d9457a0b1f4b44dfb8cb5abebe7118842`
- Candidate: sha256 `225d68bca22c05480c6078776f278f5e9c334b0ad1dd783f9e356adcfc33631f`
- Candidate threads (effective, from --json): `[1]`
- Guide: reference `hand`, candidate `hand`
- Coverage: `3/3`; geomean: `0.9205`
- Bands (bench/decompose.py): short W `1.0291` (1 cells), long W `0.8476` (1 cells), long node ratio `0.9352`, long time per node `0.9067`

| Cell | Reference [s] | Candidate [s] | Factor | Status | Ref mate | Cand mate |
| --- | ---: | ---: | ---: | --- | ---: | ---: |
| `1eb80b92f92c` | 0.0757 | 0.0779 | 1.0291 | claimed | 15 | 18 |
| `core` | 0.3475 | 0.3107 | 0.8941 | claimed | 17 | 14 |
| `db6a741c723f` | 4.4967 | 3.8112 | 0.8476 | claimed | 22 | 21 |
