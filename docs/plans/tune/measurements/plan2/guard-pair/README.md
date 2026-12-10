# guard — row

- Set: `guard.json` sha256 `199c03ab144958e59a35669e4b59f55807e3d683493d15bdfd6439abbcf60bfb`
- Cap 10 s, memory 192 MB, `N=1`, repeats 20
- Reference: `provari 0.5.0, with its network and model built in` sha256 `3cd1a4ecf4aed82ca3b37f1e4a5af55d9457a0b1f4b44dfb8cb5abebe7118842`
- Candidate: sha256 `225d68bca22c05480c6078776f278f5e9c334b0ad1dd783f9e356adcfc33631f`
- Candidate threads (effective, from --json): `[1]`
- Guide: reference `hand`, candidate `hand`
- Coverage: `3/3`; geomean: `1.1506`
- Bands (bench/decompose.py): short W `1.2138` (1 cells), long W `1.2088` (1 cells), long node ratio `1.2041`, long time per node `1.0038`

| Cell | Reference [s] | Candidate [s] | Factor | Status | Ref mate | Cand mate |
| --- | ---: | ---: | ---: | --- | ---: | ---: |
| `1eb80b92f92c` | 0.065 | 0.0789 | 1.2138 | claimed | 18 | 18 |
| `core` | 0.3019 | 0.3134 | 1.0381 | claimed | 14 | 14 |
| `db6a741c723f` | 3.2028 | 3.8716 | 1.2088 | claimed | 20 | 21 |
