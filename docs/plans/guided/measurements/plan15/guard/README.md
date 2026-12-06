# guard — row

- Set: `guard.json` sha256 `199c03ab144958e59a35669e4b59f55807e3d683493d15bdfd6439abbcf60bfb`
- Cap 10 s, memory 192 MB, `N=1`, repeats 3
- Reference: `provari 0.5.0, with its network and model built in` sha256 `19816d03f5a700d029ecaa120e2d5e2bfeb6836965b30c7d20cb62ff27504fec`
- Candidate: sha256 `7650e82bf7c474b43c86e6e69d617b92c42586ee6c210f70bf5d25eaec6970aa`
- Guide: reference `hand`, candidate `hand`
- Coverage: `3/3`; geomean: `0.9526`

| Cell | Reference [s] | Candidate [s] | Factor | Status | Ref mate | Cand mate |
| --- | ---: | ---: | ---: | --- | ---: | ---: |
| `1eb80b92f92c` | 0.1069 | 0.111 | 1.0384 | claimed | 15 | 18 |
| `core` | 0.4857 | 0.491 | 1.0109 | claimed | 17 | 14 |
| `db6a741c723f` | 6.2858 | 5.1772 | 0.8236 | claimed | 22 | 20 |
