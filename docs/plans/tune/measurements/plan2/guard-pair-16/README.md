# guard — row

- Set: `guard.json` sha256 `199c03ab144958e59a35669e4b59f55807e3d683493d15bdfd6439abbcf60bfb`
- Cap 10 s, memory 192 MB, `N=1`, repeats 20
- Reference: `provari 0.5.0, with its network and model built in` sha256 `3cd1a4ecf4aed82ca3b37f1e4a5af55d9457a0b1f4b44dfb8cb5abebe7118842`
- Candidate: sha256 `7f30ec19f4b3fe33e109a37adc9cce2a9dfab447a3e1daf5b1efa495c7dc7097`
- Candidate threads (effective, from --json): `[1]`
- Guide: reference `hand`, candidate `hand`
- Coverage: `3/3`; geomean: `1.1253`
- Bands (bench/decompose.py): short W `1.1734` (1 cells), long W `1.1125` (1 cells), long node ratio `1.0993`, long time per node `1.0121`

| Cell | Reference [s] | Candidate [s] | Factor | Status | Ref mate | Cand mate |
| --- | ---: | ---: | ---: | --- | ---: | ---: |
| `1eb80b92f92c` | 0.0646 | 0.0758 | 1.1734 | claimed | 18 | 15 |
| `core` | 0.2994 | 0.3268 | 1.0915 | claimed | 14 | 14 |
| `db6a741c723f` | 3.1602 | 3.5156 | 1.1125 | claimed | 20 | 21 |
