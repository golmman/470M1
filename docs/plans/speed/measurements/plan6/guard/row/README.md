# guard — row

- Set: `guard.json` sha256 `199c03ab144958e59a35669e4b59f55807e3d683493d15bdfd6439abbcf60bfb`
- Cap 10 s, memory 192 MB, `N=1`, repeats 3
- Reference: `provari 0.5.0, with its network and model built in` sha256 `19816d03f5a700d029ecaa120e2d5e2bfeb6836965b30c7d20cb62ff27504fec`
- Candidate: sha256 `4a5d7e5bce9b407faf0739b7acf0cdf05f1d82f68322f6a524fdde26c198fcc1`
- Candidate threads (effective, from --json): `[1]`
- Guide: reference `hand`, candidate `hand`
- Coverage: `3/3`; geomean: `0.9396`
- Bands (bench/decompose.py): short W `1.0656` (1 cells), long W `0.8626` (1 cells), long node ratio `0.9352`, long time per node `0.9235`

| Cell | Reference [s] | Candidate [s] | Factor | Status | Ref mate | Cand mate |
| --- | ---: | ---: | ---: | --- | ---: | ---: |
| `1eb80b92f92c` | 0.1067 | 0.1137 | 1.0656 | claimed | 15 | 18 |
| `core` | 0.4926 | 0.4445 | 0.9024 | claimed | 17 | 14 |
| `db6a741c723f` | 6.2953 | 5.4305 | 0.8626 | claimed | 22 | 21 |
