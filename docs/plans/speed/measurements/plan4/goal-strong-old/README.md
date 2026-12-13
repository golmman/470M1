# goal-v1 — row

- Set: `goal-v1.json` sha256 `0129ff7c2f8d4ceebffda316985d8d99b3ae302ff66028293701572ab8516e9f`
- Cap 10 s, memory 192 MB, `N=1`, repeats 3
- Reference: `provari 0.5.0, with its network and model built in` sha256 `19816d03f5a700d029ecaa120e2d5e2bfeb6836965b30c7d20cb62ff27504fec`
- Candidate: sha256 `f803b6aa76ef9e44aa88739973d52d76147450ae9365acf1e1ae98bf98c2d8a2`
- Candidate threads (effective, from --json): `[1]`
- Guide: reference `model`, candidate `hand`
- Coverage: `19/20`; geomean: `0.7828`
- Bands (bench/decompose.py): short W `0.5325` (6 cells), long W `0.9309` (12 cells), long node ratio `0.878`, long time per node `1.0697`

| Cell | Reference [s] | Candidate [s] | Factor | Status | Ref mate | Cand mate |
| --- | ---: | ---: | ---: | --- | ---: | ---: |
| `1051b3d28a27` | 9.0194 | 6.1441 | 0.6812 | claimed | 32 | 35 |
| `18985b7b1ff9` | 2.511 | 2.4831 | 0.9889 | claimed | 23 | 26 |
| `1afa6ba696a7` | 5.4812 | 4.7448 | 0.8656 | claimed | 37 | 35 |
| `1eb80b92f92c` | 0.0393 | 0.0257 | 0.6539 | claimed | 23 | 23 |
| `3f93a07c874f` | 0.4104 | 0.4057 | 0.9885 | claimed | 18 | 18 |
| `4445f150cfad` | 0.0938 | 0.0347 | 0.3699 | claimed | 15 | 14 |
| `4610032faa96` | 0.1837 | 0.153 | 0.8329 | claimed | 17 | 15 |
| `61e7a0c5244b` | 1.5973 | 1.4493 | 0.9073 | claimed | 25 | 26 |
| `69b38a99ef0a` | 0.7079 | 0.6302 | 0.8902 | claimed | 21 | 16 |
| `889610a7f3d7` | 3.485 | 2.952 | 0.8471 | claimed | 24 | 27 |
| `8ac94bdaadd9` | 6.9383 | 7.3796 | 1.0636 | claimed | 35 | 37 |
| `9a8566095b1f` | 0.0309 | 0.0183 | - | unstable | 11 | 11 |
| `ae8763570b09` | 0.0209 | 0.0098 | 0.4689 | claimed | 7 | 7 |
| `b9a7ed7eb368` | 4.3857 | 4.0875 | 0.932 | claimed | 31 | 28 |
| `c2bf494a61e0` | 6.3877 | 7.9026 | 1.2372 | claimed | 36 | 34 |
| `c5809c3fdba1` | 0.1387 | 0.0926 | 0.6676 | claimed | 13 | 13 |
| `db6a741c723f` | 1.2335 | 1.2074 | 0.9788 | claimed | 19 | 20 |
| `dd3f89766a40` | 2.7964 | 2.5057 | 0.896 | claimed | 24 | 24 |
| `dfc0cc9f9cf8` | 2.9505 | 2.9125 | 0.9871 | claimed | 32 | 31 |
| `e026f93c8241` | 0.0191 | 0.0069 | 0.3613 | claimed | 7 | 7 |
