# plan14-gate — row

- Set: `cells-four.json` sha256 `97f4dd7b5eedf29668aab346416b478ddb2aed353146076022e0975566fdf28b`
- Cap 10 s, memory 192 MB, `N=1`, repeats 3
- Reference: `provari 0.5.0, with its network and model built in` sha256 `19816d03f5a700d029ecaa120e2d5e2bfeb6836965b30c7d20cb62ff27504fec`
- Candidate: sha256 `bda409f3bdf5752e91e7ba55b6b4da62882c3972d17715247553747f926b05e8`
- Guide: reference `model`, candidate `hand`
- Coverage: `4/4`; geomean: `0.9429`

| Cell | Reference [s] | Candidate [s] | Factor | Status | Ref mate | Cand mate |
| --- | ---: | ---: | ---: | --- | ---: | ---: |
| `18985b7b1ff9` | 2.8134 | 2.8118 | 0.9994 | claimed | 28 | 28 |
| `1afa6ba696a7` | 5.337 | 4.2148 | 0.7897 | claimed | 37 | 37 |
| `core` | 0.6959 | 0.6945 | 0.998 | claimed | 15 | 15 |
| `db6a741c723f` | 1.4038 | 1.409 | 1.0037 | claimed | 20 | 20 |
