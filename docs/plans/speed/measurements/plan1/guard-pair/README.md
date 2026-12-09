# guard — row

- Set: `guard.json` sha256 `199c03ab144958e59a35669e4b59f55807e3d683493d15bdfd6439abbcf60bfb`
- Cap 10 s, memory 192 MB, `N=1`, repeats 20
- Reference: `provari 0.5.0, with its network and model built in` sha256 `3cd1a4ecf4aed82ca3b37f1e4a5af55d9457a0b1f4b44dfb8cb5abebe7118842`
- Candidate: sha256 `657ec343b7a5eefcde2b152e0026b0448b98214cc8e8ea7d48005085027fa020`
- Candidate threads (effective, from --json): `[1]`
- Guide: reference `hand`, candidate `hand`
- Coverage: `3/3`; geomean: `0.8528`
- Bands (bench/decompose.py): short W `0.8491` (1 cells), long W `0.8492` (1 cells), long node ratio `1.0`, long time per node `0.8489`

| Cell | Reference [s] | Candidate [s] | Factor | Status | Ref mate | Cand mate |
| --- | ---: | ---: | ---: | --- | ---: | ---: |
| `1eb80b92f92c` | 0.0762 | 0.0647 | 0.8491 | claimed | 18 | 18 |
| `core` | 0.3483 | 0.2996 | 0.8602 | claimed | 14 | 14 |
| `db6a741c723f` | 3.7197 | 3.1589 | 0.8492 | claimed | 20 | 20 |
