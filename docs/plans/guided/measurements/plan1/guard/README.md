# guard — row

- Set: `guard.json` sha256 `199c03ab144958e59a35669e4b59f55807e3d683493d15bdfd6439abbcf60bfb`
- Cap 10 s, memory 192 MB, `N=1`, repeats 3
- Reference: `provari 0.5.0, with its network and model built in` sha256 `3cd1a4ecf4aed82ca3b37f1e4a5af55d9457a0b1f4b44dfb8cb5abebe7118842`
- Candidate: sha256 `4a740d950687c19475d8eb82c03d1213039b28811f968c89a20d704c61ee4d92`
- Guide: reference `hand`, candidate `hand`
- Coverage: `3/3`; geomean: `0.9443`

| Cell | Reference [s] | Candidate [s] | Factor | Status | Ref mate | Cand mate |
| --- | ---: | ---: | ---: | --- | ---: | ---: |
| `1eb80b92f92c` | 0.0757 | 0.0797 | 1.0528 | claimed | 15 | 18 |
| `core` | 0.3373 | 0.3407 | 1.0101 | claimed | 17 | 14 |
| `db6a741c723f` | 4.5641 | 3.614 | 0.7918 | claimed | 22 | 20 |
