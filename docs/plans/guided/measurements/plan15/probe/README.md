# plan14-gate — row

- Set: `cells-four.json` sha256 `97f4dd7b5eedf29668aab346416b478ddb2aed353146076022e0975566fdf28b`
- Cap 10 s, memory 192 MB, `N=1`, repeats 3
- Reference: `provari 0.5.0, with its network and model built in` sha256 `19816d03f5a700d029ecaa120e2d5e2bfeb6836965b30c7d20cb62ff27504fec`
- Candidate: sha256 `adadb86ce47a090a67abfe1feb83c3599c0063184dd55b70bbcbd38097051b49`
- Guide: reference `model`, candidate `hand`
- Coverage: `4/4`; geomean: `1.4538`

| Cell | Reference [s] | Candidate [s] | Factor | Status | Ref mate | Cand mate |
| --- | ---: | ---: | ---: | --- | ---: | ---: |
| `18985b7b1ff9` | 2.4697 | 4.026 | 1.6302 | claimed | 23 | 28 |
| `1afa6ba696a7` | 5.4375 | 7.339 | 1.3497 | claimed | 37 | 37 |
| `core` | 0.7005 | 0.9265 | 1.3226 | claimed | 15 | 15 |
| `db6a741c723f` | 1.2291 | 1.8867 | 1.535 | claimed | 19 | 20 |
