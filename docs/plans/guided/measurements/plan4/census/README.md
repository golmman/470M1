# `guided` plan4 census

**Diagnostic only; nothing implemented.** `callgrind` instructions (self
cost), no `--json`, `--evals 200000`, `--guide model`, binary built
`CARGO_PROFILE_RELEASE_DEBUG=1 --features bundled-data` for symbols.
`apportion.json` holds the totals, the category mapping and the top entries.

| Cell | Total Ir | Guide | Search, rules, app |
| --- | ---: | ---: | ---: |
| `core` | 498,839,387 | 35.95% | 64.05% |
| `18985b7b1ff9` | 449,945,588 | 37.87% | 62.13% |

Plan 3 read 34.61% guide on `core`; the small rise is attributable libc math
(`logf`/`powf`/`expf`, ≈3.3M) plus code drift.

## The split of the search, rules and app share

| Category | `core` | `18985b7b1ff9` |
| --- | ---: | ---: |
| **child generation** | **28.75%** | **26.63%** |
| movegen legality | 16.03% | 15.04% |
| numbers/iteration | 8.17% | 8.85% |
| allocator/libc (caller-blind) | 5.82% | 6.24% |
| table probe/store | 3.79% | 4.14% |
| proof/walk | 0.80% | 0.50% |
| app/startup | 0.14% | 0.16% |
| unattributed | 0.54% | 0.57% |

Shares are of the program total, so the eight rows sum to the search share.
The largest entry is **child generation**, 28.75% on `core`; its largest
single function is `Board::child_effect_with_occupancy` (11.34M, 2.27%).
The largest single function anywhere is the guide's `change_rows` (23.55M,
4.72%). Within child generation, `pseudo_legal` and `Mover::plain` are the
next two entries; within movegen legality, `Mover::legal` and `Mover::exposes`.

The mapping is in `apportion.json`: a function is charged to the first rule
that names its file or its function. `pseudo_legal`, `Mover::plain`, `play`,
`child_effect*` and the child views are generation; `legal`, `legal_in`,
`gives_check`, `exposes`, `attackers_to` are legality; `expand.rs` is
generation, `evaluate.rs` and the Dfpn methods are iteration.

## Blind spot

Instructions, not cache misses, branch misses or wall. Self cost, so an
inlined callee is charged to its own file, and a libc leaf keeps its caller
only where the caller tree names it: `memset` is table growth (4.46M of
4.49M from `grow_exact`), `memcpy` is mostly the guide's accumulator copies
(`change_rows` 4.05M, `follow` 1.07M) and `pseudo_legal` (1.94M), and the
libc math is the model step and `numbers::scale`. The 5.8–6.2%
"allocator/libc" row is the residual whose caller the self-cost table cannot
see; it is printed as its own row rather than invented into the others.
`--json` runs are excluded: the two SHA-256 passes dominate them.
