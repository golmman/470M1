# goal-v1 — row

- Set: `goal-v1.json` sha256 `0129ff7c2f8d4ceebffda316985d8d99b3ae302ff66028293701572ab8516e9f`
- Cap 10 s, memory 192 MB, `N=1`, repeats 3
- Reference: `provari 0.5.0, with its network and model built in` sha256 `19816d03f5a700d029ecaa120e2d5e2bfeb6836965b30c7d20cb62ff27504fec`
- Candidate: sha256 `f803b6aa76ef9e44aa88739973d52d76147450ae9365acf1e1ae98bf98c2d8a2`
- Candidate threads (effective, from --json): `[1]`
- Guide: reference `model`, candidate `hand`
- Coverage: `17/20`; geomean: `0.8263`
- Bands (bench/decompose.py): short W `0.5536` (4 cells), long W `0.9303` (12 cells), long node ratio `0.878`, long time per node `1.0695`

| Cell | Reference [s] | Candidate [s] | Factor | Status | Ref mate | Cand mate |
| --- | ---: | ---: | ---: | --- | ---: | ---: |
| `1051b3d28a27` | 8.9988 | 6.1424 | 0.6826 | claimed | 32 | 35 |
| `18985b7b1ff9` | 2.4745 | 2.4636 | 0.9956 | claimed | 23 | 26 |
| `1afa6ba696a7` | 5.4284 | 4.7004 | 0.8659 | claimed | 37 | 35 |
| `1eb80b92f92c` | 0.0383 | 0.0253 | - | unstable | 23 | 23 |
| `3f93a07c874f` | 0.4062 | 0.402 | 0.9897 | claimed | 18 | 18 |
| `4445f150cfad` | 0.0926 | 0.0335 | 0.3618 | claimed | 15 | 14 |
| `4610032faa96` | 0.1814 | 0.1505 | 0.8297 | claimed | 17 | 15 |
| `61e7a0c5244b` | 1.5803 | 1.4321 | 0.9062 | claimed | 25 | 26 |
| `69b38a99ef0a` | 0.7024 | 0.6209 | 0.884 | claimed | 21 | 16 |
| `889610a7f3d7` | 3.4483 | 2.904 | 0.8422 | claimed | 24 | 27 |
| `8ac94bdaadd9` | 6.8818 | 7.3184 | 1.0634 | claimed | 35 | 37 |
| `9a8566095b1f` | 0.0305 | 0.0179 | - | unstable | 11 | 11 |
| `ae8763570b09` | 0.0203 | 0.0095 | 0.468 | claimed | 7 | 7 |
| `b9a7ed7eb368` | 4.3782 | 4.0689 | 0.9294 | claimed | 31 | 28 |
| `c2bf494a61e0` | 6.3774 | 7.886 | 1.2366 | claimed | 36 | 34 |
| `c5809c3fdba1` | 0.137 | 0.0916 | 0.6686 | claimed | 13 | 13 |
| `db6a741c723f` | 1.2356 | 1.2126 | 0.9814 | claimed | 19 | 20 |
| `dd3f89766a40` | 2.801 | 2.4988 | 0.8921 | claimed | 24 | 24 |
| `dfc0cc9f9cf8` | 2.9521 | 2.9192 | 0.9889 | claimed | 32 | 31 |
| `e026f93c8241` | 0.0206 | 0.0066 | - | unstable | 7 | 7 |
