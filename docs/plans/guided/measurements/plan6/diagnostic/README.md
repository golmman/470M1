# plan6-diagnostic — row

- Set: `diagnostic-set.json` sha256 `8898c0bf9f38bcf87adabf012103344c8bbcc47743872ac787d567847c071f68`
- Cap 10 s, memory 192 MB, `N=1`, repeats 1
- Reference: `provari 0.5.0, with its network and model built in` sha256 `3cd1a4ecf4aed82ca3b37f1e4a5af55d9457a0b1f4b44dfb8cb5abebe7118842`
- Candidate: sha256 `c4a4e42e86dd63b71d240dcc8a04be7b1c5adbc6da2dc2c545a69578283ca273`
- Guide: reference `model`, candidate `model`
- Coverage: `1/2`; geomean: `5.2531`

| Cell | Reference [s] | Candidate [s] | Factor | Status | Ref mate | Cand mate |
| --- | ---: | ---: | ---: | --- | ---: | ---: |
| `1051b3d28a27` | 10.0093 | 10.0245 | - | censored | None | None |
| `core` | 0.7652 | 4.0197 | 5.2531 | claimed | 15 | 15 |
