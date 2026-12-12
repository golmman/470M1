# guard — row

- Set: `guard.json` sha256 `199c03ab144958e59a35669e4b59f55807e3d683493d15bdfd6439abbcf60bfb`
- Cap 10 s, memory 192 MB, `N=1`, repeats 3
- Reference: `provari 0.5.0, with its network and model built in` sha256 `19816d03f5a700d029ecaa120e2d5e2bfeb6836965b30c7d20cb62ff27504fec`
- Candidate: sha256 `f803b6aa76ef9e44aa88739973d52d76147450ae9365acf1e1ae98bf98c2d8a2`
- Candidate threads (effective, from --json): `[1]`
- Guide: reference `hand`, candidate `hand`
- Coverage: `3/3`; geomean: `1.1021`
- Bands (bench/decompose.py): short W `1.2406` (1 cells), long W `1.0204` (1 cells), long node ratio `0.9352`, long time per node `1.0925`

| Cell | Reference [s] | Candidate [s] | Factor | Status | Ref mate | Cand mate |
| --- | ---: | ---: | ---: | --- | ---: | ---: |
| `1eb80b92f92c` | 0.1068 | 0.1325 | 1.2406 | claimed | 15 | 18 |
| `core` | 0.4924 | 0.5207 | 1.0575 | claimed | 17 | 14 |
| `db6a741c723f` | 6.2972 | 6.4258 | 1.0204 | claimed | 22 | 21 |
