# guard — row

- Set: `guard.json` sha256 `199c03ab144958e59a35669e4b59f55807e3d683493d15bdfd6439abbcf60bfb`
- Cap 10 s, memory 192 MB, `N=1`, repeats 5
- Reference: `provari 0.5.0, with its network and model built in` sha256 `19816d03f5a700d029ecaa120e2d5e2bfeb6836965b30c7d20cb62ff27504fec`
- Candidate: sha256 `7e69306ebdbc64766404354e220ca4b3e90a0e59966721a4523881d91c095aae`
- Guide: reference `hand`, candidate `hand`
- Coverage: `2/3`; geomean: `1.0178`

| Cell | Reference [s] | Candidate [s] | Factor | Status | Ref mate | Cand mate |
| --- | ---: | ---: | ---: | --- | ---: | ---: |
| `1eb80b92f92c` | 0.1277 | 0.1193 | - | unstable | 18 | 18 |
| `core` | 0.506 | 0.5067 | 1.0014 | claimed | 14 | 14 |
| `db6a741c723f` | 5.2756 | 5.4574 | 1.0345 | claimed | 20 | 20 |
