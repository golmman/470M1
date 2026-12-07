# guard — row

- Set: `guard.json` sha256 `199c03ab144958e59a35669e4b59f55807e3d683493d15bdfd6439abbcf60bfb`
- Cap 10 s, memory 192 MB, `N=1`, repeats 3
- Reference: `provari 0.5.0, with its network and model built in` sha256 `3cd1a4ecf4aed82ca3b37f1e4a5af55d9457a0b1f4b44dfb8cb5abebe7118842`
- Candidate: sha256 `23645d63c206a706081bf19e8c9a66f40889b76bb1fc3e0dc7542a4f1fbd0ff7`
- Guide: reference `hand`, candidate `hand`
- Coverage: `3/3`; geomean: `0.9326`

| Cell | Reference [s] | Candidate [s] | Factor | Status | Ref mate | Cand mate |
| --- | ---: | ---: | ---: | --- | ---: | ---: |
| `1eb80b92f92c` | 0.0747 | 0.0758 | 1.0147 | claimed | 15 | 18 |
| `core` | 0.341 | 0.3381 | 0.9915 | claimed | 17 | 14 |
| `db6a741c723f` | 4.4592 | 3.5955 | 0.8063 | claimed | 22 | 20 |
