# guard — row

- Set: `guard.json` sha256 `199c03ab144958e59a35669e4b59f55807e3d683493d15bdfd6439abbcf60bfb`
- Cap 10 s, memory 192 MB, `N=1`, repeats 3
- Reference: `provari 0.5.0, with its network and model built in` sha256 `3cd1a4ecf4aed82ca3b37f1e4a5af55d9457a0b1f4b44dfb8cb5abebe7118842`
- Candidate: sha256 `dd99f0f2d1eefcd9b931409e936f1860489f91b8f12f41035ec94a04f315065b`
- Guide: reference `hand`, candidate `hand`
- Coverage: `3/3`; geomean: `1.0127`

| Cell | Reference [s] | Candidate [s] | Factor | Status | Ref mate | Cand mate |
| --- | ---: | ---: | ---: | --- | ---: | ---: |
| `1eb80b92f92c` | 0.0717 | 0.0745 | 1.0391 | claimed | 18 | 18 |
| `core` | 0.3355 | 0.334 | 0.9955 | claimed | 14 | 14 |
| `db6a741c723f` | 3.5112 | 3.5254 | 1.004 | claimed | 20 | 20 |

**Diagnostic, not a ledger row.** `base` is the step-1 pre-rename binary
(sha256 `4a740d95…ee4d92`), not provari; `provari` above is recorded only by
the driver's environment. The geomean 1.0127 is wall noise on a name change:
counters and `.pvr` bytes are identical (see `guard-identical.json`).
