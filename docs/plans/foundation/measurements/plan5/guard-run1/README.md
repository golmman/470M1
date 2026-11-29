# guard — row

- Set: `guard.json` sha256 `199c03ab144958e59a35669e4b59f55807e3d683493d15bdfd6439abbcf60bfb`
- Cap 10 s, memory 192 MB, `N=1`, repeats 5
- Reference: `provari 0.5.0, with its network and model built in` sha256 `3cd1a4ecf4aed82ca3b37f1e4a5af55d9457a0b1f4b44dfb8cb5abebe7118842`
- Candidate: sha256 `5c78cb13d4ca09a3b459b1fa41860ada5113d27bff9c5dd6aeda41844d0d7fab`
- Guide: reference `hand`, candidate `hand`
- Coverage: `2/3`; geomean: `1.0041`

| Cell | Reference [s] | Candidate [s] | Factor | Status | Ref mate | Cand mate |
| --- | ---: | ---: | ---: | --- | ---: | ---: |
| `1eb80b92f92c` | 0.1158 | 0.1162 | - | unstable | 18 | 18 |
| `core` | 0.5176 | 0.5165 | 0.9979 | claimed | 14 | 14 |
| `db6a741c723f` | 5.1474 | 5.2004 | 1.0103 | claimed | 20 | 20 |
