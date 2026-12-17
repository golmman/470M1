# guard — row

- Set: `guard.json` sha256 `199c03ab144958e59a35669e4b59f55807e3d683493d15bdfd6439abbcf60bfb`
- Cap 10 s, memory 192 MB, `N=1`, repeats 3
- Reference: `provari 0.5.0, with its network and model built in` sha256 `19816d03f5a700d029ecaa120e2d5e2bfeb6836965b30c7d20cb62ff27504fec`
- Candidate: sha256 `065cf6d2cd0b760e55fd097ad011c12242e9bd073bf87c3418a41f125f9fb042`
- Candidate threads (effective, from --json): `[1]`
- Guide: reference `hand`, candidate `hand`
- Coverage: `3/3`; geomean: `1.0262`
- Bands (bench/decompose.py): short W `1.1564` (1 cells), long W `0.9422` (1 cells), long node ratio `0.9352`, long time per node `1.0087`

| Cell | Reference [s] | Candidate [s] | Factor | Status | Ref mate | Cand mate |
| --- | ---: | ---: | ---: | --- | ---: | ---: |
| `1eb80b92f92c` | 0.1068 | 0.1235 | 1.1564 | claimed | 15 | 18 |
| `core` | 0.4892 | 0.4852 | 0.9918 | claimed | 17 | 14 |
| `db6a741c723f` | 6.3104 | 5.9456 | 0.9422 | claimed | 22 | 21 |
