# plan14-gate — row

- Set: `cells-four.json` sha256 `97f4dd7b5eedf29668aab346416b478ddb2aed353146076022e0975566fdf28b`
- Cap 10 s, memory 192 MB, `N=1`, repeats 3
- Reference: `provari 0.5.0, with its network and model built in` sha256 `3cd1a4ecf4aed82ca3b37f1e4a5af55d9457a0b1f4b44dfb8cb5abebe7118842`
- Candidate: sha256 `8fc783a267d67c8371ff9dc2e64986d456791be642527f47dd8e297b0ad823c5`
- Guide: reference `model`, candidate `hand`
- Coverage: `4/4`; geomean: `0.9779`

| Cell | Reference [s] | Candidate [s] | Factor | Status | Ref mate | Cand mate |
| --- | ---: | ---: | ---: | --- | ---: | ---: |
| `18985b7b1ff9` | 3.1773 | 3.3195 | 1.0448 | claimed | 28 | 28 |
| `1afa6ba696a7` | 6.1559 | 5.8881 | 0.9565 | claimed | 37 | 37 |
| `core` | 0.7874 | 0.7635 | 0.9696 | claimed | 15 | 15 |
| `db6a741c723f` | 1.6678 | 1.5743 | 0.9439 | claimed | 20 | 20 |
