# guard — row

- Set: `guard.json` sha256 `199c03ab144958e59a35669e4b59f55807e3d683493d15bdfd6439abbcf60bfb`
- Cap 10 s, memory 192 MB, `N=1`, repeats 3
- Reference: `provari 0.5.0, with its network and model built in` sha256 `19816d03f5a700d029ecaa120e2d5e2bfeb6836965b30c7d20cb62ff27504fec`
- Candidate: sha256 `df4b8e2b7e2581ca2f26db290e63a266191fb148b949e70e596e7774dec42d58`
- Guide: reference `hand`, candidate `hand`
- Coverage: `3/3`; geomean: `0.9542`

| Cell | Reference [s] | Candidate [s] | Factor | Status | Ref mate | Cand mate |
| --- | ---: | ---: | ---: | --- | ---: | ---: |
| `1eb80b92f92c` | 0.108 | 0.112 | 1.037 | claimed | 15 | 18 |
| `core` | 0.4894 | 0.498 | 1.0176 | claimed | 17 | 14 |
| `db6a741c723f` | 6.3526 | 5.2299 | 0.8233 | claimed | 22 | 20 |
