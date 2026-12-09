# guard — row

- Set: `guard.json` sha256 `199c03ab144958e59a35669e4b59f55807e3d683493d15bdfd6439abbcf60bfb`
- Cap 10 s, memory 192 MB, `N=1`, repeats 3
- Reference: `provari 0.5.0, with its network and model built in` sha256 `3cd1a4ecf4aed82ca3b37f1e4a5af55d9457a0b1f4b44dfb8cb5abebe7118842`
- Candidate: sha256 `657ec343b7a5eefcde2b152e0026b0448b98214cc8e8ea7d48005085027fa020`
- Candidate threads (effective, from --json): `[1]`
- Guide: reference `hand`, candidate `hand`
- Coverage: `3/3`; geomean: `0.8024`
- Bands (bench/decompose.py): short W `0.8545` (1 cells), long W `0.7018` (1 cells), long node ratio `0.7766`, long time per node `0.904`

| Cell | Reference [s] | Candidate [s] | Factor | Status | Ref mate | Cand mate |
| --- | ---: | ---: | ---: | --- | ---: | ---: |
| `1eb80b92f92c` | 0.0763 | 0.0652 | 0.8545 | claimed | 15 | 18 |
| `core` | 0.3526 | 0.3038 | 0.8616 | claimed | 17 | 14 |
| `db6a741c723f` | 4.5843 | 3.2172 | 0.7018 | claimed | 22 | 20 |
