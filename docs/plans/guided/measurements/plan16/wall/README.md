# plan14-gate — row

- Set: `cells-four.json` sha256 `97f4dd7b5eedf29668aab346416b478ddb2aed353146076022e0975566fdf28b`
- Cap 10 s, memory 192 MB, `N=1`, repeats 3
- Reference: `provari 0.5.0, with its network and model built in` sha256 `19816d03f5a700d029ecaa120e2d5e2bfeb6836965b30c7d20cb62ff27504fec`
- Candidate: sha256 `df4b8e2b7e2581ca2f26db290e63a266191fb148b949e70e596e7774dec42d58`
- Guide: reference `model`, candidate `hand`
- Coverage: `4/4`; geomean: `0.9825`

| Cell | Reference [s] | Candidate [s] | Factor | Status | Ref mate | Cand mate |
| --- | ---: | ---: | ---: | --- | ---: | ---: |
| `18985b7b1ff9` | 2.8844 | 2.8173 | 0.9767 | claimed | 28 | 28 |
| `1afa6ba696a7` | 5.4216 | 5.3577 | 0.9882 | claimed | 37 | 37 |
| `core` | 0.7076 | 0.6964 | 0.9842 | claimed | 15 | 15 |
| `db6a741c723f` | 1.4278 | 1.4004 | 0.9808 | claimed | 20 | 20 |
