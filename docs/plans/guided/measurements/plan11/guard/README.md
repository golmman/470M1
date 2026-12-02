# guard — row

- Set: `guard.json` sha256 `199c03ab144958e59a35669e4b59f55807e3d683493d15bdfd6439abbcf60bfb`
- Cap 10 s, memory 192 MB, `N=1`, repeats 3
- Reference: `provari 0.5.0, with its network and model built in` sha256 `e2c7696da4a0ee2397e0b8bd6df13a33e571c7e848c937fbf01298a7987cf028`
- Candidate: sha256 `5ce0d3969801caba0fecba4494b6c415ce6bc4069b413fbb862fcff1afcd6c9b`
- Guide: reference `hand`, candidate `hand`
- Coverage: `3/3`; geomean: `0.9491`

| Cell | Reference [s] | Candidate [s] | Factor | Status | Ref mate | Cand mate |
| --- | ---: | ---: | ---: | --- | ---: | ---: |
| `1eb80b92f92c` | 0.1346 | 0.1373 | 1.0201 | claimed | 15 | 18 |
| `core` | 0.5204 | 0.5293 | 1.0171 | claimed | 17 | 14 |
| `db6a741c723f` | 6.6074 | 5.4438 | 0.8239 | claimed | 22 | 20 |
