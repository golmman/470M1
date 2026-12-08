# guard — row

- Set: `guard.json` sha256 `199c03ab144958e59a35669e4b59f55807e3d683493d15bdfd6439abbcf60bfb`
- Cap 10 s, memory 192 MB, `N=1`, repeats 3
- Reference: `provari 0.5.0, with its network and model built in` sha256 `3cd1a4ecf4aed82ca3b37f1e4a5af55d9457a0b1f4b44dfb8cb5abebe7118842`
- Candidate: sha256 `64012768fe2cf9727ba0bd4168bcb8fe33be896dd613138df5825699727c5189`
- Candidate threads (effective, from --json): `[1]`
- Guide: reference `hand`, candidate `hand`
- Coverage: `3/3`; geomean: `0.9427`

| Cell | Reference [s] | Candidate [s] | Factor | Status | Ref mate | Cand mate |
| --- | ---: | ---: | ---: | --- | ---: | ---: |
| `1eb80b92f92c` | 0.0821 | 0.0821 | 1.0 | claimed | 15 | 18 |
| `core` | 0.3593 | 0.3644 | 1.0142 | claimed | 17 | 14 |
| `db6a741c723f` | 4.7143 | 3.8943 | 0.8261 | claimed | 22 | 20 |
