# guard — row

- Set: `guard.json` sha256 `199c03ab144958e59a35669e4b59f55807e3d683493d15bdfd6439abbcf60bfb`
- Cap 10 s, memory 192 MB, `N=1`, repeats 3
- Reference: `provari 0.5.0, with its network and model built in` sha256 `3cd1a4ecf4aed82ca3b37f1e4a5af55d9457a0b1f4b44dfb8cb5abebe7118842`
- Candidate: sha256 `8fc783a267d67c8371ff9dc2e64986d456791be642527f47dd8e297b0ad823c5`
- Guide: reference `hand`, candidate `hand`
- Coverage: `3/3`; geomean: `0.9381`

| Cell | Reference [s] | Candidate [s] | Factor | Status | Ref mate | Cand mate |
| --- | ---: | ---: | ---: | --- | ---: | ---: |
| `1eb80b92f92c` | 0.0754 | 0.0774 | 1.0265 | claimed | 15 | 18 |
| `core` | 0.345 | 0.3434 | 0.9954 | claimed | 17 | 14 |
| `db6a741c723f` | 4.5792 | 3.6996 | 0.8079 | claimed | 22 | 20 |
