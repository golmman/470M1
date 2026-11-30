# guard — row

- Set: `guard.json` sha256 `199c03ab144958e59a35669e4b59f55807e3d683493d15bdfd6439abbcf60bfb`
- Cap 10 s, memory 192 MB, `N=1`, repeats 3
- Reference: `provari 0.5.0, with its network and model built in` sha256 `3cd1a4ecf4aed82ca3b37f1e4a5af55d9457a0b1f4b44dfb8cb5abebe7118842`
- Candidate: sha256 `828b3d642bc43a325769a1247b5ecee882ee2a3f6e1d3fa900947c652eff3a42`
- Guide: reference `hand`, candidate `hand`
- Coverage: `3/3`; geomean: `1.0113`

| Cell | Reference [s] | Candidate [s] | Factor | Status | Ref mate | Cand mate |
| --- | ---: | ---: | ---: | --- | ---: | ---: |
| `1eb80b92f92c` | 0.0745 | 0.0764 | 1.0255 | claimed | 18 | 18 |
| `core` | 0.3373 | 0.3392 | 1.0056 | claimed | 14 | 14 |
| `db6a741c723f` | 3.5883 | 3.599 | 1.003 | claimed | 20 | 20 |

`counters_identical` is true on all three cells; the `.pvr` sha256 match the
baseline (`default-off/guard`). Callgrind on `core` at `--evals 200000` with
`--guide hand` (no `--json`) reads 299,009,374 baseline against 299,027,085
candidate instructions: **+0.0059%**, inside the +0.5% gate
(`instructions.json`). The guard geomean is **1.0113** (`<= 1.05`).
