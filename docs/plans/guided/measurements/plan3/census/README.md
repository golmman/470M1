# L1 census (step 2)

Temporary instrumented build, 10 s, 192 MB, `--guide model`, seed 0. Counts
are `expansions`, distinct expanded hashes and distinct `(hash, remaining)`.

| Cell | Expansions | Distinct hashes | Ratio |
| --- | ---: | ---: | ---: |
| `core` | 177,479 | 136,217 | 1.303 |
| `deep-win` | 374,151 | 276,023 | 1.355 |
| `18985b7b1ff9` | 1,035,372 | 684,037 | 1.514 |
| `61e7a0c5244b` | 568,354 | 429,025 | 1.325 |
| `9a8566095b1f` | 3,212 | 2,327 | 1.380 |

The ratio passes the `>= 1.2` census gate on `core` and `deep-win`. Placement
fails the memory-neutral gate: a `Slot` is four `u32` (16 B) inside a 64 B
`Cluster`, with no free 12 B; a hash-tagged memo (network value and the two
layer dots) would grow the slot or add a side table, changing the 192 MB split
and the table geometry. L1 is dropped before coding (`gate 3`).
