# guard — row

- Set: `guard.json` sha256 `199c03ab144958e59a35669e4b59f55807e3d683493d15bdfd6439abbcf60bfb`
- Cap 10 s, memory 192 MB, `N=1`, repeats 3
- Reference: `provari 0.5.0, with its network and model built in` sha256 `19816d03f5a700d029ecaa120e2d5e2bfeb6836965b30c7d20cb62ff27504fec`
- Candidate: sha256 `0134336183e7b426a2587f9146ea93a0e6ebb9e86c16e201adcf259df8fd2c32`
- Candidate threads (effective, from --json): `[1]`
- Guide: reference `hand`, candidate `hand`
- Coverage: `3/3`; geomean: `0.9549`
- Bands (bench/decompose.py): short W `1.069` (1 cells), long W `0.8777` (1 cells), long node ratio `0.9352`, long time per node `0.9396`

| Cell | Reference [s] | Candidate [s] | Factor | Status | Ref mate | Cand mate |
| --- | ---: | ---: | ---: | --- | ---: | ---: |
| `1eb80b92f92c` | 0.1072 | 0.1146 | 1.069 | claimed | 15 | 18 |
| `core` | 0.4865 | 0.4515 | 0.9281 | claimed | 17 | 14 |
| `db6a741c723f` | 6.2987 | 5.5282 | 0.8777 | claimed | 22 | 21 |
