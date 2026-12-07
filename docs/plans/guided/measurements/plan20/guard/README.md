# guard — row

- Set: `guard.json` sha256 `199c03ab144958e59a35669e4b59f55807e3d683493d15bdfd6439abbcf60bfb`
- Cap 10 s, memory 192 MB, `N=1`, repeats 3
- Reference: `provari 0.5.0, with its network and model built in` sha256 `3cd1a4ecf4aed82ca3b37f1e4a5af55d9457a0b1f4b44dfb8cb5abebe7118842`
- Candidate: sha256 `0a0969a765e9876ea616ec5237fe2451d5a252fdd788bc475b4ea0d968d2318d`
- Guide: reference `hand`, candidate `hand`
- Coverage: `3/3`; geomean: `0.9228`

| Cell | Reference [s] | Candidate [s] | Factor | Status | Ref mate | Cand mate |
| --- | ---: | ---: | ---: | --- | ---: | ---: |
| `1eb80b92f92c` | 0.0779 | 0.0764 | 0.9807 | claimed | 15 | 18 |
| `core` | 0.3638 | 0.3595 | 0.9882 | claimed | 17 | 14 |
| `db6a741c723f` | 4.7517 | 3.8532 | 0.8109 | claimed | 22 | 20 |
