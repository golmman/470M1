# guard — row

- Set: `guard.json` sha256 `199c03ab144958e59a35669e4b59f55807e3d683493d15bdfd6439abbcf60bfb`
- Cap 10 s, memory 192 MB, `N=1`, repeats 3
- Reference: `provari 0.5.0, with its network and model built in` sha256 `3cd1a4ecf4aed82ca3b37f1e4a5af55d9457a0b1f4b44dfb8cb5abebe7118842`
- Candidate: sha256 `081adb7784e83ca4171ae53ccd3784525244ff5fc4cf11ef8f861fe8556ec3a1`
- Guide: reference `hand`, candidate `hand`
- Coverage: `3/3`; geomean: `0.9371`

| Cell | Reference [s] | Candidate [s] | Factor | Status | Ref mate | Cand mate |
| --- | ---: | ---: | ---: | --- | ---: | ---: |
| `1eb80b92f92c` | 0.0719 | 0.0731 | 1.0167 | claimed | 15 | 18 |
| `core` | 0.3312 | 0.3324 | 1.0036 | claimed | 17 | 14 |
| `db6a741c723f` | 4.3844 | 3.5359 | 0.8065 | claimed | 22 | 20 |
